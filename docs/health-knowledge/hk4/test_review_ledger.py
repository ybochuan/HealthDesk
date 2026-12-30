import copy
import json
import re
import tempfile
from pathlib import Path
import unittest
import audit
import review_ledger

class ReviewLedgerTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.batches = [audit.load(n) for n in sorted(audit.SNAPSHOTS)]
        cls.ledger = review_ledger.build_ledger(cls.batches)
    def test_exact_active_draft_counts_and_review_gate(self):
        d=self.ledger
        self.assertEqual(len(d.get("articles", [])),237)
        self.assertEqual(len(d["sections"]),474)
        self.assertEqual(len(d["sources"]),161)
        self.assertEqual(len({s["url"] for s in d["sources"]}),160)
        self.assertEqual(d["summary"]["approved"],0)
        self.assertEqual(d["distribution"],"blocked")
        self.assertTrue(all(x["reviews"]==dict.fromkeys(("editorial","medical","bilingual","rights")) for x in d["articles"]))
    def test_latest_revisions_only_and_exact_existing_paragraph_digests(self):
        active={}
        expected={}
        for n,b in enumerate(self.batches,1):
            sheet = audit.sheet(b,n)
            digests = {(i,int(p)):h for i,p,h in re.findall(r"^段落 (.+)#(\d+) · SHA-256 `([a-f0-9]{64})`$",sheet,re.M)}
            for a in b["articles"]+b.get("revisions",[]):
                i=a["id"]
                first=active.get(i,(n,n))[0]
                active[i]=(first,n)
                for p,s in enumerate(a["sections"],1):
                    expected[(i,p)]=(digests[(i,p)],s["source"],s["locator"],n)
        rows={(s["articleId"],s["position"]):(s["sectionDigest"],s["sourceId"],s["locator"],s["activeBatch"]) for s in self.ledger.get("sections",[])}
        self.assertEqual(len(rows),474)
        self.assertEqual(rows,expected)
        self.assertEqual({a["articleId"]:(a["firstBatch"],a["activeBatch"]) for a in self.ledger["articles"]},active)
        self.assertEqual(sum(a["firstBatch"]!=a["activeBatch"] for a in self.ledger["articles"]),7)
    def test_sources_and_missing_evidence_stay_explicit(self):
        rows=self.ledger.get("sources",[])
        self.assertEqual(len(rows),161)
        used={s["sourceId"] for s in self.ledger["sections"]}
        self.assertEqual(used,{s["sourceId"] for s in rows})
        self.assertEqual(sum(s["originalPageDate"] is None for s in rows),2)
        self.assertEqual({s["sourceId"] for s in rows if s.get("dateNote")=="原网页未标注日期"},{"definition","food"})
        self.assertTrue(all(s.get("dateNote") is None for s in rows if s["originalPageDate"] is not None))
        self.assertEqual(sum(s["originalPageDate"] is not None and s["dateKind"] is None for s in rows),103)
        self.assertEqual(sum(s["rightsLocator"] is None for s in rows),39)
        self.assertEqual(sum(s["verificationAsRecorded"] is None for s in rows),105)
        self.assertTrue(all(s["rightsStatus"]=="pending" for s in rows))
        self.assertEqual(sum(a["reviewQuestion"] is None for a in self.ledger["articles"]),56)
        actual={k:v for b in self.batches for k,v in b["sources"].items()}
        for s in rows:
            source=actual[s["sourceId"]]
            self.assertEqual((s["url"],s["originalPageDate"],s["dateKind"]),(source["url"],source["pageDate"],source.get("dateKind")))
    def test_deterministic_no_body_copies_and_modified_inputs_reject(self):
        clone=review_ledger.build_ledger(self.batches)
        self.assertEqual(clone,self.ledger)
        self.assertEqual(len(clone.get("sections",[])),474)
        self.assertTrue(all(set(s)=={"articleId","position","sectionDigest","sourceId","locator","activeBatch"} for s in clone["sections"]))
        mutated=copy.deepcopy(self.batches)
        mutated[-1]["articles"][0]["sections"][0]["text"][0]+="，修改。"
        with self.assertRaises(ValueError):
            review_ledger.build_ledger(mutated)

    def test_writer_requires_new_directory_and_never_overwrites_review_files(self):
        with tempfile.TemporaryDirectory() as base:
            output=Path(base)/"new-review"
            review_ledger.write_ledger(self.ledger, output)
            self.assertEqual(set(p.name for p in output.iterdir()),{"summary.json","articles.json","sections.json","sources.json"})
            sentinel=output/"summary.json"
            before=sentinel.read_bytes()
            with self.assertRaises(FileExistsError):
                review_ledger.write_ledger(self.ledger,output)
            self.assertEqual(sentinel.read_bytes(),before)

if __name__=="__main__":
    unittest.main()
