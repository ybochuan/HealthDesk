"""Isolated SQLite contract tests. Deliberately no live DB or profile opener."""
import json
import sqlite3
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
DDL = (HERE/'candidate.sql').read_text()
LEGACY = set(json.loads((HERE/'legacy-contract.json').read_text())['raw'])
SPORT = {3200+n for n in LEGACY if n>=11}

def schema(db):
    return db.execute('SELECT type,name,tbl_name,sql FROM sqlite_schema ORDER BY type,name,tbl_name').fetchall()

def make():
    db = sqlite3.connect(':memory:')
    db.executescript('PRAGMA foreign_keys=ON; CREATE TABLE activity_events(seq INTEGER PRIMARY KEY,payload TEXT NOT NULL);')
    return db

def insert_batch(db):
    db.execute("INSERT INTO sport_import_batch VALUES('batch',1,1,'FIT',zeroblob(32),'confirmed','op',zeroblob(32))")

class Schema(unittest.TestCase):
    def setUp(self):
        self.db = make()
        self.addCleanup(self.db.close)

    def test_matrix(self):
        self.assertEqual((len(LEGACY),len(SPORT),LEGACY&SPORT),(90,80,set()))
        for raw in range(-1,6401):
            # Enumerate flags independently of the frozen raw list.
            high,base = divmod(raw,100)
            member, cabinet, r2, device, manual = (bool(high & (1<<i)) for i in range(5))
            valid = 11<=base<=15 and (not manual or device) and (not device or r2)
            self.assertEqual(raw in LEGACY, 1<=raw<=10 or (valid and 0<=high<32))
            self.assertEqual(raw in SPORT, valid and 32<=high<64)

    def test_exact_objects(self):
        self.db.executescript(DDL)
        expected = schema(self.db)
        self.assertEqual(sum(t=='table' for t,*_ in expected),9)
        for t,name,_,sql in expected:
            if sql and name.startswith('sport_'):
                altered = make()
                altered.executescript('PRAGMA foreign_keys=OFF;'+DDL)
                altered.execute(f'DROP {t} {name}')
                self.assertNotEqual(schema(altered), expected)
                altered.close()
        self.db.execute('CREATE VIEW extra AS SELECT 1')
        self.assertNotEqual(schema(self.db),expected)
        altered = make()
        altered.executescript(DDL.replace('1 AND 256','1 AND 257'))
        self.assertNotEqual(schema(altered),expected)
        altered.close()

    def test_missing_receipt_rolls_back_format(self):
        before = schema(self.db)
        self.db.executescript('PRAGMA user_version=11; BEGIN IMMEDIATE;'+DDL+'PRAGMA user_version=3211;')
        insert_batch(self.db)
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.commit()
        self.db.rollback()
        self.assertEqual(schema(self.db),before)
        self.assertEqual(self.db.execute('PRAGMA user_version').fetchone(),(11,))

    def test_constraints(self):
        db=self.db
        db.executescript(DDL)
        insert_batch(db)
        db.execute("INSERT INTO sport_operation VALUES('op','sportImport',zeroblob(32),0,'batch',NULL,x'01',0)")
        db.execute("INSERT INTO sport_source VALUES('s',1,'batch','FIT','local','file',zeroblob(32),zeroblob(32),'session/0',1,1,zeroblob(32),'s',0,'file')")
        db.execute("INSERT INTO sport_session VALUES('s',1,'CYCLING','2',0,59000,'UTC',0,0,x'',59000,56500,NULL,x'01')")
        db.execute("INSERT INTO activity_events VALUES(1,'{}')")
        db.execute("INSERT INTO sport_link VALUES('a','s',1,'sportImport',1,'attached')")
        db.execute("INSERT INTO sport_activity_head VALUES('a','s',1,1,1)")
        db.execute("INSERT INTO sport_stream_chunk VALUES('s',1,'POWER',0,0,51000,256,1,zeroblob(65536),zeroblob(32))")
        db.execute("INSERT INTO sport_interval VALUES('s',1,'lap',0,0,30000,x'01','SOURCE','unknown')")
        db.commit()
        self.assertEqual(db.execute('PRAGMA foreign_key_check').fetchall(),[])
        for sql in ["UPDATE sport_stream_chunk SET point_count=257",
                    "UPDATE sport_stream_chunk SET payload=zeroblob(65537)",
                    "UPDATE sport_stream_chunk SET sha256=zeroblob(31)",
                    "UPDATE sport_session SET timer_ms=59001",
                    "UPDATE sport_interval SET end_elapsed_ms=0",
                    "INSERT INTO sport_link VALUES('b','s',1,'sportAttach',1,'attached')",
                    "UPDATE sport_activity_head SET revision=2",
                    "DELETE FROM sport_source"]:
            with self.subTest(sql=sql), self.assertRaises(sqlite3.IntegrityError):
                db.execute(sql)

if __name__ == '__main__':
    unittest.main()
