"""Synthetic unit tests of the final M7 emulator/APK admission gate. No ADB."""
import unittest
import verify_m7_final_fixture as f

A="a"*64
B="b"*64
BASE="/data/app/~~fixture/org.healthdesk.preview.m7native-ABC/base.apk"
TEST_BASE="/data/app/~~fixture/org.healthdesk.preview.m7native.test-DEF/base.apk"
T=f.target_for("emulator-5590","HDM7Final16KSynthetic",16384,A,B)

class Fake:
    def __init__(self, patches=None):
        self.replies={
            ("emu","avd","name"): "HDM7Final16KSynthetic\nOK\n",
            ("shell","getprop","ro.build.version.sdk"): "36\n",
            ("shell","getprop","ro.kernel.qemu"): "1\n",
            ("shell","getconf","PAGE_SIZE"): "16384\n",
            ("shell","pm","path",f.PKG): "package:"+BASE+"\n",
            ("shell","pm","path",f.TEST_PKG): "package:"+TEST_BASE+"\n",
            ("shell","sha256sum",BASE): A+"  "+BASE+"\n",
            ("shell","sha256sum",TEST_BASE): B+"  "+TEST_BASE+"\n",
            ("shell","pm","list","instrumentation"): "instrumentation:"+f.RUNNER+" (target="+f.PKG+")\n",
        }
        self.replies.update(patches or {})
        self.calls=[]
    def __call__(self,*args):
        self.calls.append(args)
        return self.replies[args]

class FinalAdmissionTest(unittest.TestCase):
    def test_exact_two_synthetic_pairs_and_distinct_artifact_hashes(self):
        self.assertEqual(f.target_for("emulator-5592","HDM7Final4KSynthetic",4096,A,B).page,4096)
        self.assertEqual(T.page,16384)
        for args in [("physical-phone","HDM7Final16KSynthetic",16384,A,B),
                     ("emulator-5590","HDM7Final4KSynthetic",4096,A,B),
                     ("emulator-5592","HDM7Final4KSynthetic",16384,A,B),
                     ("emulator-5590","HDM7Final16KSynthetic",16384,A,A),
                     ("emulator-5590","HDM7Final16KSynthetic",16384,"bad",B)]:
            with self.assertRaises(RuntimeError): f.target_for(*args)

    def test_positive_identity_requires_app_test_and_matching_runner(self):
        device=Fake()
        f.identity(device,T)
        self.assertEqual(len(device.calls),9)
        self.assertEqual(device.calls[-1],("shell","pm","list","instrumentation"))

    def test_wrong_name_page_api_or_physical_stops_before_package_reads(self):
        for patch in [{("emu","avd","name"):"wrong"},
                      {("shell","getprop","ro.build.version.sdk"):"35"},
                      {("shell","getprop","ro.kernel.qemu"):"0"},
                      {("shell","getconf","PAGE_SIZE"):"4096"}]:
            d=Fake(patch)
            with self.assertRaises(RuntimeError): f.identity(d,T)
            self.assertFalse(any(c[:3]==("shell","pm","path") for c in d.calls))

    def test_installed_app_and_test_must_be_exact_single_safe_base(self):
        for patch in [{("shell","pm","path",f.PKG):"package:"+BASE+"\npackage:/data/app/split.apk\n"},
                      {("shell","pm","path",f.PKG):"package:/sdcard/other.apk"},
                      {("shell","pm","path",f.PKG):"package:/data/app/bad;cmd/base.apk"},
                      {("shell","sha256sum",BASE): B+"  "+BASE+"\n"},
                      {("shell","sha256sum",TEST_BASE): A+"  "+TEST_BASE+"\n"},
                      {("shell","sha256sum",TEST_BASE): B+"  "+BASE+"\n"},
                      {("shell","pm","list","instrumentation"):"instrumentation:incorrect (target="+f.PKG+")"}]:
            with self.assertRaises(RuntimeError): f.identity(Fake(patch),T)

    def result(self, names=None, status=0, completion="-1", count=7):
        lines=[]
        for method in sorted(f.EXPECTED_METHODS if names is None else names):
            lines.extend(["INSTRUMENTATION_STATUS: class="+f.TEST_CLASS,
                          "INSTRUMENTATION_STATUS: test="+method,
                          "INSTRUMENTATION_STATUS_CODE: 1",
                          "INSTRUMENTATION_STATUS: class="+f.TEST_CLASS,
                          "INSTRUMENTATION_STATUS: test="+method,
                          "INSTRUMENTATION_STATUS_CODE: "+str(status)])
        lines += [f"OK ({count} tests)","INSTRUMENTATION_CODE: "+completion]
        return "\n".join(lines)
    def test_instrumentation_needs_all_exact_seven_success_callbacks_and_terminal(self):
        self.assertEqual(f.verify_native_result(self.result()),7)
        names=sorted(f.EXPECTED_METHODS)
        for output in (self.result(names[:-1]),self.result(names[:-1]+["fakeTest"]),
                       self.result(names[:-1]+[names[0]]),self.result(status=-2),
                       self.result(status=-3),self.result(completion="0"),
                       self.result(count=4),"OK (7 tests)\nINSTRUMENTATION_CODE: -1"):
            with self.assertRaises(RuntimeError): f.verify_native_result(output)

if __name__=="__main__": unittest.main()
