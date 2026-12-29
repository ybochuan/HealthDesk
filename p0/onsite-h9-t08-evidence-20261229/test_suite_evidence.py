"""Only synthetic host capture files and deliberately non-real APK-shaped ZIPs."""
import copy
import hashlib
import json
import os
from pathlib import Path
import shutil
import tempfile
import unittest
import zipfile
import suite_evidence as s

CHECKER=Path(os.environ["H8_CHECKER"])
H9=Path(os.environ["H9_TEMPLATE"])
H9_LOCK=Path(os.environ["H9_LOCK"])
T08=Path(os.environ["T08_OVERLAY"])
T08_LOCK=Path(os.environ["T08_LOCK"])

def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def write_json(path,value):path.write_text(json.dumps(value,sort_keys=True),encoding="utf-8")

def transcript(spec, methods=None,cls=None):
    methods=spec["methods"] if methods is None else methods
    cls=spec["test_class"] if cls is None else cls
    total=len(spec["methods"]);lines=[]
    for i,method in enumerate(methods,1):
        for code in (1,0):
            lines.extend((f"INSTRUMENTATION_STATUS: class={cls}",f"INSTRUMENTATION_STATUS: current={i}",
                          f"INSTRUMENTATION_STATUS: numtests={total}",f"INSTRUMENTATION_STATUS: test={method}",
                          f"INSTRUMENTATION_STATUS_CODE: {code}"))
    return "\n".join(lines+["INSTRUMENTATION_RESULT: stream=","",f"OK ({total} tests)","INSTRUMENTATION_CODE: -1",""])

class EvidenceTests(unittest.TestCase):
    def setUp(self):
        self.c=s.load_checker(CHECKER)
        self.plan=s.sources(self.c,H9,H9_LOCK,T08,T08_LOCK)
        self.tmp=tempfile.TemporaryDirectory(prefix="h9-t08-offline-")
        self.addCleanup(self.tmp.cleanup)
        self.root=Path(self.tmp.name)
        self.captures={}
        signer="1"*64
        for no,(suite,spec) in enumerate(self.plan.items()):
            for page in (4096,16384):
                lane=self.root/suite/str(page);lane.mkdir(parents=True)
                for pkg,name in s.APK.items():
                    with zipfile.ZipFile(lane/name,"w") as z:
                        z.writestr(zipfile.ZipInfo("AndroidManifest.xml"),b"synthetic")
                        payload=(b"same synthetic app" if pkg==s.APP else suite.encode()+b" synthetic test")
                        z.writestr(zipfile.ZipInfo("classes.dex"),payload)
                    (lane/s.SIGN[pkg]).write_text(
                        "Verifies\nVerified using v2 scheme (APK Signature Scheme v2): true\n"
                        "Number of signers: 1\nSigner #1 certificate SHA-256 digest: "+signer+"\n",encoding="utf-8")
                (lane/"instrumentation.log").write_text(transcript(spec),encoding="utf-8")
                apk={pkg:sha(lane/name) for pkg,name in s.APK.items()}
                name,model,image=spec["lanes"][str(page)]
                guest={"name":name,"guest_name":name,"sdk":"36","hardware":"ranchu","abi":"x86_64",
                       "model":model,"page":str(page),"boot_complete":"1","airplane":"1",
                       "boot_id":f"aaaaaaaa-aaaa-4aaa-aaaa-{no*2+(page==16384)+1:012d}"}
                if page==16384:guest.update(linker_compat="false",pm_compat_disabled="true")
                profile={"system_user":True,"managed_profile":False,"target_package":s.APP,"test_package":s.TEST}
                if suite=="t08":profile.update(synthetic_guest_secure=True,device_locked=False)
                state={"identity":guest,"serial":"emulator-5588" if page==4096 else "emulator-5590",
                       "installed_apk_sha256":apk,"health_permissions":{"READ_WEIGHT":"denied","READ_SLEEP":"denied","READ_STEPS":"denied"},
                       "profile":profile}
                self.captures[suite,page]={"schema":"healthdesk-onsite-suite-evidence/v1","suite":suite,
                    **{k:spec[k] for k in ("candidate_commit","source_commit","source_tree","source_lock_sha256",
                                           "stage_sha256","test_source_sha256","test_class")},
                    "page_size":page,"image_package":f"system-images;android-36;{image};x86_64","image_revision":7,
                    "apk_sha256":apk,"signer_sha256":{pkg:signer for pkg in s.APK},"before":state,"after":copy.deepcopy(state),
                    "command":s.expected_command(spec),"exit_code":0,
                    "log_sha256":{n:sha(lane/n) for n in s.LOGS}}
                self.save(suite,page)

    def lane(self,suite="h9",page=4096):return self.root/suite/str(page)
    def save(self,suite="h9",page=4096):
        write_json(self.lane(suite,page)/"capture.json",self.captures[suite,page])
    def verify(self,selected="both"):
        return s.verify_bundle(self.c,self.root,self.plan,selected)

    def test_plan_exact_method_inventory_and_distinct_stages(self):
        self.assertEqual({k:len(v["methods"]) for k,v in self.plan.items()},{"h9":9,"t08":3})
        self.assertNotEqual(self.plan["h9"]["stage_sha256"],self.plan["t08"]["stage_sha256"])
    def test_cli_plan_and_verify_no_commands_executed(self):
        import subprocess,sys
        args=[sys.executable,"-B",str(Path(__file__).with_name("suite_evidence.py")),
              "--checker",str(CHECKER),"--h9-template",str(H9),"--h9-lock",str(H9_LOCK),
              "--t08-overlay",str(T08),"--t08-lock",str(T08_LOCK)]
        planned=subprocess.run(args+["plan"],capture_output=True,text=True,check=True)
        value=json.loads(planned.stdout)
        self.assertEqual(value["status"],"FROZEN_SUITE_PLAN_NOT_EXECUTED")
        self.assertEqual(len(value["suites"]["h9"]["methods"]),9)
        result=subprocess.run(args+["verify","--evidence-root",str(self.root)],capture_output=True,text=True,check=True)
        self.assertEqual(json.loads(result.stdout)["status"],"EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED")
    def test_correct_synthetic_bundle_is_not_native_attestation(self):
        result=self.verify()
        self.assertEqual(result["status"],"EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED")
        self.assertEqual(result["observed_methods"],{"h9":{"4096":9,"16384":9},"t08":{"4096":3,"16384":3}})
        self.assertIn("actual device execution",result["not_verified"])
    def test_single_suite_explicit_scope(self):
        result=self.verify("h9")
        self.assertEqual(result["observed_methods"],{"h9":{"4096":9,"16384":9}})
        self.assertFalse(result["cross_suite_checked"])
    def test_bad_h9_source_or_lock_rejected(self):
        for source,lock in ((True,False),(False,True)):
            with self.subTest(source=source), tempfile.TemporaryDirectory() as tmp, self.assertRaises(ValueError):
                p=Path(tmp)/"bad.kt" if source else Path(tmp)/"bad.tsv"
                p.write_bytes((H9 if source else H9_LOCK).read_bytes()+b"\n")
                s.sources(self.c,p if source else H9,p if lock else H9_LOCK,T08,T08_LOCK)
    def test_t08_staged_asset_hash_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=Path(tmp)/"changed";shutil.copytree(T08,path)
            asset=next(path.glob("overlay/**/nonempty-consistent-manifest.b64"))
            asset.write_bytes(asset.read_bytes()+b"\n")
            with self.assertRaises(ValueError):s.sources(self.c,H9,H9_LOCK,path,T08_LOCK)
    def test_count_only_and_wrong_class_rejected(self):
        spec=self.plan["h9"]
        for x in ("OK (9 tests)\nINSTRUMENTATION_CODE: -1\n",transcript(spec,cls="org.healthdesk.preview.H8CurrentEvidenceNativeTest"),
                  transcript(spec,cls=self.plan["t08"]["test_class"])):
            with self.subTest(x=x[:60]),self.assertRaises(ValueError):s.verify_transcript(self.c,x,spec)
    def test_duplicate_and_unknown_method_rejected(self):
        spec=self.plan["t08"];m=spec["methods"]
        for names in (m[:-1]+m[:1],m[:-1]+["otherMethod"]):
            with self.subTest(names=names),self.assertRaises(ValueError):s.verify_transcript(self.c,transcript(spec,names),spec)
    def test_ordered_start_end_and_no_ignored(self):
        spec=self.plan["h9"];good=transcript(spec)
        for x in (good.replace("CODE: 1","CODE: 0",1),good.replace("CODE: 0","CODE: -3",1),
                  good.replace("current=1","current=2",1),good.replace("numtests=9","numtests=8",1),
                  good.replace("INSTRUMENTATION_RESULT: stream=\n",""),
                  good.replace("INSTRUMENTATION_CODE: -1","INSTRUMENTATION_CODE: 0")):
            with self.subTest(x=x[-55:]),self.assertRaises(ValueError):s.verify_transcript(self.c,x,spec)
    def test_wrong_source_stage_and_package_rejected(self):
        original=copy.deepcopy(self.captures["h9",4096])
        for key,value in (("source_commit","0"*40),("candidate_commit",self.plan["t08"]["candidate_commit"]),
                          ("stage_sha256",self.plan["t08"]["stage_sha256"]),("test_class",self.plan["t08"]["test_class"])):
            with self.subTest(key=key),self.assertRaises(ValueError):
                self.captures["h9",4096]=copy.deepcopy(original);self.captures["h9",4096][key]=value;self.save();self.verify()
        self.captures["h9",4096]=copy.deepcopy(original)
        for phase in ("before","after"):
            self.captures["h9",4096][phase]["profile"]["test_package"]="org.healthdesk.preview.m5hc.test"
        self.save()
        with self.assertRaises(ValueError):self.verify()
    def test_wrong_guest_profile_permission_compat_rejected(self):
        original=copy.deepcopy(self.captures["t08",16384])
        for path,value in ((("identity","name"),"HDH8Current16K"),(("identity","guest_name"),"HDH8Current16K"),
                           (("profile","managed_profile"),True),(("profile","system_user"),False),
                           (("profile","device_locked"),True),(("profile","synthetic_guest_secure"),False),
                           (("health_permissions","READ_WEIGHT"),"granted"),(("identity","linker_compat"),"true")):
            with self.subTest(path=path),self.assertRaises(ValueError):
                self.captures["t08",16384]=copy.deepcopy(original)
                for phase in ("before","after"):self.captures["t08",16384][phase][path[0]][path[1]]=value
                self.save("t08",16384);self.verify()
    def test_changed_boot_or_installed_digest_rejected(self):
        original=copy.deepcopy(self.captures["h9",4096])
        for path,value in ((("identity","boot_id"),"aaaaaaaa-aaaa-4aaa-aaaa-000000000099"),
                           (("installed_apk_sha256",s.APP),"f"*64)):
            with self.subTest(path=path),self.assertRaises(ValueError):
                self.captures["h9",4096]=copy.deepcopy(original)
                self.captures["h9",4096]["after"][path[0]][path[1]]=value;self.save();self.verify()
    def test_cross_suite_boot_reuse_rejected(self):
        boot=self.captures["h9",4096]["before"]["identity"]["boot_id"]
        for phase in ("before","after"):self.captures["t08",4096][phase]["identity"]["boot_id"]=boot
        self.save("t08",4096)
        with self.assertRaises(ValueError):self.verify()
    def test_cross_suite_test_apk_reuse_rejected_even_if_rehashed(self):
        data=(self.lane()/"test.apk").read_bytes()
        for page in (4096,16384):
            lane=self.lane("t08",page);path=lane/"test.apk";path.write_bytes(data);value=sha(path)
            capture=self.captures["t08",page];capture["apk_sha256"][s.TEST]=value
            for phase in ("before","after"):capture[phase]["installed_apk_sha256"][s.TEST]=value
            self.save("t08",page)
        with self.assertRaises(ValueError):self.verify()
    def test_within_suite_mixed_build_rejected(self):
        lane=self.lane("h9",16384);path=lane/"test.apk"
        with zipfile.ZipFile(path,"a") as z:z.writestr("different",b"another build")
        value=sha(path);cap=self.captures["h9",16384];cap["apk_sha256"][s.TEST]=value
        for phase in ("before","after"):cap[phase]["installed_apk_sha256"][s.TEST]=value
        self.save("h9",16384)
        with self.assertRaises(ValueError):self.verify()
    def test_mixed_wrong_transcript_even_if_rehashed(self):
        lane=self.lane("t08",4096);p=lane/"instrumentation.log"
        p.write_text(transcript(self.plan["h9"]),encoding="utf-8")
        self.captures["t08",4096]["log_sha256"][p.name]=sha(p);self.save("t08",4096)
        with self.assertRaises(ValueError):self.verify()
    def test_actual_file_mutation_nonzero_or_unknown_command(self):
        path=self.lane()/"app.apk";old=path.read_bytes();path.write_bytes(old+b"changed")
        with self.assertRaises(ValueError):self.verify()
        path.write_bytes(old)
        cap=self.captures["h9",4096];cap["exit_code"]=1;self.save()
        with self.assertRaises(ValueError):self.verify()
        cap["exit_code"]=0;cap["command"][7]="other.class";self.save()
        with self.assertRaises(ValueError):self.verify()

if __name__=="__main__":unittest.main(verbosity=2)
