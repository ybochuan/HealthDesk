import copy
import json
import pathlib
import tempfile
import unittest
from hc_final_ui_grant_probe import (APP, TEST, WRITER, LANES, FROZEN_WRITER,
    FROZEN_WRITER_SIGNER, FROZEN_WRITER_SOURCE, manifest_validate, guard_device,
    expected_props, verify_same_boot, strict_result, strict_writer_guard_result, Fixture, sha)

def manifest(page):
    result={"schema":"m5hc-final-ui-cold/v1","source_commit":"1"*40,"source_tree":"2"*40,
            "page_size":page,"image_package":LANES[page]["image"],"image_revision":7,
            "writer_source_commit":"1"*40,"apk_sha256":{APP:"a"*64,TEST:"b"*64,WRITER:"c"*64},
            "signer_sha256":{APP:"d"*64,TEST:"d"*64,WRITER:"e"*64}}
    if page==4096:
        result["writer_source_commit"]=FROZEN_WRITER_SOURCE
        result["apk_sha256"][WRITER]=FROZEN_WRITER
        result["signer_sha256"][WRITER]=FROZEN_WRITER_SIGNER
    return result

def props(page):
    return dict(expected_props(page),boot_id="321e4567-e89b-12d3-a456-426614174000",utc_day="2026-12-28")

class FinalProbeTests(unittest.TestCase):
    def test_exact_manifest_for_two_lanes(self):
        for page in LANES:self.assertEqual(manifest_validate(manifest(page)),manifest(page))
        for key,val in [("image_package","wrong"),("image_revision",6),("page_size",8192),
                        ("schema","other"),("source_commit","not-sha"),("source_tree","2"*39),
                        ("writer_source_commit","3"*40)]:
            with self.subTest(key=key),self.assertRaises(ValueError):
                manifest_validate(dict(manifest(16384),**{key:val}))
    def test_package_and_signer_lock(self):
        for key,pkg,val in [("apk_sha256",WRITER,FROZEN_WRITER),("apk_sha256",TEST,"a"*64),
                            ("apk_sha256",APP,"invalid"),("signer_sha256",TEST,"f"*64)]:
            m=manifest(16384);m[key][pkg]=val
            with self.subTest(key=key,pkg=pkg),self.assertRaises(ValueError):manifest_validate(m)
        for key in ("apk_sha256","signer_sha256"):
            m=manifest(4096);m[key][WRITER]="4"*64
            with self.assertRaises(ValueError):manifest_validate(m)
            m=manifest(4096);m[key]["unexpected"]="f"*64
            with self.assertRaises(ValueError):manifest_validate(m)
    def test_actual_pair_and_16k_noncompat(self):
        for page in LANES:
            guard_device("emulator-5588",props(page),page)
            for key,wrong in [("sdk","35"),("hardware","qcom"),("abi","arm64-v8a"),
                ("name","HD05eUiGrantSynthetic"),("guest_name","other"),
                ("model","bad-model"),("page","8192"),("airplane","0"),("boot_complete","0"),
                ("boot_id",""),("utc_day","20261228")]:
                with self.assertRaises(ValueError):guard_device("emulator-5588",dict(props(page),**{key:wrong}),page)
        for key,wrong in [("linker_compat","true"),("pm_compat_disabled","false")]:
            with self.assertRaises(ValueError):guard_device("emulator-5588",dict(props(16384),**{key:wrong}),16384)
        for s in ("actual-phone","emulator-5589","emulator-5552"):
            with self.assertRaises(ValueError):guard_device(s,props(16384),16384)
        with self.assertRaises(ValueError):guard_device("emulator-5588",props(4096),16384)
    def test_no_old_boot_or_date_rollover(self):
        p=props(16384);verify_same_boot(p,copy.deepcopy(p))
        for key,wrong in [("boot_id","221e4567-e89b-12d3-a456-426614174000"),("utc_day","2026-12-29"),("linker_compat","true")]:
            with self.assertRaises(ValueError):verify_same_boot(p,dict(p,**{key:wrong}))
    def test_strict_runner(self):
        ok="INSTRUMENTATION_STATUS_CODE: 1\nINSTRUMENTATION_STATUS_CODE: 0\nOK (1 test)\nINSTRUMENTATION_CODE: -1\n"
        self.assertTrue(strict_result(0,ok))
        for bad in (ok+"FAILURES!!!",ok.replace("CODE: 0","CODE: -2"),
                    ok.replace("CODE: -1","CODE: 0"),ok.replace("(1 test)","(0 tests)"),"OK (1 test)"):
            self.assertFalse(strict_result(0,bad))
        self.assertFalse(strict_result(1,ok))

    def test_guard_writer_strict(self):
        ok="INSTRUMENTATION_RESULT: fixture=guard-ok\nINSTRUMENTATION_CODE: -1\n"
        self.assertTrue(strict_writer_guard_result(0,ok))
        for bad in (ok+"Process crashed",ok.replace("guard-ok","initial-ok"),ok.replace("-1","0"),
            ok+"INSTRUMENTATION_CODE: -1\n",ok+"INSTRUMENTATION_RESULT: fixture=guard-ok\n",
            "INSTRUMENTATION_CODE: -1"):
            self.assertFalse(strict_writer_guard_result(0,bad))
        self.assertFalse(strict_writer_guard_result(1,ok))

    def test_guard_only_receipt_required(self):
        with tempfile.TemporaryDirectory() as tmp:
            path=pathlib.Path(tmp);identity=props(16384);manifest_sha="a"*64
            f=Fixture(pathlib.Path("adb"),"emulator-5588",path,manifest(16384),manifest_sha)
            with self.assertRaises(FileNotFoundError):f.require_guard_only(identity)
            reader=path/"guard-reader.log";writer=path/"guard-writer.log"
            reader.write_text("INSTRUMENTATION_STATUS_CODE: 1\nINSTRUMENTATION_STATUS_CODE: 0\nOK (1 test)\nINSTRUMENTATION_CODE: -1\n")
            writer.write_text("INSTRUMENTATION_RESULT: fixture=guard-ok\nINSTRUMENTATION_CODE: -1\n")
            proof={"passed":True,"reader":True,"writer":True,"identity":identity,"manifest_sha256":manifest_sha,
                   "log_sha256":{"reader":sha(reader),"writer":sha(writer)}}
            result=path/"guard-only-result.json"
            result.write_text(json.dumps(proof));f.require_guard_only(identity)
            for key,val in (("passed",False),("writer",False),("manifest_sha256","b"*64),("identity",dict(identity,boot_id="other"))):
                result.write_text(json.dumps(dict(proof,**{key:val})))
                with self.assertRaises(ValueError):f.require_guard_only(identity)
            result.write_text(json.dumps(proof));writer.write_text("INSTRUMENTATION_RESULT: fixture=guard-ok\nINSTRUMENTATION_CODE: 0\n")
            with self.assertRaises(ValueError):f.require_guard_only(identity)
            fake=dict(proof,log_sha256={"reader":sha(reader),"writer":sha(writer)})
            result.write_text(json.dumps(fake))
            with self.assertRaises(ValueError):f.require_guard_only(identity)

if __name__=="__main__":unittest.main(verbosity=2)
