"""SD02 T03-T05 declaration-only gap probes, pinned to 2518352.
These checks expose what the current candidate DDL does NOT prove.
No production layout, marker, profile, migration, IPC, or FIT parser execution.
"""
import hashlib
from pathlib import Path
import re
import sqlite3
import unittest

import schema_test as frozen

ROOT=Path(__file__).resolve().parents[2]
PINS={
    'docs/sport/candidate.sql':'37a1eae4520765792addf5f2c0b2b55008115479',
    'docs/sport/schema_test.py':'e69d1ff2983f4259dd450a122bc4dd50e27865dd',
    'docs/sport/legacy-contract.json':'3f90c32a6a55f45d68c6ed5613e2a2703b164d73',
    'p1/core/src/sport/candidate.rs':'4c15e8a1e2341f8efd87eda2315883621d47779a',
}
def verify_frozen():
    for path,expected in PINS.items():
        data=(ROOT/path).read_bytes()
        actual=hashlib.sha1(("blob "+str(len(data))+"\0").encode()+data).hexdigest()
        if actual!=expected:
            raise RuntimeError("Frozen SD02 blob mismatch: "+path)
def hash_of(raw): return hashlib.sha256(raw).digest()

def original_receipt_query():
    code=(ROOT/'p1/core/src/sport/candidate.rs').read_text()
    start=code.index('fn stored_receipt(')
    end=code.index('struct Preview',start)
    found=re.findall(r'"(SELECT o\.receipt,b\.receipt_sha256,o\.canonical_request_digest,o\.action,o\.expected_revision,o\.batch_id,o\.target,b\.file_manifest\s+FROM sport_operation o JOIN sport_import_batch b ON b\.batch_id=o\.batch_id AND b\.commit_operation_id=o\.operation_id WHERE o\.operation_id=\?1)"',code[start:end],re.S)
    if len(found)!=1:
        raise RuntimeError("Frozen receipt query not found exactly once")
    return found[0]

class DeclarationGaps(unittest.TestCase):
    def setUp(self):
        verify_frozen()
        self.db=frozen.make()
        self.addCleanup(self.db.close)
        self.db.executescript(frozen.DDL)
        self.db.execute("INSERT INTO sport_import_batch VALUES('batch',1,1,'FIT',?,'confirmed','op',?)",
                        (hash_of(b'fixture-A'),hash_of(b'initial-receipt')))
        self.db.execute("INSERT INTO sport_operation VALUES('op','sportImport',?,0,'batch','a',?,1)",
                        (hash_of(b'fixture intent'),b'initial-receipt'))
        self.add_source('s',hash_of(b'owner-A'),hash_of(b'fixture-A'))
        self.db.execute("INSERT INTO sport_session VALUES('s',1,'CYCLING','CYCLING',0,59000,'UTC',0,0,x'',59000,56500,NULL,x'01')")
        # Intentionally NOT a valid ActivityEvent: DDL only stores opaque TEXT.
        self.db.executemany("INSERT INTO activity_events VALUES(?,?)",[(1,'{"synthetic":1}'),(2,'{"synthetic":2}')])
        self.db.execute("INSERT INTO sport_link VALUES('a','s',1,'sportImport',1,'attached')")
        self.db.execute("INSERT INTO sport_activity_head VALUES('a','s',1,1,1)")
        self.db.commit()
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(),[])
    def add_source(self,s,owner,file):
        self.db.execute("""INSERT INTO sport_source
            VALUES(?,1,'batch','FIT','local','file',?,?, 'fit:0',1,1,?,'ms',0,'file')""",
            (s,owner,file,hash_of(b'same normalized fact')))
    def fk_ok(self):
        self.db.commit()
        self.assertEqual(self.db.execute("PRAGMA foreign_key_check").fetchall(),[])

    def test_source_content_hash_is_not_authority_or_identity(self):
        # Same canonical facts from different raw bytes are not the same origin.
        self.add_source('alternate-file',hash_of(b'owner-A'),hash_of(b'fixture-B'))
        # Same bytes in another synthetic origin partition remain independent.
        self.add_source('other-owner',hash_of(b'owner-B'),hash_of(b'fixture-A'))
        self.fk_ok()
        self.assertEqual(self.db.execute("SELECT COUNT(DISTINCT source_id),COUNT(DISTINCT content_sha256) FROM sport_source").fetchone(),(3,1))
        with self.assertRaises(sqlite3.IntegrityError):
            self.add_source('invented-id',hash_of(b'owner-A'),hash_of(b'fixture-A'))
        self.db.rollback()

    def test_head_foreign_key_does_not_prove_active_link_or_matching_event(self):
        self.db.execute("UPDATE sport_link SET status='retired' WHERE activity_id='a'")
        self.fk_ok()  # The declaration admits an invalid derived head.
        self.assertEqual(self.db.execute("""SELECT COUNT(*) FROM sport_activity_head h JOIN sport_link l
            ON h.activity_id=l.activity_id AND h.primary_source_id=l.source_id AND h.revision=l.revision
            WHERE l.status='attached'""").fetchone(),(0,))
        self.db.execute("UPDATE sport_link SET status='attached' WHERE activity_id='a'")
        self.db.execute("UPDATE sport_activity_head SET active_event_seq=2 WHERE activity_id='a'")
        self.fk_ok()  # Separate event FK does not bind the original event to the source.
        self.assertEqual(self.db.execute("""SELECT COUNT(*) FROM sport_activity_head h JOIN sport_link l
            ON h.activity_id=l.activity_id AND h.primary_source_id=l.source_id AND h.revision=l.revision
            WHERE l.event_seq=h.active_event_seq""").fetchone(),(0,))

    def test_attachment_is_not_necessarily_primary_and_manual_primary_is_not_expressible(self):
        self.db.execute("DELETE FROM sport_activity_head WHERE activity_id='a'")
        self.fk_ok()
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM sport_link WHERE status='attached'").fetchone(),(1,))
        self.assertEqual(self.db.execute("SELECT COUNT(*) FROM sport_activity_head").fetchone(),(0,))
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO sport_activity_head VALUES('a',NULL,1,1,1)")
        self.db.rollback()

    def test_secondary_operation_receipt_is_not_reachable_through_import_only_query(self):
        q=original_receipt_query()
        before=self.db.execute(q,('op',)).fetchone()
        self.assertEqual(before[0],b'initial-receipt')
        self.db.execute("INSERT INTO sport_operation VALUES('undo','sportUndo',?,1,'batch','a',?,2)",
                        (hash_of(b'fixture undo intent'),b'undo-receipt'))
        self.fk_ok()
        # Declaration allows a later operation; the original import-only JOIN cannot read it.
        self.assertEqual(self.db.execute("SELECT receipt FROM sport_operation WHERE operation_id='undo'").fetchone(),(b'undo-receipt',))
        self.assertIsNone(self.db.execute(q,('undo',)).fetchone())
        self.assertEqual(self.db.execute(q,('op',)).fetchone(),before)

    def test_receipt_immutability_requires_runtime_proof_not_only_FK(self):
        before=self.db.execute(original_receipt_query(),('op',)).fetchone()
        self.assertEqual(hash_of(before[0]),before[1])
        self.db.execute("UPDATE sport_operation SET receipt=? WHERE operation_id='op'",(b'changed',))
        self.fk_ok()
        after=self.db.execute(original_receipt_query(),('op',)).fetchone()
        # DDL admits the update; current test-only stored_receipt checks this hash
        # on import, which must not be relaxed when independent operations arrive.
        self.assertNotEqual(after[0],before[0])
        self.assertNotEqual(hash_of(after[0]),after[1])

if __name__=='__main__': unittest.main()
