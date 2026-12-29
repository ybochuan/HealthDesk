"""Host-only tests. Every capture and APK-like ZIP here is synthetic, not execution evidence."""
import copy
import hashlib
import json
from pathlib import Path
import os
import tempfile
import unittest
import zipfile

from verify_native_evidence import verify_bundle, verify_transcript

FROZEN_OVERLAY = Path(os.environ["H8_FROZEN_OVERLAY"])
CLASS = "org.healthdesk.preview.H8CurrentEvidenceNativeTest"
TARGET = "org.healthdesk.preview.m5hc"
TEST = TARGET + ".test"
METHODS = (
    "actualCurrentWeightPreservesOriginalIdentityGramAndClock",
    "actualRevisionCursorAndSdkTombstoneRemainAuthoritative",
    "actualSelectedRowNeverEscapesChangedCurrentCursor",
    "admittedNativeOffsetOutsideEvidenceRangeStaysReview",
    "actualCurrentRowNeverEscapesSecondSyntheticGrantCheck",
    "actualCurrentRowNeverEscapesRevokedSyntheticLease",
    "nativeSleepRetainsEndpointEvidenceNotInventedStagesOrZone",
    "actualStepIndexDistinguishesAggregateGapAndNoRecordWithoutCount",
)

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def transcript(methods=METHODS, cls=CLASS):
    """Deliberately constructed raw format, no emulator output."""
    lines = []
    for i, method in enumerate(methods, 1):
        for status in (1, 0):
            lines.extend((
                f"INSTRUMENTATION_STATUS: class={cls}",
                f"INSTRUMENTATION_STATUS: current={i}",
                "INSTRUMENTATION_STATUS: id=AndroidJUnitRunner",
                "INSTRUMENTATION_STATUS: numtests=8",
                "INSTRUMENTATION_STATUS: stream=",
                f"INSTRUMENTATION_STATUS: test={method}",
                f"INSTRUMENTATION_STATUS_CODE: {status}",
            ))
    lines.extend(("INSTRUMENTATION_RESULT: stream=", "", "Time: 1.0", "", "OK (8 tests)", "",
                  "INSTRUMENTATION_CODE: -1", ""))
    return "\n".join(lines)

class TranscriptCases(unittest.TestCase):
    def test_correct_set_and_alternative_order(self):
        self.assertEqual(set(METHODS),set(verify_transcript(transcript(), METHODS)))
        self.assertEqual(set(METHODS),set(verify_transcript(transcript(METHODS[::-1]), METHODS)))

    def test_count_only_not_a_pass(self):
        with self.assertRaises(ValueError):
            verify_transcript("OK (8 tests)\nINSTRUMENTATION_CODE: -1\n", METHODS)

    def test_wrong_class_with_same_count(self):
        with self.assertRaises(ValueError):
            verify_transcript(transcript(cls="org.healthdesk.preview.OtherEightTests"), METHODS)

    def test_duplicate_method_with_same_count(self):
        with self.assertRaises(ValueError):
            verify_transcript(transcript(METHODS[:-1]+METHODS[:1]), METHODS)

    def test_wrong_method_with_same_count(self):
        with self.assertRaises(ValueError):
            verify_transcript(transcript(METHODS[:-1]+("otherMethod",)), METHODS)

    def test_ignored_or_assumption_failed_reject(self):
        for code in (-3,-4):
            with self.subTest(code=code), self.assertRaises(ValueError):
                verify_transcript(transcript().replace("STATUS_CODE: 0",f"STATUS_CODE: {code}",1), METHODS)

    def test_finish_without_start_reject(self):
        with self.assertRaises(ValueError):
            verify_transcript(transcript().replace("STATUS_CODE: 1","STATUS_CODE: 0",1), METHODS)

    def test_wrong_index_and_total(self):
        for original,replacement in (("current=1","current=2"),("numtests=8","numtests=7")):
            with self.subTest(replacement=replacement), self.assertRaises(ValueError):
                verify_transcript(transcript().replace(original,replacement,1), METHODS)

    def test_conflicting_status_field(self):
        with self.assertRaises(ValueError):
            verify_transcript(transcript().replace("current=1","current=1\nINSTRUMENTATION_STATUS: current=2",1),METHODS)

    def test_missing_result_stream_or_summary_outside_final_result(self):
        good=transcript()
        for bad in (good.replace("INSTRUMENTATION_RESULT: stream=\n",""),
                    good.replace("OK (8 tests)\n","")+ "OK (8 tests)\n"):
            with self.subTest(bad=bad[-50:]), self.assertRaises(ValueError):
                verify_transcript(bad,METHODS)

    def test_final_code_and_failure_marker(self):
        for bad in (transcript().replace("CODE: -1","CODE: 0"), transcript()+"Process crashed\n",
                    transcript()+"OK (8 tests)\n"):
            with self.subTest(bad=bad[-30:]), self.assertRaises(ValueError):
                verify_transcript(bad,METHODS)

class BundleCases(unittest.TestCase):
    def setUp(self):
        self.directory=tempfile.TemporaryDirectory(prefix="h8-host-only-")
        self.addCleanup(self.directory.cleanup)
        self.root=Path(self.directory.name)
        self.capture={}
        self.signer="2"*64
        for page,name,model,image,serial,boot in (
            (4096,"HDH8Current4K","sdk_gphone64_x86_64","google_apis","emulator-5588","ecfdbd80-1e8b-4dad-b1a6-0da37e1a88a1"),
            (16384,"HDH8Current16K","sdk_gphone16k_x86_64","google_apis_ps16k","emulator-5590","ecfdbd80-1e8b-4dad-b1a6-0da37e1a88a2"),
        ):
            lane=self.root/str(page)
            lane.mkdir()
            for filename,contents in (("app.apk",b"not actual app"),("test.apk",b"not actual test")):
                with zipfile.ZipFile(lane/filename,"w") as z:
                    z.writestr(zipfile.ZipInfo("AndroidManifest.xml"),b"synthetic manifest")
                    z.writestr(zipfile.ZipInfo("classes.dex"),contents)
            (lane/"instrumentation.log").write_text(transcript(),encoding="utf-8")
            for filename in ("app-apksigner.log","test-apksigner.log"):
                (lane/filename).write_text(
                    "Verifies\nVerified using v2 scheme (APK Signature Scheme v2): true\n"
                    "Number of signers: 1\nSigner #1 certificate SHA-256 digest: "+self.signer+"\n",
                    encoding="utf-8")
            hashes={TARGET:sha(lane/"app.apk"),TEST:sha(lane/"test.apk")}
            identity={"name":name,"guest_name":name,"sdk":"36","hardware":"ranchu",
                      "abi":"x86_64","model":model,"page":str(page),"boot_complete":"1",
                      "airplane":"1","boot_id":boot}
            if page==16384:
                identity.update(linker_compat="false",pm_compat_disabled="true")
            state={"identity":identity,"serial":serial,"installed_apk_sha256":hashes,
                   "health_permissions":{"READ_WEIGHT":"denied","READ_SLEEP":"denied","READ_STEPS":"denied"}}
            self.capture[page]={
                "schema":"h8-native-evidence/v1","source_commit":"cae76e58754a0efd96514ecf2ce5a293b0126c17",
                "source_tree":"dc84803c742e7cc7e3190a4a9eeb5de410a1087a",
                "overlay_sha256":"0509be020656d7edf0c977ae0c2e4b29f166b657936b41152dcb5ae0d5810d29",
                "page_size":page,"image_package":f"system-images;android-36;{image};x86_64","image_revision":7,
                "apk_sha256":hashes,"signer_sha256":{TARGET:self.signer,TEST:self.signer},
                "before":state,"after":copy.deepcopy(state),
                "command":["shell","am","instrument","-w","-r","-e","class",CLASS,TEST+"/androidx.test.runner.AndroidJUnitRunner"],
                "exit_code":0,
                "log_sha256":{f:sha(lane/f) for f in ("instrumentation.log","app-apksigner.log","test-apksigner.log")},
            }
            self.save(page)

    def save(self,page):
        (self.root/str(page)/"capture.json").write_text(json.dumps(self.capture[page]),encoding="utf-8")

    def result(self,overlay=None):
        return verify_bundle(self.root,overlay or FROZEN_OVERLAY)

    def test_matched_synthetic_evidence_never_claims_native_pass(self):
        value=self.result()
        self.assertEqual(value["status"],"EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED")
        self.assertEqual(value["observed_methods"],{"4096":8,"16384":8})
        self.assertIn("actual device execution",value["not_verified"])

    def test_wrong_overlay_digest(self):
        self.capture[4096]["overlay_sha256"]="0"*64
        self.save(4096)
        with self.assertRaises(ValueError):self.result()

    def test_unsafe_wrong_guest_page_compat_or_permission(self):
        old=copy.deepcopy(self.capture[16384])
        for path,value in ((("identity","guest_name"),"HDH8Current4K"),(("identity","page"),"4096"),
                           (("identity","linker_compat"),"true"),(("health_permissions","READ_STEPS"),"granted")):
            with self.subTest(path=path),self.assertRaises(ValueError):
                self.capture[16384]=copy.deepcopy(old)
                for state in ("before","after"):
                    self.capture[16384][state][path[0]][path[1]]=value
                self.save(16384)
                self.result()

    def test_after_boot_or_installed_apk_changed(self):
        original=copy.deepcopy(self.capture[4096])
        for path,value in ((("identity","boot_id"),"f0b11494-af64-4d9f-94ba-0b45a5732e42"),
                           (("installed_apk_sha256",TARGET),"a"*64)):
            with self.subTest(path=path),self.assertRaises(ValueError):
                self.capture[4096]=copy.deepcopy(original)
                self.capture[4096]["after"][path[0]][path[1]]=value
                self.save(4096)
                self.result()

    def test_same_boot_reuse(self):
        boot=self.capture[4096]["before"]["identity"]["boot_id"]
        for state in ("before","after"):
            self.capture[16384][state]["identity"]["boot_id"]=boot
        self.save(16384)
        with self.assertRaises(ValueError):self.result()

    def test_mismatching_actual_log_or_apk_bytes(self):
        lane=self.root/"4096"
        log=lane/"instrumentation.log"
        old=log.read_bytes()
        log.write_bytes(old+b"mutated")
        with self.assertRaises(ValueError):self.result()
        log.write_bytes(old)
        with (lane/"app.apk").open("ab") as out:out.write(b"tamper")
        with self.assertRaises(ValueError):self.result()

    def test_wrong_signer_even_if_rehashed(self):
        lane=self.root/"16384"
        log=lane/"test-apksigner.log"
        log.write_text(log.read_text().replace(self.signer,"3"*64),encoding="utf-8")
        self.capture[16384]["log_sha256"][log.name]=sha(log)
        self.save(16384)
        with self.assertRaises(ValueError):self.result()

    def test_missing_lane_or_invalid_command(self):
        self.capture[4096]["command"][7]="org.healthdesk.preview.OtherTest"
        self.save(4096)
        with self.assertRaises(ValueError):self.result()
        self.capture[4096]["command"][7]=CLASS
        self.save(4096)
        (self.root/"16384"/"capture.json").rename(self.root/"16384"/"capture.omitted")
        with self.assertRaises((ValueError,OSError)):self.result()

    def test_mixed_build_across_pages(self):
        lane=self.root/"16384"
        path=lane/"test.apk"
        with zipfile.ZipFile(path,"a") as z:z.writestr("different",b"different build")
        value=sha(path)
        self.capture[16384]["apk_sha256"][TEST]=value
        for state in ("before","after"):self.capture[16384][state]["installed_apk_sha256"][TEST]=value
        self.save(16384)
        with self.assertRaises(ValueError):self.result()

    def test_symlink_log_refused(self):
        path=self.root/"4096"/"instrumentation.log"
        another=path.with_name("alternate.log")
        path.rename(another); path.symlink_to(another)
        with self.assertRaises(ValueError):self.result()

    def test_duplicate_capture_keys(self):
        path=self.root/"4096"/"capture.json"
        path.write_text(path.read_text().replace('"exit_code": 0','"exit_code": 9, "exit_code": 0'),encoding="utf-8")
        with self.assertRaises(ValueError):self.result()

    def test_tampered_overlay_actual_source_file(self):
        import shutil
        out=self.root/"wrong-overlay"
        shutil.copytree(FROZEN_OVERLAY,out)
        path=next(out.glob("overlay/**/H8CurrentEvidenceNativeTest.kt"))
        path.write_bytes(path.read_bytes()+b"\n")
        with self.assertRaises(ValueError):self.result(out)

if __name__=="__main__":
    unittest.main(verbosity=2)
