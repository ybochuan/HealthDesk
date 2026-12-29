"""No ADB calls. All device captures and APK-shaped ZIPs are fabricated host fixtures."""
import copy
import hashlib
import json
import os
from pathlib import Path
import tempfile
import unittest
import zipfile

import capture_plan as p

CHECKER=Path(os.environ["H8_CHECKER"])
OVERLAY=Path(os.environ["H8_FROZEN_OVERLAY"])

def write_json(path,value):
    path.write_text(json.dumps(value,sort_keys=True),encoding="utf-8")

def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()

class PlanTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(prefix="h8-offline-host-fixture-")
        self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)
        self.c=p.load_checker(CHECKER)
        self.serial={4096:"emulator-5588",16384:"emulator-5590"}
        self.signer="1"*64
        self.methods=(
            "actualCurrentWeightPreservesOriginalIdentityGramAndClock",
            "actualRevisionCursorAndSdkTombstoneRemainAuthoritative",
            "actualSelectedRowNeverEscapesChangedCurrentCursor",
            "admittedNativeOffsetOutsideEvidenceRangeStaysReview",
            "actualCurrentRowNeverEscapesSecondSyntheticGrantCheck",
            "actualCurrentRowNeverEscapesRevokedSyntheticLease",
            "nativeSleepRetainsEndpointEvidenceNotInventedStagesOrZone",
            "actualStepIndexDistinguishesAggregateGapAndNoRecordWithoutCount",
        )
        for page in self.serial:
            lane=self.root/str(page);lane.mkdir()
            for package,name in self.c.APK.items():
                with zipfile.ZipFile(lane/name,"w") as z:
                    z.writestr(zipfile.ZipInfo("AndroidManifest.xml"),b"not real manifest")
                    z.writestr(zipfile.ZipInfo("classes.dex"),package.encode())
                (lane/self.c.SIGN[package]).write_text(
                    "Verifies\nVerified using v2 scheme (APK Signature Scheme v2): true\n"
                    "Number of signers: 1\nSigner #1 certificate SHA-256 digest: "+self.signer+"\n",encoding="utf-8")
            write_json(lane/"build.json",{"schema":"h8-host-prep-build/v1","source_commit":self.c.BASE,
                       "source_tree":self.c.TREE,"overlay_sha256":self.c.OVERLAY_SHA,
                       "page_size":page,"image_package":f"system-images;android-36;{self.c.PAGES[page][2]};x86_64",
                       "image_revision":7,"apk_sha256":{k:sha(lane/v) for k,v in self.c.APK.items()},
                       "signer_sha256":{k:self.signer for k in self.c.APK}})
    def lane(self,page=4096):return self.root/str(page)
    def prepare(self,page=4096):
        return p.prepare(self.c,OVERLAY,self.lane(page),page,self.serial[page])
    def raw(self,page=4096,phase="before",*,boot=None):
        lane=self.lane(page)
        name,model,_=self.c.PAGES[page]
        props={"name":name+"\nOK","guest_name":name,"sdk":"36","hardware":"ranchu","abi":"x86_64",
               "model":model,"page":str(page),"boot_complete":"1","airplane":"1",
               "boot_id":boot or ("ecfdbd80-1e8b-4dad-b1a6-0da37e1a88a1" if page==4096 else "ecfdbd80-1e8b-4dad-b1a6-0da37e1a88a2")}
        if page==16384:props.update(linker_compat="false",pm_compat_disabled="true")
        for key,value in props.items():(lane/f"{phase}-{key}.log").write_text(value+"\n",encoding="utf-8")
        write_json(lane/f"{phase}-name-exit.json",{f"{phase}-name.log":0})
        perm="Packages:\n  Package ["+self.c.APP+"] (dummy):\n    User 0: installed=true\n      runtime permissions:\n"
        perm+="".join("        android.permission.health."+x+": granted=false, flags=[]\n" for x in self.c.PERMISSIONS)
        (lane/f"{phase}-permissions.log").write_text(perm,encoding="utf-8")
        names=[f"{phase}-{k}.log" for k in props if k!="name"]+[f"{phase}-permissions.log"]
        for alias,pkg in (("app",self.c.APP),("test",self.c.TEST)):
            path=f"package:/data/app/~~Ab_C-1/{pkg}-Qf_A2/base.apk\n"
            (lane/f"{phase}-{alias}-path.log").write_text(path,encoding="utf-8")
            names.append(f"{phase}-{alias}-path.log")
            (lane/f"{phase}-{alias}-installed.apk").write_bytes((lane/self.c.APK[pkg]).read_bytes())
        write_json(lane/f"{phase}-observations-exit.json",{name:0 for name in names})
        write_json(lane/f"{phase}-pull-exit.json",{f"{phase}-{x}-pull.log":0 for x in ("app","test")})
        for x in ("app","test"):(lane/f"{phase}-{x}-pull.log").write_text("Synthetic transfer succeeded\n",encoding="utf-8")
    def valid_before(self,page=4096):
        self.prepare(page);self.raw(page)
    def authorize(self,page=4096):
        return p.test_plan(self.c,OVERLAY,self.lane(page),True)
    def record_native_fixture(self,page=4096):
        lane=self.lane(page)
        lines=[]
        for i,method in enumerate(self.methods,1):
            for status in (1,0):
                lines.extend((f"INSTRUMENTATION_STATUS: class={self.c.CLASS}",f"INSTRUMENTATION_STATUS: current={i}",
                             "INSTRUMENTATION_STATUS: numtests=8",f"INSTRUMENTATION_STATUS: test={method}",
                             f"INSTRUMENTATION_STATUS_CODE: {status}"))
        lines.extend(("INSTRUMENTATION_RESULT: stream=","","OK (8 tests)","INSTRUMENTATION_CODE: -1",""))
        (lane/"instrumentation.log").write_text("\n".join(lines),encoding="utf-8")
        write_json(lane/"instrumentation-exit.json",{"instrumentation.log":0})
        self.raw(page,"after")

    def test_prepare_only_name_probe_no_test_command(self):
        result=self.prepare()
        self.assertEqual(result["status"],"NAME_PROBE_ONLY_NOT_EXECUTED")
        self.assertEqual(result["commands"][0]["args"],["adb","-s",self.serial[4096],"emu","avd","name"])
        self.assertEqual(len(result["commands"]),1)
        self.assertFalse((self.lane()/"test-plan.json").exists())
    def test_cli_prepare_and_block_repeated_plan(self):
        # Runs only this Python planner; no command from output is ever invoked.
        import subprocess,sys
        args=[sys.executable,"-B",str(Path(__file__).with_name("capture_plan.py")),"--checker",str(CHECKER),
              "--overlay-root",str(OVERLAY),"--lane",str(self.lane()),"prepare","--page","4096","--serial",self.serial[4096]]
        first=subprocess.run(args,capture_output=True,text=True,check=True)
        self.assertEqual(json.loads(first.stdout)["status"],"NAME_PROBE_ONLY_NOT_EXECUTED")
        retry=subprocess.run(args,capture_output=True,text=True)
        self.assertEqual(retry.returncode,1);self.assertEqual(json.loads(retry.stdout)["status"],"BLOCKED")

    def test_real_or_unknown_serial_or_page_refused(self):
        for page,serial in ((4096,"R8ABC123"),(4096,"emulator-5555"),(4096,"emulator-5600"),(8192,"emulator-5588")):
            with self.subTest(page=page,serial=serial),self.assertRaises(ValueError):
                p.prepare(self.c,OVERLAY,self.lane(),page,serial)
    def test_no_name_evidence_no_observations(self):
        self.prepare()
        with self.assertRaises((ValueError,OSError)):
            p.observation_plan(self.c,OVERLAY,self.lane(),"before")
    def test_wrong_guest_no_observations(self):
        self.valid_before()
        (self.lane()/"before-name.log").write_text("HD05eFinal4K\nOK\n")
        with self.assertRaises(ValueError):p.observation_plan(self.c,OVERLAY,self.lane(),"before")
    def test_observations_are_read_only_and_exact_serial(self):
        self.valid_before()
        result=p.observation_plan(self.c,OVERLAY,self.lane(),"before")
        self.assertEqual(result["status"],"READ_ONLY_OBSERVATIONS_NOT_EXECUTED")
        for item in result["commands"]:
            self.assertEqual(item["args"][:3],["adb","-s",self.serial[4096]])
            self.assertNotIn("instrument",item["args"])
            self.assertNotIn("pull",item["args"])
            self.assertNotIn("install",item["args"])
        self.assertIn(["adb","-s",self.serial[4096],"shell","getconf","PAGE_SIZE"],[x["args"] for x in result["commands"]])
    def test_path_traversal_and_wrong_package_rejected_before_pull(self):
        self.valid_before()
        out=self.lane()/"before-app-path.log"
        for payload in ("package:/data/user/0/private.db\n","package:/data/app/other-x/base.apk\n",
                        "package:/data/app/../org.healthdesk.preview.m5hc-p/base.apk\n"):
            with self.subTest(payload=payload),self.assertRaises(ValueError):
                out.write_text(payload)
                p.pull_plan(self.c,OVERLAY,self.lane(),"before")
    def test_pull_specific_base_apks_only(self):
        self.valid_before()
        result=p.pull_plan(self.c,OVERLAY,self.lane(),"before")
        self.assertEqual(len(result["commands"]),2)
        self.assertTrue(all(x["args"][3]=="pull" and x["args"][4].endswith("/base.apk") for x in result["commands"]))
    def test_no_manual_approval_no_test_plan(self):
        self.valid_before()
        with self.assertRaises(ValueError):p.test_plan(self.c,OVERLAY,self.lane(),False)
    def test_wrong_16k_compat_or_permission_no_test(self):
        self.valid_before(16384)
        lane=self.lane(16384)
        compat=lane/"before-linker_compat.log"
        old=compat.read_text();compat.write_text("true\n")
        with self.assertRaises(ValueError):self.authorize(16384)
        compat.write_text(old)
        perms=lane/"before-permissions.log"
        perms.write_text(perms.read_text().replace("READ_STEPS: granted=false","READ_STEPS: granted=true"))
        with self.assertRaises(ValueError):self.authorize(16384)
    def test_nonzero_exit_or_installed_mismatch_no_test(self):
        self.valid_before()
        lane=self.lane()
        path=lane/"before-observations-exit.json"
        value=json.loads(path.read_text());value["before-page.log"]=9;write_json(path,value)
        with self.assertRaises(ValueError):self.authorize()
        value["before-page.log"]=0;write_json(path,value)
        (lane/"before-app-installed.apk").write_bytes(b"wrong apk")
        with self.assertRaises(ValueError):self.authorize()
    def test_test_plan_is_one_exact_command_and_consumes_plan(self):
        self.valid_before();result=self.authorize()
        self.assertEqual(result["status"],"TEST_COMMAND_PREPARED_NOT_EXECUTED")
        self.assertEqual(result["commands"],[{"args":["adb","-s",self.serial[4096],*self.c.COMMAND],"output":"instrumentation.log"}])
        with self.assertRaises((ValueError,OSError)):self.authorize()
    def test_after_is_gated_by_test_plan(self):
        self.valid_before()
        with self.assertRaises((ValueError,OSError)):p.name_plan(self.c,OVERLAY,self.lane(),"after")
    def test_wrong_log_or_boot_cannot_finalize(self):
        self.valid_before();self.authorize();self.record_native_fixture()
        lane=self.lane()
        log=lane/"instrumentation.log";original=log.read_text()
        log.write_text(original.replace(self.c.CLASS,"other.class"))
        with self.assertRaises(ValueError):p.finalize(self.c,OVERLAY,lane)
        log.write_text(original)
        self.raw(phase="after",boot="ecfdbd80-1e8b-4dad-b1a6-0da37e1a88a9")
        with self.assertRaises(ValueError):p.finalize(self.c,OVERLAY,lane)
        self.assertFalse((lane/"capture.json").exists())
    def test_before_witness_changed_after_plan_cannot_finalize(self):
        self.valid_before();self.authorize();self.record_native_fixture()
        path=self.lane()/"before-page.log";path.write_text(path.read_text()+"\n")
        with self.assertRaises(ValueError):p.finalize(self.c,OVERLAY,self.lane())
    def test_build_manifest_wrong_source_refused(self):
        lane=self.lane();path=lane/"build.json";v=json.loads(path.read_text());v["source_commit"]="0"*40;write_json(path,v)
        with self.assertRaises(ValueError):self.prepare()
    def test_full_two_lane_assembly_reuses_existing_verifier(self):
        for page in self.serial:
            self.valid_before(page);self.authorize(page);self.record_native_fixture(page)
            value=p.finalize(self.c,OVERLAY,self.lane(page))
            self.assertEqual(value["status"],"CAPTURE_ASSEMBLED_NOT_ATTESTED")
            self.assertTrue((self.lane(page)/"capture.json").is_file())
        result=self.c.verify_bundle(self.root,OVERLAY)
        self.assertEqual(result["status"],"EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED")
        self.assertEqual(result["observed_methods"],{"4096":8,"16384":8})

if __name__=="__main__":unittest.main(verbosity=2)
