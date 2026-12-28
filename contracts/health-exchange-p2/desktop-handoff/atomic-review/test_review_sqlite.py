"""Real SQLite, synthetic in-memory databases. No network or app database."""
from dataclasses import replace
import sqlite3
import unittest
from review_sqlite import *

class Atom(unittest.TestCase):
    def setUp(self):
        self.scope=Scope("account-A","member-A","binding-A","candidate.p2","phone-A","writer-A")
        self.native=Holder(self.scope,1,1,True)
        self.r=ReviewDb(self.scope.account,self.scope.member)
        self.r.authorize(self.native,once=True)
        self.batch=Batch(self.scope,1,1,"group-1",(
            Fact("a","client-A",1,"bp","120.00 mmHg;80.0 mmHg"),
            Fact("b","client-B",1,"cgm-series","trace:98.00 mg/dL;101.00 mg/dL"),
        ))
    def tearDown(self): self.r.close()
    def confirm(self,batch=None,holder=None,hook=None):
        holder=holder or self.native
        ticket=self.r.prepare(holder,batch or self.batch)
        self.assertIsNotNone(ticket)
        return self.r.confirm(holder,ticket,hook)
    def test_review_does_not_write_and_valid_group_is_atomic(self):
        empty=self.r.snapshot()
        ticket=self.r.prepare(self.native,self.batch)
        self.assertIsNotNone(ticket)
        self.assertEqual(self.r.snapshot(),empty)
        self.assertEqual(self.r.confirm(self.native,ticket),Outcome.LOCAL_TEST_COMMIT)
        self.assertEqual(self.r.summary(),(1,2,1))
        self.assertEqual(self.r.raw_values(),tuple(f.raw for f in self.batch.facts))
        self.assertEqual(self.r.confirm(self.native,ticket),Outcome.DENIED)
        self.assertFalse(self.r.production_send)
    def test_rollback_at_each_transaction_phase(self):
        empty=self.r.snapshot()
        for phase in ("after_receipt","after_first_fact","after_head","before_commit"):
            with self.subTest(phase=phase):
                def stop(p):
                    if p==phase: raise AbortTrial()
                self.assertEqual(self.confirm(hook=stop),Outcome.REVIEW)
                self.assertEqual(self.r.snapshot(),empty) # receipt, facts, head, marker all revert
        self.assertEqual(self.confirm(),Outcome.LOCAL_TEST_COMMIT) # one-time authorization not consumed on rollback
    def test_real_sql_constraint_failure_second_fact_does_not_leave_first_or_consume(self):
        empty=self.r.snapshot()
        self.r.member.execute("""CREATE TRIGGER test_fault BEFORE INSERT ON test_fact WHEN NEW.record_id='b'
                                 BEGIN SELECT RAISE(ABORT,'synthetic second insert rejected'); END""")
        self.assertEqual(self.confirm(),Outcome.REVIEW)
        self.assertEqual(self.r.snapshot(),empty)
        self.r.member.execute("DROP TRIGGER test_fault")
        self.assertEqual(self.confirm(),Outcome.LOCAL_TEST_COMMIT)
    def test_exact_content_replay_is_only_local_seen_and_conflict_is_neutral(self):
        self.assertEqual(self.confirm(),Outcome.LOCAL_TEST_COMMIT)
        prior=self.r.snapshot()
        self.assertEqual(self.confirm(),Outcome.SEEN)
        changed=replace(self.batch,facts=(self.batch.facts[0],replace(self.batch.facts[1],raw="changed")))
        self.assertEqual(self.confirm(changed),Outcome.REVIEW)
        self.assertEqual(self.r.snapshot(),prior)
    def test_once_is_partition_wide_even_after_generation_renewal(self):
        self.assertEqual(self.confirm(),Outcome.LOCAL_TEST_COMMIT)
        before=self.r.snapshot()
        renewed=Holder(self.scope,1,2,True)
        self.r.authorize(renewed,once=True)
        stale=self.r.prepare(self.native,self.batch); self.assertIsNone(stale)
        changed=replace(self.batch,generation=2,group_id="group-2")
        self.assertEqual(self.confirm(changed,renewed),Outcome.DENIED)
        self.assertEqual(self.r.snapshot(),before)
    def test_non_once_renewal_and_same_source_revision_rules(self):
        self.r.authorize(self.native,once=False)
        self.assertEqual(self.confirm(),Outcome.LOCAL_TEST_COMMIT)
        second=replace(self.batch,group_id="group-2",facts=(replace(self.batch.facts[0],revision=2,raw="original 121.00"),self.batch.facts[1]))
        self.assertEqual(self.confirm(second),Outcome.LOCAL_TEST_COMMIT)
        self.assertEqual(self.r.summary(),(2,3,1)) # unchanged second item not duplicated
        before=self.r.snapshot()
        conflict=replace(second,group_id="group-3",facts=(replace(second.facts[0],client="other-client",revision=3), second.facts[1]))
        self.assertEqual(self.confirm(conflict),Outcome.REVIEW)
        self.assertEqual(self.r.snapshot(),before)
    def test_review_bound_to_member_binding_generation_epoch_and_content(self):
        old=self.r.prepare(self.native,self.batch);self.assertIsNotNone(old)
        replacement=self.r.prepare(self.native,replace(self.batch,group_id="group-2"))
        self.assertIsNotNone(replacement)
        self.assertEqual(self.r.confirm(self.native,old),Outcome.DENIED)
        wrong=Holder(replace(self.scope,member="member-B"),1,1,True)
        self.assertEqual(self.r.confirm(wrong,replacement),Outcome.DENIED)
        self.assertEqual(self.r.summary(),(0,0,0))
        for wrong_scope in [replace(self.scope,binding="other"),replace(self.scope,provider="other"),replace(self.scope,instance="other"),replace(self.scope,issuer="other")]:
            self.assertIsNone(self.r.prepare(self.native,replace(self.batch,scope=wrong_scope)))
        self.assertIsNone(self.r.prepare(self.native,replace(self.batch,epoch=2)))
        self.assertIsNone(self.r.prepare(self.native,replace(self.batch,generation=2)))
        self.assertIsNone(self.r.prepare(self.native,replace(self.batch,facts=(self.batch.facts[0],self.batch.facts[0]))))
    def test_real_revocation_and_guard_loss_before_commit_rollback(self):
        ticket=self.r.prepare(self.native,self.batch);self.assertIsNotNone(ticket)
        self.r.revoke(self.scope.binding)
        self.assertEqual(self.r.confirm(self.native,ticket),Outcome.DENIED)
        self.assertEqual(self.r.summary(),(0,0,0))
        self.r.authorize(self.native,once=True)
        def lost(phase):
            if phase=="before_commit":self.native.active=False
        self.assertEqual(self.confirm(hook=lost),Outcome.DENIED)
        self.assertEqual(self.r.summary(),(0,0,0))
        self.native.active=True
        self.assertEqual(self.confirm(),Outcome.LOCAL_TEST_COMMIT)
    def test_postcommit_guard_loss_is_unknown_not_ack_and_local_recheck_sees(self):
        def lost(phase):
            if phase=="after_commit": self.native.active=False
        self.assertEqual(self.confirm(hook=lost),Outcome.UNKNOWN)
        self.assertEqual(self.r.summary(),(1,2,1)) # committed facts are not silently undone
        self.assertIsNone(self.r.prepare(self.native,self.batch))
        self.native.active=True
        self.assertEqual(self.confirm(),Outcome.SEEN)
    def test_restore_preserves_history_but_never_restores_live_grant_or_ticket(self):
        self.assertEqual(self.confirm(),Outcome.LOCAL_TEST_COMMIT)
        pending=self.r.prepare(self.native,self.batch)
        for account,member in (("account-A","member-B"),("account-B","member-A")):
            with self.assertRaises(Denied):self.r.restore_snapshot(account,member)
        restored=self.r.restore_snapshot("account-B","member-B")
        try:
            self.assertEqual(restored.summary(),(1,2,1))
            self.assertIsNone(restored.prepare(self.native,self.batch))
            self.assertEqual(restored.confirm(self.native,pending),Outcome.DENIED)
            new_scope=replace(self.scope,account="account-B",member="member-B",binding="binding-B")
            new_holder=Holder(new_scope,1,1,True);new_holder.principal="owner-B"
            new_batch=replace(self.batch,scope=new_scope)
            self.assertIsNone(restored.prepare(new_holder,new_batch))
            restored.authorize(new_holder,once=False) # explicit new synthetic owner
            t=restored.prepare(new_holder,new_batch);self.assertIsNotNone(t)
            self.assertEqual(restored.confirm(new_holder,t),Outcome.LOCAL_TEST_COMMIT)
            self.assertEqual(restored.summary(),(2,4,1)) # unrelated binding not silently merged into old partition
        finally: restored.close()
    def test_r2_durable_target_reservation_is_not_receipt_and_blocks_redirect(self):
        self.assertTrue(self.r.reserve_file_target("pack","slot","fixture.scale","instance","member-A"))
        self.assertEqual(self.r.summary(),(0,0,0))
        def stop(phase):
            if phase=="after_first_fact":raise AbortTrial()
        self.assertEqual(self.confirm(hook=stop),Outcome.REVIEW)
        self.assertEqual(self.r.summary(),(0,0,0))
        # A simulated member failure after the account route commits doesn't undo routing intent.
        self.assertFalse(self.r.reserve_file_target("pack","slot","fixture.scale","instance","member-B"))
        self.assertFalse(self.r.reserve_file_target("pack","slot-other","fixture.scale","instance","member-B"))
        self.assertTrue(self.r.reserve_file_target("pack","slot","fixture.scale","instance","member-A"))
        self.assertEqual(self.r.summary(),(0,0,0))
    def test_principal_is_distinct_from_subject_source_and_binding(self):
        ticket=self.r.prepare(self.native,self.batch);self.assertIsNotNone(ticket)
        other=Holder(self.scope,1,1,True)
        other.principal="different-operator"
        self.assertEqual(self.r.confirm(other,ticket),Outcome.DENIED)
        self.assertIsNone(self.r.prepare(other,self.batch))
        self.assertEqual(self.r.summary(),(0,0,0))
    def test_group_integrity_error_is_not_a_replay_success(self):
        self.assertEqual(self.confirm(),Outcome.LOCAL_TEST_COMMIT)
        self.r.member.execute("UPDATE test_receipt SET digest='broken'")
        self.assertEqual(self.confirm(),Outcome.REVIEW)

if __name__=="__main__":
    print("SQLite",sqlite3.sqlite_version,"synthetic in-memory only")
    unittest.main(verbosity=2)

