"""Exact SELECT from Kotlin against frozen 05e table DDL. Synthetic SQLite only."""
import pathlib, re, sqlite3, sys, unittest

class Admission(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:")
        self.addCleanup(self.db.close)
        for ddl in re.findall(r'sql\.execSQL\("""(CREATE TABLE IF NOT EXISTS hc_[\w\s\S]*?)"""\)', LEDGER):
            self.db.execute(ddl)
        self.db.execute("insert into hc_cursor values('A','scope','T',NULL,9,'pass',0)")
        self.db.execute("insert into hc_event values('A','o','id',2,'payload','active')")
        self.db.execute("insert into hc_head values('A','o','id',2,'payload',0)")
        self.db.execute("insert into hc_seen values('A','o','id','')")
        self.db.execute("insert into hc_sdk_identity values('A','id','o','client')")
    def selected(self,source='A',origin='o',record='id',serial='pass'):
        return self.db.execute(SQL,(source,origin,record,serial)).fetchall()
    def test_valid(self):
        self.assertEqual([('payload',2,'client')],self.selected())
    def test_previous_window_with_retained_history(self):
        self.db.execute("delete from hc_seen")
        self.assertEqual([],self.selected())
    def test_review_is_not_effective(self):
        self.db.execute("update hc_seen set tag='payload'")
        self.assertEqual([],self.selected())
    def test_deleted_head(self):
        self.db.execute("update hc_head set deleted=1")
        self.assertEqual([],self.selected())
    def test_sdk_fence_even_if_legacy_head_survives(self):
        self.db.execute("insert into hc_sdk_deleted values('A','id')")
        self.assertEqual([],self.selected())
    def test_other_source_tombstone_does_not_hide(self):
        self.db.execute("insert into hc_sdk_deleted values('B','id')")
        self.assertEqual(1,len(self.selected()))
    def test_wrong_anchor(self):
        self.db.execute("update hc_sdk_identity set origin='other'")
        self.assertEqual([],self.selected())
    def test_serial_and_base_page(self):
        self.assertEqual([],self.selected(serial='older'))
        self.db.execute("update hc_cursor set page=0")
        self.assertEqual([],self.selected())
    def test_wrong_origin_or_source_or_id(self):
        for kw in ({'source':'B'},{'origin':'other'},{'record':'other'}):
            self.assertEqual([],self.selected(**kw))
    def test_missing_active_event(self):
        self.db.execute("update hc_event set state='sdk-identity'")
        self.assertEqual([],self.selected())
    def test_revision_identity_including_null(self):
        self.db.execute("update hc_event set revision=NULL")
        self.assertEqual([],self.selected())
        self.db.execute("update hc_head set revision=NULL")
        self.assertEqual(1,len(self.selected()))
    def test_independent_review_does_not_replace_active(self):
        self.db.execute("insert into hc_seen values('A','o','id','unproved')")
        self.db.execute("insert into hc_event values('A','o','id',3,'unproved','conflict')")
        self.assertEqual([('payload',2,'client')],self.selected())

if __name__ == '__main__':
    LEDGER = pathlib.Path(sys.argv.pop(1)).read_text()
    # Missing implementation explicitly models no released value, not an unrelated syntax failure.
    m = re.search(r'const val HC_CURRENT_SDK_HEAD = """([\s\S]*?)"""', LEDGER)
    SQL = m.group(1) if m else "SELECT NULL,NULL,NULL WHERE ?=? AND ?=? AND 0"
    unittest.main(verbosity=2)
