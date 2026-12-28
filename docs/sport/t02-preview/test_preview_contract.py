"""Standalone T02 synthetic contract. Real temporary file handles, no HealthDesk DB."""
import hashlib
from pathlib import Path
import tempfile
from dataclasses import replace
import unittest
from preview_contract import *

RAW=b"FIT-fixture:one immutable synthetic record"
OTHER=b"FIT-fixture:replacement synthetic record"

class TicketTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.path=Path(self.temp.name)/"selected.fit";self.path.write_bytes(RAW)
        self.live=FixtureNative()
        self.a=self.live.open("account-A","operator-A","member-A",epoch=3)
        self.stage=Stage(self.live)
    def tearDown(self):
        self.stage.clear()
        self.temp.cleanup()
    def begin(self,raw=RAW,hook=None):
        self.path.write_bytes(raw)
        with self.path.open("rb") as f:
            selected=self.live.select(self.a.token,f)
            self.assertIsNotNone(selected)
            return self.stage.preview(self.a.token,selected,hook)
    def ok(self):
        p=self.begin();self.assertIsNotNone(p);return p
    def test_real_selected_handle_snapshot_survives_path_replacement(self):
        with self.path.open("rb") as f:
            sel=self.live.select(self.a.token,f)
            replace=Path(self.temp.name)/"replacement.fit";replace.write_bytes(OTHER);replace.replace(self.path)
            p=self.stage.preview(self.a.token,sel)
        self.assertIsNotNone(p)
        self.assertEqual(sel.reads,1)
        self.assertEqual(self.stage._test_raw(p.ticket),RAW)
        self.assertEqual(p.file_hash,hashlib.sha256(RAW).hexdigest())
        self.assertEqual(self.path.read_bytes(),OTHER)
        before={x.name:x.read_bytes() for x in Path(self.temp.name).iterdir()}
        self.assertTrue(self.stage.review(self.a.token,p.ticket,p.approval_digest,"confirmed-utc"))
        self.assertEqual({x.name:x.read_bytes() for x in Path(self.temp.name).iterdir()},before)
        self.assertEqual(self.stage.count,0)
    def test_wrong_token_or_untrusted_path_does_not_read_or_disclose(self):
        with self.path.open("rb") as f:
            sel=self.live.select(self.a.token,f)
            self.assertIsNone(self.stage.preview("wrong",sel));self.assertEqual(sel.reads,0)
            self.assertIsNone(self.stage.preview(self.a.token,self.path)) # arbitrary path is not selection
            self.assertIsNone(self.stage.preview(self.a.token,RAW))
            p=self.stage.preview(self.a.token,sel)
        self.assertIsNotNone(p)
        self.assertFalse(self.stage.cancel("wrong",p.ticket))
        self.assertFalse(self.stage.review("wrong",p.ticket,p.approval_digest,"confirmed-utc"))
        self.assertEqual(self.stage.count,1) # unauthorized caller cannot consume rightful preview
    def test_picker_result_after_member_switch_and_a_return_is_rejected(self):
        with self.path.open("rb") as f:
            sel=self.live.select(self.a.token,f)
            self.live.open("account-A","operator-A","member-B",epoch=3)
            anew=self.live.open("account-A","operator-A","member-A",epoch=3)
            self.assertIsNone(self.stage.preview(anew.token,sel));self.assertEqual(sel.reads,0)
    def test_ticket_bound_to_account_actor_member_epoch_and_new_session(self):
        for case in ("other-member","other-account","other-actor","new-epoch","same-member-new-session"):
            with self.subTest(case=case):
                self.a=self.live.open("account-A","operator-A","member-A",epoch=3)
                p=self.ok()
                if case=="other-member": other=self.live.open("account-A","operator-A","member-B",3)
                elif case=="other-account":other=self.live.open("account-B","operator-A","member-A",3)
                elif case=="other-actor":other=self.live.open("account-A","operator-C","member-A",3)
                elif case=="new-epoch":other=self.live.open("account-A","operator-A","member-A",4)
                else:other=self.live.open("account-A","operator-A","member-A",3)
                self.assertFalse(self.stage.review(other.token,p.ticket,p.approval_digest,"confirmed-utc"))
                self.stage.sweep();self.assertEqual(self.stage.count,0)
    def test_late_revocation_after_read_parse_and_publication_is_discarded(self):
        for phase in ("after_read","after_parse","after_stage"):
            with self.subTest(phase=phase):
                self.a=self.live.open("account-A","operator-A","member-A",3)
                def revoke(name):
                    if name==phase:self.live.invalidate_os()
                self.assertIsNone(self.begin(hook=revoke))
                self.assertEqual(self.stage.count,0)
    def test_timeout_never_renews_session_and_includes_earlier_guard_deadline(self):
        self.a=self.live.open("account-A","operator-A","member-A",3,idle_remaining=45)
        p=self.ok();initial=self.live.current.deadline;self.assertEqual(initial,self.live.now+45)
        self.live.advance(44);self.assertEqual(self.live.current.deadline,initial)
        self.live.touch() # explicit current activity may renew current session, NOT prior capture
        self.live.advance(1)
        self.assertFalse(self.stage.review(self.a.token,p.ticket,p.approval_digest,"confirmed-utc"))
        self.stage.sweep();self.assertEqual(self.stage.count,0)
        p=self.ok();self.live.advance(TTL)
        self.assertFalse(self.stage.review(self.a.token,p.ticket,p.approval_digest,"confirmed-utc"))
        self.stage.sweep();self.assertEqual(self.stage.count,0)
    def test_timeout_during_parse_denies_without_publishing(self):
        def delay(phase):
            if phase=="after_parse":self.live.advance(TTL)
        self.assertIsNone(self.begin(hook=delay));self.assertEqual(self.stage.count,0)
    def test_cancel_and_expiry_scrub_owned_stage_buffer(self):
        p=self.ok();buf=self.stage._test_buffer(p.ticket)
        self.assertTrue(self.stage.cancel(self.a.token,p.ticket))
        self.assertEqual(bytes(buf),bytes(len(RAW)));self.assertEqual(self.stage.count,0)
        p=self.ok();buf=self.stage._test_buffer(p.ticket);self.live.advance(TTL);self.stage.sweep()
        self.assertEqual(bytes(buf),bytes(len(RAW)));self.assertEqual(self.stage.count,0)
        self.assertFalse(self.stage.review(self.a.token,p.ticket,p.approval_digest,"confirmed-utc"))
    def test_changed_bytes_fact_locator_parser_projection_or_day_rejects(self):
        for field in ("bytes","file_hash","fact_hash","locator","parser","projection","day"):
            with self.subTest(field=field):
                p=self.ok();self.stage._test_corrupt(p.ticket,field)
                self.assertFalse(self.stage.review(self.a.token,p.ticket,p.approval_digest,"confirmed-utc"))
                self.assertEqual(self.stage.count,0)
        p=self.ok()
        self.assertFalse(self.stage.review(self.a.token,p.ticket,p.approval_digest,"invented-local"))
        self.assertEqual(self.stage.count,0)
        p=self.ok()
        self.assertFalse(self.stage.review(self.a.token,p.ticket,"forged", "confirmed-utc"))
        self.assertEqual(self.stage.count,0)
    def test_actual_bounded_read_and_pending_limits(self):
        self.assertIsNone(self.begin(b"FIT-fixture:"+b"x"*MAX_BYTES))
        self.assertEqual(self.stage.count,0)
        for _ in range(TICKET_MAX): self.assertIsNotNone(self.begin())
        self.assertIsNone(self.begin());self.assertEqual(self.stage.count,TICKET_MAX)
        self.stage.clear()
        big=b"FIT-fixture:"+b"x"*(MAX_BYTES-len(b"FIT-fixture:"))
        for _ in range(STAGED_MAX//MAX_BYTES):self.assertIsNotNone(self.begin(big))
        self.assertEqual(self.stage.bytes_held,STAGED_MAX)
        self.assertIsNone(self.begin());self.assertEqual(self.stage.bytes_held,STAGED_MAX)
    def test_late_publish_rechecks_capacity_after_another_worker(self):
        for _ in range(TICKET_MAX-1):self.assertIsNotNone(self.begin())
        other=[]
        def interleave(phase):
            if phase=="after_parse":other.append(self.begin(OTHER))
        self.assertIsNone(self.begin(hook=interleave))
        self.assertIsNotNone(other[0]);self.assertEqual(self.stage.count,TICKET_MAX)
    def test_even_a_fixture_with_unchanged_token_cannot_change_owner_or_epoch(self):
        for changes in ({"account":"account-B"},{"operator":"operator-B"},{"member":"member-B"},{"epoch":4}):
            with self.subTest(changes=changes):
                self.a=self.live.open("account-A","operator-A","member-A",3)
                p=self.ok()
                # Explicit impossible-in-normal-native mutation solely tests tuple binding.
                self.live.current=replace(self.live.current,**changes)
                self.assertFalse(self.stage.review(self.a.token,p.ticket,p.approval_digest,"confirmed-utc"))
                self.stage.sweep();self.assertEqual(self.stage.count,0)
    def test_failure_after_staging_does_not_leave_preview_or_raw_buffer(self):
        buffers=[]
        def fail(phase):
            if phase=="after_stage":
                buffers.extend(x.raw for x in self.stage.pending.values())
                raise RuntimeError("synthetic worker failure")
        self.assertIsNone(self.begin(hook=fail))
        self.assertEqual(self.stage.count,0)
        self.assertEqual(bytes(buffers[0]),bytes(len(RAW)))
    def test_review_delivery_rechecks_after_slow_validation_and_scrubs_failures(self):
        p=self.ok();buf=self.stage._test_buffer(p.ticket)
        self.assertFalse(self.stage.review(self.a.token,p.ticket,p.approval_digest,"confirmed-utc",lambda _:self.live.invalidate_os()))
        self.assertEqual(bytes(buf),bytes(len(RAW)));self.assertEqual(self.stage.count,0)
        self.a=self.live.open("account-A","operator-A","member-A",3)
        p=self.ok();buf=self.stage._test_buffer(p.ticket)
        def fail(_):raise RuntimeError("synthetic review worker failure")
        self.assertFalse(self.stage.review(self.a.token,p.ticket,p.approval_digest,"confirmed-utc",fail))
        self.assertEqual(bytes(buf),bytes(len(RAW)));self.assertEqual(self.stage.count,0)
    def test_unsupported_or_unconfirmed_day_cannot_be_accepted(self):
        self.assertIsNone(self.begin(b"not a supported fake format"))
        p=self.begin(b"FIT-fixture:unknown-day");self.assertIsNotNone(p);self.assertFalse(p.ready)
        self.assertFalse(self.stage.review(self.a.token,p.ticket,p.approval_digest,"confirmed-utc"))

if __name__=="__main__":unittest.main(verbosity=2)

