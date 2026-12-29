"""B2 model-only boundary tests: no real authority, archive, receipt or transport."""
import copy
import hashlib
import json
import unittest
from b2_review import review

def digest(obj):
    return hashlib.sha256(json.dumps(obj,sort_keys=True,separators=(",",":")).encode("ascii")).hexdigest()

def fixture():
    origin=["synthetic-a","synthetic-m","synthetic-instance-a"]
    target=["synthetic-b","synthetic-n","synthetic-instance-b"]
    source={"owner":origin,"kind":"FIT","locator":"session/0","revision":1,
            "file":digest("dummy-file"),"fact":digest("dummy-fact"),"projection":digest("dummy-projection")}
    identity=digest(["B2-test-source",source])
    intent={"owner":origin,"source_id":identity,"operation":"synthetic-op-1","action":"sportImport","expected_revision":0}
    history={"source":source,"source_id":identity,"intent":intent,"intent_digest":digest(["B2-test-intent",intent]),"state":"COMMITTED"}
    anchor=digest(["B2-test-historical-evidence",history])
    mapping={"origin":origin,"target":target,"source_id":identity,"history_digest":anchor,
             "scope":"HealthOnly","archive":digest("dummy-archive"),"mapping_id":"synthetic-mapping-1"}
    position={"owner":origin,"source_id":identity,"operation":intent["operation"],"intent_digest":history["intent_digest"]}
    trusted={"history_digest":anchor,"archive":mapping["archive"],"mapping_digest":digest(["B2-test-mapping",mapping]),"selected_target":target,"scope":"HealthOnly"}
    return history,position,mapping,trusted
class B2(unittest.TestCase):
    def setUp(self):
        self.h,self.q,self.m,self.e=fixture()
    def result(self, h=None,q=None,m=None,e=None):
        return review(self.h if h is None else h,self.q if q is None else q,m,self.e if e is None else e)
    def test_exact_same_owner_review_without_mutation(self):
        before=copy.deepcopy((self.h,self.q,self.e))
        self.assertEqual(self.result(),"REVIEW_SAME_ORIGIN_ONLY")
        self.assertEqual((self.h,self.q,self.e),before)
    def test_cross_account_member_instance_cannot_inherit(self):
        for i in range(3):
            with self.subTest(i=i):
                q=copy.deepcopy(self.q); q["owner"][i]="synthetic-other"
                self.assertEqual(self.result(q=q),"UNKNOWN")
    def test_exact_operation_and_intent_digest_required(self):
        for key,val in [("operation","synthetic-other"),("intent_digest",digest("changed")),("source_id",digest("forged"))]:
            q=copy.deepcopy(self.q); q[key]=val
            self.assertEqual(self.result(q=q),"UNKNOWN")
    def test_cancelled_and_unknown_never_return_review_even_if_reanchored(self):
        for state in ["CANCELLED","UNKNOWN","PENDING","REJECTED"]:
            h=copy.deepcopy(self.h); h["state"]=state
            e=copy.deepcopy(self.e); e["history_digest"]=digest(["B2-test-historical-evidence",h])
            self.assertEqual(self.result(h=h,e=e),"UNKNOWN")
    def test_candidate_mapping_needs_independent_matching_evidence(self):
        q=copy.deepcopy(self.q); q["owner"]=self.m["target"]
        before=copy.deepcopy((self.h,q,self.m,self.e))
        self.assertEqual(self.result(q=q,m=self.m),"REVIEW_RESTORE_MAPPING_ONLY")
        self.assertEqual((self.h,q,self.m,self.e),before)
        self.assertEqual(self.result(q=q),"UNKNOWN")
        for key,value in [("archive",digest("other")),("source_id",digest("other")),("history_digest",digest("other")),
                          ("origin",["synthetic-other","synthetic-m","synthetic-instance-a"]),
                          ("target",["synthetic-b","synthetic-n","synthetic-other"]),("scope","Full")]:
            m=copy.deepcopy(self.m); m[key]=value
            self.assertEqual(self.result(q=q,m=m),"UNKNOWN")
        for key,value in [("archive",digest("other")),("mapping_digest",digest("other")),("scope","Full"),("selected_target",self.q["owner"])]:
            e=copy.deepcopy(self.e); e[key]=value
            self.assertEqual(self.result(q=q,m=self.m,e=e),"UNKNOWN")
    def test_no_rebind_by_rehashing_historical_origin(self):
        h=copy.deepcopy(self.h); h["source"]["owner"]=self.m["target"]
        h["source_id"]=digest(["B2-test-source",h["source"]])
        h["intent"]["owner"]=self.m["target"]; h["intent"]["source_id"]=h["source_id"]
        h["intent_digest"]=digest(["B2-test-intent",h["intent"]])
        q=dict(self.q,owner=self.m["target"],source_id=h["source_id"],intent_digest=h["intent_digest"])
        # Existing history anchor remains independently expected and cannot be replaced.
        self.assertEqual(self.result(h=h,q=q,m=self.m),"UNKNOWN")
    def test_exact_review_never_creates_action_authority(self):
        q=copy.deepcopy(self.q); q["owner"]=self.m["target"]
        for value in [self.result(),self.result(q=q,m=self.m),self.result(q=q)]:
            self.assertIn(value,{"REVIEW_SAME_ORIGIN_ONLY","REVIEW_RESTORE_MAPPING_ONLY","UNKNOWN"})
            self.assertNotIn(value,{"ADOPT","SEND","COMMIT","RECEIPT","MERGE","WRITE"})
        for rogue in ["grant","authorization","receipt","commit","send"]:
            q=copy.deepcopy(self.q); q[rogue]=True
            self.assertEqual(self.result(q=q),"UNKNOWN")
if __name__=="__main__":
    unittest.main(verbosity=2)
