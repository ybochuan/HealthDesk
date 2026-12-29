"""Synthetic B1 contract tests only; never reads a profile, native ticket or receipt."""
import copy
import hashlib
import json
import unittest
from b1_proof import prove, ProofRejected

def digest(value):
    return hashlib.sha256(json.dumps(value,sort_keys=True,separators=(",",":"),ensure_ascii=True).encode("ascii")).hexdigest()

def fixture():
    # Dummy parser output, not actual FIT parser bytes. Two chunk indexes for HR.
    owner = ["synthetic-account", "synthetic-member"]
    raw = b"synthetic-not-a-FIT-file"
    source = {"kind":"FIT","locator":"session/0","revision":1,"parser":1,
              "owner":owner,"file":hashlib.sha256(raw).hexdigest()}
    source_id = digest(["B1-test-source",source])
    chunks = [{"metric":"HEART_RATE","index":0,"codec":1,"points":[[1000,72],[2000,74]]},
              {"metric":"HEART_RATE","index":1,"codec":1,"points":[[3000,78]]}]
    session = {"kind":"RUN","start_ms":0,"end_ms":5000,"precision":"ms"}
    fact = {"session":session,"chunks":[digest(c) for c in chunks]}
    projection = {"offset":480,"day":"1970-01-01","rule":1}
    ref = {"version":1,"source_id":source_id,"revision":1,"file_hash":source["file"],
           "fact_hash":digest(["B1-test-fact",fact]),
           "projection_digest":digest(["B1-test-projection",source_id,digest(["B1-test-fact",fact]),projection])}
    source["source_id"]=source_id
    index = {"source":source,"fact":fact,"chunks":chunks,"projection":projection,"raw":raw}
    return owner,ref,index

def encode(ref):
    return json.dumps(ref,separators=(",",":"))

class B1(unittest.TestCase):
    def setUp(self):
        self.owner,self.ref,self.index=fixture()
    def check(self, ref=None,index=None,owner=None):
        return prove(encode(self.ref if ref is None else ref),self.index if index is None else index,self.owner if owner is None else owner)
    def reject(self, ref=None,index=None,owner=None):
        with self.assertRaises(ProofRejected): self.check(ref,index,owner)
    def test_valid_proof_is_read_only_and_unknown_persistence(self):
        prior=copy.deepcopy(self.index)
        self.assertEqual(self.check(),"READPROOF_ONLY_PERSISTED_UNKNOWN")
        self.assertEqual(self.index,prior)
    def test_strict_ref_shape_and_types(self):
        for key,value in [("version",True),("version",2),("revision",0),("revision","1"),("revision",2),("file_hash",""),("source_id","f"*64),("fact_hash","a"*64),("projection_digest","b"*64),("extra",1)]:
            with self.subTest(key=key,value=value):
                r=dict(self.ref); r[key]=value; self.reject(r)
        for key in self.ref:
            with self.subTest(missing=key):
                r=dict(self.ref); del r[key]; self.reject(r)
        with self.assertRaises(ProofRejected): prove(encode(self.ref)[:-1]+',"revision":1}',self.index,self.owner)
        with self.assertRaises(ProofRejected): prove("null",self.index,self.owner)
    def test_wrong_owner_source_locator_and_raw_bytes(self):
        self.reject(owner=["synthetic-account","other-member"])
        for key,val in [("locator","session/1"),("kind","TCX"),("parser",2),("owner",["other-account","synthetic-member"]),("revision",2)]:
            with self.subTest(key=key):
                bad=copy.deepcopy(self.index); bad["source"][key]=val; self.reject(index=bad)
        bad=copy.deepcopy(self.index); bad["raw"]+=b"x"; self.reject(index=bad)
    def test_complete_chunk_manifest_not_empty_or_reordered(self):
        for mutate in [lambda c:c.pop(),lambda c:c.reverse(),lambda c:c.append(copy.deepcopy(c[0])),lambda c:c.clear(),lambda c:c[0]["points"].clear(),lambda c:c[0]["points"].__setitem__(0,[1000,71]),lambda c:c[1].__setitem__("codec",2),lambda c:c[1].__setitem__("index",0)]:
            bad=copy.deepcopy(self.index); mutate(bad["chunks"]); self.reject(index=bad)
    def test_invalid_points_even_if_all_model_hashes_recomputed(self):
        # This is semantic consistency, not cryptographic authentication:
        # even internally consistent synthetic digests cannot excuse invalid bounds.
        for point in [[5001,70],[-1,70],[2000,True],[2000,-1]]:
            bad=copy.deepcopy(self.index); bad["chunks"][1]["points"]=[point]
            bad["fact"]["chunks"]=[digest(c) for c in bad["chunks"]]
            r=dict(self.ref); r["fact_hash"]=digest(["B1-test-fact",bad["fact"]])
            r["projection_digest"]=digest(["B1-test-projection",r["source_id"],r["fact_hash"],bad["projection"]])
            self.reject(r,bad)
    def test_projection_not_fact_and_day_must_match(self):
        for offset,day,rule in [(480,"1970-01-02",1),(841,"1970-01-01",1),(480,"1970-01-01",2),(True,"1970-01-01",1)]:
            bad=copy.deepcopy(self.index); bad["projection"]={"offset":offset,"day":day,"rule":rule}
            r=dict(self.ref); r["projection_digest"]=digest(["B1-test-projection",r["source_id"],r["fact_hash"],bad["projection"]])
            self.reject(r,bad)
        bad=copy.deepcopy(self.index); bad["projection"]={"offset":-60,"day":"1969-12-31","rule":1}
        r=dict(self.ref); r["projection_digest"]=digest(["B1-test-projection",r["source_id"],r["fact_hash"],bad["projection"]])
        self.assertEqual(self.check(r,bad),"READPROOF_ONLY_PERSISTED_UNKNOWN")
        self.assertEqual(r["fact_hash"],self.ref["fact_hash"])
        self.assertNotEqual(r["projection_digest"],self.ref["projection_digest"])

if __name__ == "__main__":
    unittest.main(verbosity=2)
