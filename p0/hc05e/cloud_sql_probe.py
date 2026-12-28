"""Cloud-only SQLite statement probe, not Android/Room/SQLCipher or SDK execution.

Usage: python3 p0/hc05e/cloud_sql_probe.py path/to/HcLedger.kt
Reads the exact source DDL and DML, exercises synthetic identities only.
The host control flow models the Kotlin guards (and deliberately reports RED
for pre-fix source); native instrumentation remains mandatory.
"""
import pathlib
import re
import sqlite3
import sys
import unittest


class LedgerProbe(unittest.TestCase):
    def setUp(self):
        self.source = SOURCE
        self.db = sqlite3.connect(":memory:")
        self.addCleanup(self.db.close)
        for ddl in re.findall(r'sql\.execSQL\("""(CREATE TABLE IF NOT EXISTS hc_[\w\s\S]*?)"""\)', self.source):
            self.db.execute(ddl)
        self.db.commit()
        self.fenced = 'CREATE TABLE IF NOT EXISTS hc_sdk_deleted' in self.source
        if self.fenced:
            self.assertIn('if(sdkDeleted(id)) continue', self.source)
            self.assertIn('if(row !is HcSteps && sdkDeleted(row.id)) continue', self.source)
        self.step_sql = self.sql(r'sql\.execSQL\("(INSERT OR IGNORE INTO hc_step_segment[^"]+)"')
        self.visible_sql = self.sql(r'sql\.execSQL\("(INSERT OR REPLACE INTO hc_step_visible[^"]+)"')

    def sql(self, pattern):
        return re.search(pattern, self.source).group(1)

    def tombstoned(self, source, record):
        if not self.fenced:
            return False
        query = self.sql(r'sql\.query\("(SELECT 1 FROM hc_sdk_deleted WHERE source=\? AND record=\?)"')
        return self.db.execute(query, (source, record)).fetchone() is not None

    def delete(self, source, record, step=False):
        if self.fenced:
            fence = self.sql(r'sql\.execSQL\("(INSERT OR IGNORE INTO hc_sdk_deleted VALUES\(\?,\?\))"')
            self.db.execute(fence, (source, record))
        if step:
            visible = self.sql(r'sql\.execSQL\("(DELETE FROM hc_step_visible WHERE source=\? AND record=\?)"')
            self.db.execute(visible, (source, record))
            update = self.sql(r'sql\.execSQL\("(UPDATE hc_step_segment SET deleted=1 WHERE source=\? AND record=\?)"')
            self.db.execute(update, (source, record))
        else:
            event = self.sql(r"sql\.execSQL\(\"\"\"(INSERT OR IGNORE INTO hc_event\s+SELECT source,origin,record,NULL,'sdk-deletion','deleted'[\s\S]*?)\"\"\"")
            head = self.sql(r"sql\.execSQL\(\"\"\"(INSERT OR REPLACE INTO hc_head\s+SELECT source,origin,record,NULL,raw,1 FROM hc_event[\s\S]*?)\"\"\"")
            self.db.execute(event, (source, record))
            self.db.execute(head, (source, record))

    def upsert(self, source, record):
        if self.tombstoned(source, record):
            return
        insert = self.sql(r'sql\.execSQL\("(INSERT OR REPLACE INTO hc_head VALUES\(\?,\?,\?,\?,\?,\?\))"')
        self.db.execute(insert, (source, 'vendor', record, 1, 'raw', 0))

    def step(self, source, record, raw='raw'):
        if self.tombstoned(source, record):
            return
        if raw is not None or not self.fenced:
            self.db.execute(self.step_sql, (source, record, raw))
        self.db.execute(self.visible_sql, (source, record, 100, 200))

    def count(self, query, args=()):
        return self.db.execute(query, args).fetchone()[0]

    def test_delete_unknown_fences_late_fact(self):
        self.delete('s', 'unknown')
        self.upsert('s', 'unknown')
        self.assertEqual(0, self.count('SELECT count(*) FROM hc_head WHERE source=? AND deleted=0',('s',)))
        self.assertEqual(0, self.count('SELECT count(*) FROM hc_event'))

    def test_deleted_segment_never_reenters_visible_index(self):
        self.step('s', 'known')
        self.delete('s', 'known',step=True)
        self.delete('s', 'unknown',step=True)
        self.step('s', 'known')
        self.step('s', 'unknown')
        self.assertEqual(0, self.count('SELECT count(*) FROM hc_step_visible WHERE source=? AND start_ms<? AND end_ms>?',('s',200,100)))
        self.assertEqual(1, self.count('SELECT count(*) FROM hc_step_segment WHERE deleted=1'))

    def test_clipped_interval_has_no_raw_evidence(self):
        self.step('s', 'clipped',raw=None)
        self.assertEqual(1, self.count('SELECT count(*) FROM hc_step_visible'))
        self.assertEqual(0, self.count('SELECT count(*) FROM hc_step_segment'))

    def test_recovered_legacy_step_tombstones_clear_old_visible(self):
        if not self.fenced:
            self.skipTest("old source has no independent SDK deletion table")
        self.db.execute(self.step_sql,('s','old','raw'))
        self.db.execute("UPDATE hc_step_segment SET deleted=1 WHERE source=? AND record=?",('s','old'))
        self.db.execute(self.visible_sql,('s','old',100,200))
        backfill=self.sql(r'sql\.execSQL\("""(INSERT OR IGNORE INTO hc_sdk_deleted\s+SELECT DISTINCT source,record FROM hc_step_segment[\s\S]*?)"""')
        clear=self.sql(r'sql\.execSQL\("""(DELETE FROM hc_step_visible WHERE source=\? AND record IN[\s\S]*?)"""')
        self.db.execute(backfill,('s',))
        self.db.execute(clear,('s','s'))
        self.step('s','old')
        self.assertEqual(0,self.count('SELECT count(*) FROM hc_step_visible'))
        self.assertTrue(self.tombstoned('s','old'))

    def test_rollback_and_source_scope(self):
        self.delete('s', 'id')
        self.db.rollback()
        self.upsert('s', 'id')
        self.assertEqual(1, self.count('SELECT count(*) FROM hc_head WHERE source=?',('s',)))
        self.delete('s', 'another')
        self.upsert('elsewhere', 'another')
        self.assertEqual(1, self.count('SELECT count(*) FROM hc_head WHERE source=?',('elsewhere',)))


if __name__ == '__main__':
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    SOURCE = pathlib.Path(sys.argv[1]).read_text(encoding='utf-8')
    unittest.main(argv=[sys.argv[0]],verbosity=2)
