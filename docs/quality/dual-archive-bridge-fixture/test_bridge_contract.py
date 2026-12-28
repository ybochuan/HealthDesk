import copy
import unittest
from bridge_contract import ordinary_archive, restore_bridge, historical_receipt, CursorModel, Reject

def origin():
    return {"space":"archive-original-A","subject":"historical-member-A","scope":"ordinary-vNext","source":"fixture-A"}
def receipt():
    return {"partition":"origin-partition-A","generation":2,"namespace":"fixture","instance":"inst-A",
            "batch":"original-batch-A","digest":"digest-original-A","record":"original-r1","state":"committed"}
def proof():
    return {"origin":origin(),"target":"current-new-A","manifest":"manifest-A",
            "mapping":{"new-r1":"original-r1"},"verified":True,"confirmed":True,
            "receipts":[receipt()]}
def view():
    return CursorModel(owner="current-new-A",epoch=11,generation=1,snapshot="new-snapshot-A",version="typed-vNext")

class BridgeModelTest(unittest.TestCase):
    def test_ordinary_backup_noninterference_for_excluded_fixture(self):
        base={"measurements":[{"id":"fixture-daily","value":"60.00"}],"activities":[]}
        a=ordinary_archive("ordinary-vNext",base)
        b=ordinary_archive("ordinary-vNext",{**base,"private_excluded":{"synthetic":"marker-1"}})
        c=ordinary_archive("ordinary-vNext",{**base,"private_excluded":{"synthetic":"entirely-different","count":17}})
        self.assertEqual(a,b);self.assertEqual(b,c)
        self.assertNotIn("private_excluded",repr(a))
    def test_ordinary_backup_deny_legacy_full_or_weather_healthonly_reinterpretation(self):
        for scope in ("Full","HealthOnly","missing"):
            with self.assertRaises(Reject):
                ordinary_archive(scope,{"measurements":[]})
    def test_ordinary_closed_allowlist_unknown_schema_or_mixed_record_reject(self):
        for input in ({"some_future_domain":[]},{"measurements":[{"id":"a","value":"0","unknown_link":"fixture"}]}):
            with self.assertRaises(Reject):
                ordinary_archive("ordinary-vNext",input)
    def test_projection_keeps_original_literal_zero_not_missing(self):
        a=ordinary_archive("ordinary-vNext",{"measurements":[{"id":"fixture","value":"0.00"}]})
        self.assertEqual(a["domains"]["measurements"],[{"id":"fixture","value":"0.00"}])
    def test_archived_original_receipt_is_historical_not_current_ack_and_no_old_grant(self):
        p=proof(); bridge=restore_bridge(p)
        self.assertEqual(historical_receipt(bridge,"current-new-A","new-r1",receipt(),True),"historical-committed")
        self.assertFalse(bridge["active_grants"])
        self.assertEqual(bridge["active_cursor"],None)
    def test_bridge_requires_validated_archive_explicit_confirmation_and_new_identity(self):
        for key,val in (("verified",False),("confirmed",False),("target","archive-original-A")):
            p=proof();p[key]=val
            with self.assertRaises(Reject):restore_bridge(p)
    def test_no_many_to_one_mapping_and_receipt_outside_mapped_lineage_rejected(self):
        p=proof();p["mapping"]["new-r2"]="original-r1"
        with self.assertRaises(Reject):restore_bridge(p)
        p=proof();p["receipts"][0]["record"]="unmapped"
        with self.assertRaises(Reject):restore_bridge(p)
    def test_wrong_current_owner_record_or_revoke_receipt_neutral_unknown(self):
        bridge=restore_bridge(proof())
        for owner,record,live in (("other-owner","new-r1",True),("current-new-A","unknown-r",True),("current-new-A","new-r1",False)):
            self.assertEqual(historical_receipt(bridge,owner,record,receipt(),live),"unknown")
    def test_original_receipt_exact_all_key_parts_generation_digest_conflict_unknown(self):
        bridge=restore_bridge(proof())
        for key in ("partition","generation","namespace","instance","batch","digest","record"):
            changed={**receipt(),key:("different" if key!="generation" else 3)}
            self.assertEqual(historical_receipt(bridge,"current-new-A","new-r1",changed,True),"unknown")
    def test_noncommitted_archived_receipt_still_unknown_not_sent(self):
        p=proof();p["receipts"][0]["state"]="unknown"
        bridge=restore_bridge(p)
        self.assertEqual(historical_receipt(bridge,"current-new-A","new-r1",receipt(),True),"unknown")
    def test_old_cursor_from_restore_or_stale_generation_snapshot_refused(self):
        m=view()
        for key,value in (("owner","old-owner"),("epoch",10),("generation",2),("snapshot","old-snapshot"),("version","R0-1")):
            stamp=m.stamp();stamp[key]=value
            self.assertEqual(m.commit(stamp,None,"c1",[("fact-1",1,"original")]),"denied")
        self.assertEqual(m.cursor,None);self.assertEqual(m.facts,{})
    def test_page_facts_and_cursor_commit_together_no_advance_after_failure(self):
        m=view()
        self.assertEqual(m.commit(m.stamp(),None,"c1",[("fact-1",1,"original")],fail=True),"unknown")
        self.assertIsNone(m.cursor);self.assertEqual(m.facts,{})
        self.assertEqual(m.commit(m.stamp(),None,"c1",[("fact-1",1,"original")]),"committed")
        self.assertEqual(m.cursor,"c1");self.assertEqual(m.facts,{("fact-1",1):"original"})
    def test_same_revision_conflict_does_not_overwrite_or_advance_cursor(self):
        m=view();m.commit(m.stamp(),None,"c1",[("fact-1",1,"original")])
        self.assertEqual(m.commit(m.stamp(),"c1","c2",[("fact-1",1,"changed")]),"review-required")
        self.assertEqual(m.cursor,"c1");self.assertEqual(m.facts,{("fact-1",1):"original"})
    def test_confirmed_new_revision_preserves_history_and_source_gap_is_not_deletion(self):
        m=view();m.commit(m.stamp(),None,"c1",[("fact-1",1,"old")])
        self.assertEqual(m.commit(m.stamp(),"c1","c2",[("fact-1",2,"new")]),"committed")
        self.assertEqual(m.commit(m.stamp(),"c2",None,[]),"committed")
        self.assertEqual(m.facts,{("fact-1",1):"old",("fact-1",2):"new"})
    def test_old_cursor_replay_or_revocation_does_not_write_new_page(self):
        m=view();m.commit(m.stamp(),None,"c1",[("fact-1",1,"old")]);stamp=m.stamp()
        self.assertEqual(m.commit(stamp,None,"c2",[("fact-2",1,"other")]),"denied")
        m.live=False
        self.assertEqual(m.commit(stamp,"c1","c2",[("fact-2",1,"other")]),"denied")
        self.assertEqual(m.cursor,"c1");self.assertEqual(m.facts,{("fact-1",1):"old"})

    def test_bridge_freezes_verified_mapping_and_original_receipt_after_caller_changes(self):
        p=proof();bridge=restore_bridge(p);p["mapping"]["new-r1"]="other-record";p["receipts"][0]["digest"]="tampered"
        self.assertEqual(historical_receipt(bridge,"current-new-A","new-r1",receipt(),True),"historical-committed")
    def test_terminal_page_cannot_be_reused_as_initial_cursor(self):
        m=view();self.assertEqual(m.commit(m.stamp(),None,None,[("fact-1",1,"old")]),"committed")
        self.assertEqual(m.commit(m.stamp(),None,"c1",[("fact-2",1,"new")]),"denied")
        self.assertEqual(m.facts,{("fact-1",1):"old"})
    def test_stale_revision_and_same_page_conflict_roll_back_all(self):
        m=view();m.commit(m.stamp(),None,"c1",[("fact-1",3,"head")])
        self.assertEqual(m.commit(m.stamp(),"c1","c2",[("fact-1",2,"stale")]),"review-required")
        self.assertEqual(m.commit(m.stamp(),"c1","c2",[("fact-2",1,"new"),("fact-2",1,"conflict")]),"review-required")
        self.assertEqual(m.cursor,"c1");self.assertEqual(m.facts,{("fact-1",3):"head"})

    def test_same_original_batch_key_two_digests_cannot_be_historical_proof(self):
        p=proof();p["receipts"].append({**p["receipts"][0],"digest":"contradiction"})
        with self.assertRaises(Reject):restore_bridge(p)
    def test_excluded_content_not_even_inspected_by_fixture_projection(self):
        class Poison:
            def __deepcopy__(self,*args):raise AssertionError("excluded field inspected")
            def __repr__(self):raise AssertionError("excluded field disclosed")
        base={"measurements":[{"id":"a","value":"0.00"}]}
        self.assertEqual(ordinary_archive("ordinary-vNext",base),
                         ordinary_archive("ordinary-vNext",{**base,"private_excluded":Poison()}))

if __name__=="__main__":
    unittest.main()

