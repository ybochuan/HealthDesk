import copy
import hashlib
import json
import unittest
from t08_archive_model import (
    ArchiveModel, Approval, Reject, canonical_hash, make_model
)

def fixture():
    s="fixture-origin-A"
    return {
        "format":"t08-fixture-schema1", "snapshot":"fixture-snapshot-1","origin":s,"role":"self",
        "revisions":[
            {"space":s,"record":"w1","revision":"r1","parent":None,"operation":"o1","action":"CREATE","raw":"60.00"},
            {"space":s,"record":"w1","revision":"r2","parent":"r1","operation":"o2","action":"CORRECT","raw":"61.00"},
            {"space":s,"record":"w1","revision":"r3","parent":"r2","operation":"o3","action":"VOID","raw":"61.00"},
        ],
        "heads":{"w1":"r3"},
        "draft":{"space":s,"record":"w1","parent":"r2","version":4,"raw":""},
        "tombstones":[{"space":s,"source":"fixture-hc","record":"h1","version":"t2"}],
        "outbox":[{"space":s,"binding":"original-binding","generation":3,"batch":"b1",
                   "digest":hashlib.sha256(b"synthetic-wire").hexdigest(),"revision":"r2","state":"UNKNOWN",
                   "body":"synthetic-wire"}]
    }

class T08DesignModelTest(unittest.TestCase):
    def setUp(self):
        self.db=make_model()
        self.a=fixture()
        self.digest=canonical_hash(self.a)
        self.ap=Approval(self.a["origin"],"new-space-C","new-slot-C","restore-op-1",True)
    def tearDown(self):
        self.db.close()
    def restore(self,a=None,ap=None,digest=None,callback=lambda _:None):
        a=self.a if a is None else a
        return self.db.restore(a,canonical_hash(a) if digest is None else digest,
                               self.ap if ap is None else ap,callback)
    def assert_unchanged(self,before):
        self.assertEqual(self.db.rows(),before)
    def test_positive_new_identity_origin_and_draft_preserved(self):
        old=self.db.rows()
        self.assertEqual(self.restore(),"committed")
        self.assertEqual(self.db.visible("new-space-C"),1)
        rows=self.db.actual_revisions("new-space-C")
        self.assertEqual(len(rows),3)
        self.assertEqual([json.loads(row["original"]) for row in rows],self.a["revisions"])
        self.assertNotEqual(rows[0]["local_revision"],"r1")
        self.assertEqual(rows[1]["local_parent"],rows[0]["local_revision"])
        self.assertEqual(rows[2]["local_parent"],rows[1]["local_revision"])
        self.assertEqual(len({r["local_revision"] for r in rows}),3)
        self.assertEqual(self.db.draft("new-space-C")["original"],json.dumps(self.a["draft"],sort_keys=True,separators=(",",":")))
        self.assertEqual(self.db.head("new-space-C","w1")["action"],"VOID")
        self.assertEqual(self.db.existing_records(),old["published_baseline"])
    def test_unknown_transfer_remains_quarantine_not_send_and_no_new_freeze(self):
        self.assertEqual(self.restore(),"committed")
        hold=self.db.holds("new-space-C")[0]
        self.assertEqual(json.loads(hold["original"]),self.a["outbox"][0])
        self.assertEqual(hold["status"],"review-required")
        self.assertFalse(self.db.can_resend("new-space-C","w1"))
    def test_tombstone_retained_not_resurrected(self):
        self.restore()
        self.assertEqual(self.db.tombstone("new-space-C","h1"),self.a["tombstones"][0])
        self.assertFalse(self.db.can_replay_source("new-space-C","h1"))
    def test_wrong_digest_no_write(self):
        before=self.db.rows()
        with self.assertRaises(Reject): self.restore(digest="0"*64)
        self.assert_unchanged(before)
    def test_unknown_schema_rejected(self):
        before=self.db.rows()
        a=copy.deepcopy(self.a);a["format"]="fixture-future"
        with self.assertRaises(Reject): self.restore(a)
        self.assert_unchanged(before)
    def test_credential_or_cursor_never_imported(self):
        before=self.db.rows()
        for forbidden in ("keystore_key","permission","hc_cursor","active_grant","task"):
            a=copy.deepcopy(self.a);a[forbidden]="fixture-should-not-flow"
            with self.assertRaises(Reject): self.restore(a)
        a=copy.deepcopy(self.a);a["outbox"][0]["task"]="fixture-token"
        with self.assertRaises(Reject): self.restore(a)
        self.assert_unchanged(before)
    def test_wrong_scope_cross_member_row_rejected(self):
        before=self.db.rows()
        a=copy.deepcopy(self.a);a["revisions"][1]["space"]="fixture-origin-B"
        with self.assertRaises(Reject): self.restore(a)
        self.assert_unchanged(before)
    def test_missing_parent_wrong_head_or_missing_draft_ref_rejected(self):
        before=self.db.rows()
        for key in ("missing_parent","head","draft"):
            a=copy.deepcopy(self.a)
            if key=="missing_parent":a["revisions"][1]["parent"]="missing"
            if key=="head":a["heads"]["w1"]="r1"
            if key=="draft":a["draft"]["parent"]="missing"
            with self.assertRaises(Reject): self.restore(a)
        self.assert_unchanged(before)
    def test_duplicate_operation_or_outbox_key_conflict_rejected(self):
        before=self.db.rows()
        a=copy.deepcopy(self.a);a["revisions"][1]["operation"]="o1"
        with self.assertRaises(Reject): self.restore(a)
        a=copy.deepcopy(self.a);a["outbox"].append({**a["outbox"][0],"state":"PENDING"})
        with self.assertRaises(Reject): self.restore(a)
        self.assert_unchanged(before)
    def test_corrupt_frozen_body_digest_or_unknown_outbox_revision_rejected(self):
        before=self.db.rows()
        for key,val in (("body","tampered"),("revision","r-absent")):
            a=copy.deepcopy(self.a);a["outbox"][0][key]=val
            with self.assertRaises(Reject): self.restore(a)
        self.assert_unchanged(before)
    def test_existing_destination_or_slot_refused_without_replace(self):
        before=self.db.rows()
        for dest,slot in (("existing-space-X","new-slot-C"),("new-space-C","existing-slot-X")):
            ap=Approval(self.a["origin"],dest,slot,"restore-op-1",True)
            with self.assertRaises(Reject): self.restore(ap=ap)
        self.assert_unchanged(before)
    def test_scope_or_explicit_authorization_missing_refused(self):
        before=self.db.rows()
        for origin,granted in (("wrong-origin",True),(self.a["origin"],False)):
            ap=Approval(origin,"new-space-C","new-slot-C","restore-op-1",granted)
            with self.assertRaises(Reject): self.restore(ap=ap)
        self.assert_unchanged(before)
    def test_rollback_on_injected_failure_after_every_selected_step(self):
        before=self.db.rows()
        for stage in ("after-stage","after-facts","after-holds","before-publish"):
            def fail(point,target=stage):
                if point==target: raise Reject("fixture-write-failed")
            with self.assertRaises(Reject):self.restore(callback=fail)
            self.assert_unchanged(before)
            self.assertEqual(self.db.visible("new-space-C"),0)
    def test_revoke_before_publication_no_visible_or_staged_facts(self):
        before=self.db.rows()
        def revoke(stage):
            if stage=="before-publish":self.ap.live=False
        with self.assertRaises(Reject):self.restore(callback=revoke)
        self.assert_unchanged(before)
    def test_revoke_after_commit_retains_artifact_without_delivery_fresh_exact_reconcile(self):
        def revoke(stage):
            if stage=="after-commit":self.ap.live=False
        self.assertEqual(self.restore(callback=revoke),"unknown")
        self.assertEqual(self.db.visible("new-space-C"),1)
        self.assertEqual(self.db.reconcile(self.ap,self.digest),"unknown")
        fresh=Approval(self.a["origin"],"new-space-C","new-slot-C","restore-op-1",True)
        self.assertEqual(self.db.reconcile(fresh,self.digest),"committed")
        self.assertEqual(self.db.reconcile(fresh,"0"*64),"unknown")
        wrong=Approval(self.a["origin"],"new-space-D","new-slot-D","restore-op-1",True)
        self.assertEqual(self.db.reconcile(wrong,self.digest),"unknown")
        self.assertEqual(len(self.db.actual_revisions("new-space-C")),3)
    def test_operation_or_snapshot_duplicate_no_second_publish(self):
        self.restore()
        before=self.db.rows()
        with self.assertRaises(Reject):self.restore()
        other=Approval(self.a["origin"],"new-space-D","new-slot-D","restore-op-2",True)
        with self.assertRaises(Reject):self.restore(ap=other)
        self.assert_unchanged(before)
    def test_outbox_key_missing_and_active_state_refused(self):
        before=self.db.rows()
        a=copy.deepcopy(self.a);a["outbox"][0]["state"]="IN_FLIGHT"
        with self.assertRaises(Reject):self.restore(a)
        a=copy.deepcopy(self.a);del a["outbox"][0]["binding"]
        with self.assertRaises(Reject):self.restore(a)
        self.assert_unchanged(before)

    def test_verified_archive_changed_between_preview_and_publication_rolls_back(self):
        before=self.db.rows()
        def tamper(stage):
            if stage=="after-stage":self.a["revisions"][0]["raw"]="999.99"
        with self.assertRaises(Reject):self.restore(digest=self.digest,callback=tamper)
        self.assert_unchanged(before)
    def test_archive_role_cannot_silently_become_another_destination_role(self):
        before=self.db.rows()
        self.ap.role="delegate"
        with self.assertRaises(Reject):self.restore()
        self.assert_unchanged(before)
    def test_historical_committed_receipt_preserves_key_without_body_or_current_grant(self):
        a=copy.deepcopy(self.a);a["outbox"][0]["state"]="COMMITTED";a["outbox"][0]["body"]=None
        self.assertEqual(self.restore(a),"committed")
        row=self.db.holds("new-space-C")[0]
        self.assertEqual(json.loads(row["original"]),a["outbox"][0])
        self.assertEqual(row["status"],"review-required")
        self.assertFalse(self.db.can_resend("new-space-C","w1"))

    def test_historical_rejected_and_cancelled_receipts_are_not_active_tasks(self):
        for i,state in enumerate(("REJECTED","CANCELLED")):
            with self.subTest(state=state):
                model=make_model()
                try:
                    a=copy.deepcopy(self.a);a["outbox"][0]["state"]=state;a["outbox"][0]["body"]=None
                    self.assertEqual(model.restore(a,canonical_hash(a),self.ap,lambda _:None),"committed")
                    self.assertEqual(json.loads(model.holds("new-space-C")[0]["original"]),a["outbox"][0])
                    self.assertFalse(model.can_resend("new-space-C","w1"))
                finally:model.close()

if __name__=="__main__":
    unittest.main()

