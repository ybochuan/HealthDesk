import hashlib
import json
import sqlite3
import unittest
from dataclasses import replace
import source_contract as sc
from ordinary_f0 import (
    Reject, OrdinarySource, ordinary_stage, inspect_ordinary, RestoreProof,
    fixture_receipt, lookup_historical, current_locator, exact_lookup,
    source_db, key
)

OWNER="a"*32;MEMBER="b"*32;BINDING="c"*32;NEW_OWNER="d"*32;NEW_MEMBER="e"*32
NAMESPACE="android.manual.weight";INSTANCE="f"*32;BATCH="1"*32;RECORD="2"*32

class FrozenLegacyTests(unittest.TestCase):
    def test_all_frozen_sources_and_lock_verified_and_static_old_scope_boundary(self):
        self.assertEqual(len(sc.S),12)
        self.assertEqual(sc.rust_lock()["rusqlite"][0],"0.37.0")
        self.assertTrue(sc.static_boundary())
    def test_legacy_plain_no_reserved_header_is_not_rejected_by_this_specific_gate(self):
        with sqlite3.connect(":memory:") as db:
            self.assertFalse(sc.legacy_reserved(db))
    def test_actual_v2_header_proved_exact_layout_and_legacy_reject(self):
        db=sqlite3.connect(":memory:");ref=sqlite3.connect(":memory:")
        try:
            db.executescript(sc.OLD_HEADER_DDL);ref.executescript(sc.OLD_HEADER_DDL)
            db.execute("INSERT INTO member_archive_scope_v2 VALUES(1,?,?)",("synthetic-not-authenticated","a"*64))
            self.assertTrue(sc.legacy_reserved(db))
            self.assertTrue(sc.v2_layout_fixture(db,ref))
            with self.assertRaises(Reject):inspect_ordinary(db)
        finally:db.close();ref.close()
    def test_legacy_reserved_main_case_view_index_and_temp_are_rejected(self):
        samples=[
            "CREATE TABLE MeMbEr_ArChIvE_sCoPe_FUTURE(x)",
            "CREATE VIEW member_archive_scope_unknown AS SELECT 1",
            "CREATE TABLE unrelated(x);CREATE INDEX MEMBER_ARCHIVE_SCOPE_future ON unrelated(x)",
            "CREATE TEMP TABLE member_archive_scope_temp(x)",
            "CREATE TABLE unrelated(x);CREATE TEMP TRIGGER member_archive_scope_temp AFTER INSERT ON unrelated BEGIN SELECT 1;END;"
        ]
        for ddl in samples:
            with self.subTest(ddl=ddl):
                db=sqlite3.connect(":memory:")
                try:
                    db.executescript(ddl)
                    self.assertTrue(sc.legacy_reserved(db))
                finally:db.close()
    def test_old_v2_gate_rejects_tampered_empty_or_extra_temp_attached_shape(self):
        ref=sqlite3.connect(":memory:");ref.executescript(sc.OLD_HEADER_DDL)
        for variation in ("empty","changed","temp","attached"):
            db=sqlite3.connect(":memory:")
            try:
                if variation=="changed":
                    db.execute("CREATE TABLE member_archive_scope_v2(slot,payload,digest)")
                    db.execute("INSERT INTO member_archive_scope_v2 VALUES(1,'x','y')")
                else:
                    db.executescript(sc.OLD_HEADER_DDL)
                    if variation!="empty":
                        db.execute("INSERT INTO member_archive_scope_v2 VALUES(1,?,?)",("x","a"*64))
                    if variation=="temp":db.execute("CREATE TEMP TABLE unrelated(x)")
                    if variation=="attached":db.execute("ATTACH DATABASE ':memory:' AS other")
                self.assertFalse(sc.v2_layout_fixture(db,ref))
            finally:db.close()
        ref.close()

class OrdinaryArtifactTests(unittest.TestCase):
    def stage(self,variant,rows=None,scope="ordinary-only-f0",verified_layout=True):
        src=source_db(variant,rows)
        try:
            owner=OrdinarySource(src,verified_layout)
            result=ordinary_stage(owner,scope)
            return src,owner,result
        except:
            src.close()
            raise
    def test_new_marker_rejected_by_actual_old_reserved_and_v2_exact_layout_gate(self):
        src,owner,out=self.stage("absent")
        ref=sqlite3.connect(":memory:");ref.executescript(sc.OLD_HEADER_DDL)
        try:
            self.assertTrue(sc.legacy_reserved(out))
            self.assertFalse(sc.v2_layout_fixture(out,ref))
            self.assertEqual(inspect_ordinary(out)["coverage"],["ordinary-fact"])
        finally:src.close();out.close();ref.close()
    def test_actual_sqlite_artifact_noninterference_presence_data_and_schema_not_read(self):
        baseline=None
        for variant in ("absent","empty","present-a","present-b","locked-fixture","malformed-fixture","deletion-fixture"):
            src,owner,out=self.stage(variant)
            try:
                result=inspect_ordinary(out)
                artifact=out.serialize()
                state=(result,sc.schema_objects(out),artifact,tuple(owner.trace),tuple(owner.reads))
                if baseline is None:baseline=state
                else:self.assertEqual(state,baseline)
                self.assertEqual(owner.denied,[])
                self.assertEqual({t for t,c in owner.reads},{"ordinary_fact"})
                self.assertNotIn(b"synthetic-excluded-sentinel",artifact)
                self.assertNotIn(b"excluded_fixture",artifact)
                self.assertEqual(len(owner.trace),1)
            finally:src.close();out.close()
    def test_sqlite_authorizer_real_rejects_attempt_to_probe_schema_or_excluded_data(self):
        db=source_db("present-a");owner=OrdinarySource(db,True)
        try:
            with self.assertRaises(sqlite3.DatabaseError):
                db.execute("SELECT name FROM sqlite_schema WHERE name='excluded_fixture'").fetchall()
            with self.assertRaises(sqlite3.DatabaseError):
                db.execute("SELECT count(*) FROM excluded_fixture").fetchall()
            self.assertTrue(owner.denied)
        finally:db.close()
    def test_excluded_reference_rejected_by_type_without_target_existence_query(self):
        rows=[("ordinary-1","60.00","excluded","fixture-target")]
        baseline=None
        for variant in ("absent","present-a","empty"):
            src=source_db(variant,rows);owner=OrdinarySource(src,True)
            try:
                with self.assertRaises(Reject) as ex:ordinary_stage(owner,"ordinary-only-f0")
                state=(str(ex.exception),tuple(owner.trace),tuple(owner.reads),tuple(owner.denied))
                if baseline is None:baseline=state
                else:self.assertEqual(state,baseline)
                self.assertEqual(str(ex.exception),"unsupported")
                self.assertEqual(owner.denied,[])
                self.assertEqual(len(owner.trace),1)
            finally:src.close()
    def test_unknown_reference_same_neutral_rejection_only_ordinary_projection_read(self):
        db=source_db("absent",[("a","0.00","unsupported-kind","opaque")]);owner=OrdinarySource(db,True)
        try:
            with self.assertRaisesRegex(Reject,"^unsupported$"):ordinary_stage(owner,"ordinary-only-f0")
            self.assertEqual(owner.denied,[])
            self.assertEqual(len(owner.trace),1)
        finally:db.close()
    def test_known_ordinary_reference_closure_and_original_zero(self):
        src,owner,out=self.stage("present-a",[("a","0.00","none",None),("b","60.00","ordinary","a")])
        try:
            facts=inspect_ordinary(out)["rows"]
            self.assertEqual(facts,[["a","0.00","none",None],["b","60.00","ordinary","a"]])
        finally:src.close();out.close()
    def test_broken_ordinary_reference_rolls_back_no_output(self):
        db=source_db("present-a",[("a","0.00","ordinary","missing")]);owner=OrdinarySource(db,True)
        try:
            with self.assertRaisesRegex(Reject,"^unsupported$"):ordinary_stage(owner,"ordinary-only-f0")
            self.assertEqual(owner.denied,[])
        finally:db.close()
    def test_wrong_scope_or_unknown_layout_refusal_before_any_query(self):
        for scope,known in (("Full",True),("HealthOnly",True),("ordinary-only-f0",False),("unknown",True)):
            db=source_db("present-a");owner=OrdinarySource(db,known)
            try:
                with self.assertRaisesRegex(Reject,"^unsupported$"):ordinary_stage(owner,scope)
                self.assertEqual(owner.trace,[]);self.assertEqual(owner.reads,[])
            finally:db.close()
    def test_new_reader_refuses_plain_legacy_snapshot_and_tampered_output_layout(self):
        legacy=sqlite3.connect(":memory:")
        try:
            legacy.execute("CREATE TABLE old_fixture(x)")
            with self.assertRaises(Reject):inspect_ordinary(legacy)
        finally:legacy.close()
        src,owner,out=self.stage("absent")
        try:
            out.execute("CREATE TABLE unknown_extra(x)")
            with self.assertRaises(Reject):inspect_ordinary(out)
        finally:src.close();out.close()
    def test_new_reader_rejects_manifest_digest_or_ordinary_data_tamper(self):
        src,owner,out=self.stage("absent")
        try:
            out.execute("UPDATE ordinary_fact SET reading='tampered'")
            with self.assertRaises(Reject):inspect_ordinary(out)
        finally:src.close();out.close()

class HistoricalReceiptTests(unittest.TestCase):
    def setUp(self):
        self.db=sqlite3.connect(":memory:")
        self.db.execute("PRAGMA foreign_keys=ON")
        for ddl in sc.RECEIPT_DDL:self.db.execute(ddl)
        self.old=key(OWNER,MEMBER,BINDING,1,NAMESPACE,INSTANCE,BATCH)
        self.digest=hashlib.sha256(b"synthetic-original-batch").hexdigest()
        fixture_receipt(self.db,self.old,self.digest,RECORD)
        self.proof=RestoreProof(NEW_OWNER,NEW_MEMBER,"manifest-fixture",OWNER,MEMBER,BINDING,
                                "new-r1",RECORD,NAMESPACE,INSTANCE,1,BATCH,self.digest,True)
    def tearDown(self):self.db.close()
    def test_native_partition_formula_generation_stable_fact_and_distinct_receipt(self):
        later=key(OWNER,MEMBER,BINDING,2,NAMESPACE,INSTANCE,BATCH)
        self.assertEqual(sc.fact_ns(self.old.partition,NAMESPACE),sc.fact_ns(later.partition,NAMESPACE))
        self.assertNotEqual(sc.receipt_ns(self.old.partition,1,NAMESPACE),sc.receipt_ns(later.partition,2,NAMESPACE))
        self.assertNotEqual(self.old.partition,sc.partition(NEW_OWNER,NEW_MEMBER,BINDING))
    def test_actual_receipt_key_includes_generation_omits_digest_fact_key_omits_generation(self):
        # Same source scope/gen/batch key cannot gain a second receipt by changing digest.
        with self.assertRaises(sqlite3.IntegrityError):
            fixture_receipt(self.db,self.old,"different",RECORD)
        # Same binding, later generation is a distinct receipt identity, not a distinct fact identity.
        gen2=key(OWNER,MEMBER,BINDING,2,NAMESPACE,INSTANCE,BATCH)
        fixture_receipt(self.db,gen2,self.digest,RECORD,include_fact=False)
        self.assertEqual(self.db.execute("SELECT count(*) FROM r2_receipt").fetchone()[0],2)
        self.assertEqual(self.db.execute("SELECT count(*) FROM r2_fact").fetchone()[0],1)
        with self.assertRaises(sqlite3.IntegrityError):
            self.db.execute("INSERT INTO r2_fact VALUES(2,?,?,?,?,?,?)",
                        (sc.fact_ns(gen2.partition,NAMESPACE),INSTANCE,RECORD,1,2,0))
    def test_old_current_locator_new_owner_returns_none_while_verified_bridge_history_only(self):
        restored=sqlite3.connect(":memory:")
        try:
            self.db.commit();self.db.backup(restored)
            newkey=current_locator(self.proof)
            self.assertIsNone(exact_lookup(restored,newkey))
            self.assertIsNotNone(exact_lookup(restored,self.old))
            status=lookup_historical(restored,self.proof,NEW_OWNER,NEW_MEMBER,"manifest-fixture","new-r1",self.digest,True)
            self.assertEqual(status,{"status":"historical-committed","current_ack":False,"allow_send":False})
        finally:restored.close()
    def test_wrong_scope_or_proof_ref_generation_or_digest_neutral_unknown(self):
        for kwargs in (
            {"owner":"0"*32},{"member":"0"*32},{"manifest":"bad"},{"local_record":"wrong"},{"digest":"bad"},{"authorized":False}
        ):
            defaults=dict(owner=NEW_OWNER,member=NEW_MEMBER,manifest="manifest-fixture",local_record="new-r1",digest=self.digest,authorized=True)
            defaults.update(kwargs)
            result=lookup_historical(self.db,self.proof,**defaults)
            self.assertEqual(result,{"status":"unknown","current_ack":False,"allow_send":False})
        for proof in (replace(self.proof,generation=9),replace(self.proof,verified=False),replace(self.proof,origin_record="different"),replace(self.proof,binding="0"*32),replace(self.proof,origin_account="0"*32)):
            self.assertEqual(lookup_historical(self.db,proof,NEW_OWNER,NEW_MEMBER,"manifest-fixture","new-r1",self.digest,True)["status"],"unknown")
    def test_corrupt_synthetic_receipt_digest_or_key_payload_never_historical_success(self):
        self.db.execute("UPDATE r2_receipt SET digest=zeroblob(32)")
        self.assertEqual(lookup_historical(self.db,self.proof,NEW_OWNER,NEW_MEMBER,"manifest-fixture","new-r1",self.digest,True)["status"],"unknown")
    def test_original_fact_position_missing_not_verified_receipt(self):
        self.db.execute("DELETE FROM r2_fact")
        self.assertEqual(lookup_historical(self.db,self.proof,NEW_OWNER,NEW_MEMBER,"manifest-fixture","new-r1",self.digest,True)["status"],"unknown")

if __name__=="__main__":unittest.main()

