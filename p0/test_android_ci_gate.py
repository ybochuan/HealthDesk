import json
import pathlib
import struct
import subprocess
import tempfile
import unittest
import zipfile
import xml.etree.ElementTree as ET
import android_ci_gate as gate

ROOT = pathlib.Path(__file__).resolve().parents[1]

class ImpactTest(unittest.TestCase):
    def test_mobile_only_change_needs_gate(self):
        # Actual PR20 scope shape: mobile, p0 harness, plan docs, historical ledgers.
        self.assertTrue(gate.affected([
            "mobile/android/app/build.gradle",
            "mobile/android/m7Lab/src/test/kotlin/org/healthdesk/ble/ProcessBleOwnerTest.kt",
            "p0/verify_m567_hc_apk.py",
            "AGENTS.md", "PROGRESS.md"]))
    def test_unrelated_docs_design_not_applicable(self):
        self.assertFalse(gate.affected(["README.md","PROGRESS.md","docs/sport/plan.md","design/v2/style.css"]))
    def test_shared_and_unknown_paths_fail_closed(self):
        for path in ("p0/fixtures/mobile-ingest-r0/golden.json","docs/error-codes.json",
                     "p1/core/src/ingest_contract/m3.json","p0/test_m4_enroll.py",
                     ".github/workflows/android-p5.yml","tools/unclassified.py"):
            self.assertTrue(gate.affected([path]),path)
    def test_bad_or_empty_paths_rejected(self):
        for values in ([],["../mobile/android/app/build.gradle"],["/private"],["x\0y"],["bad\nname"]):
            with self.assertRaises(ValueError): gate.affected(values)

# Exact, frozen Git blob facts separately obtained from GitHub connector.
COMMON={
 "build.gradle":"8c07808ec43ea27ed83915abe033febbf2ceaaa4",
 "gradle.properties":"6f0d549f56906c208e899ee6d584e4d27db6cb57",
 "gradle/wrapper/gradle-wrapper.properties":"5b6dcc2d2c4fa76511b5bd6d308b92dbaef5595f",
 "gradle/wrapper/gradle-wrapper.jar":"a4b76b9530d66f5e68d973ea569d8e19de379189",
 "gradlew":"f5feea6d6b116baaca5a2642d4d9fa1f47d574a7",
 "gradlew.bat":"9d21a21834d5195c278ba17baec3115b2aaab06e",
 "settings-gradle.lockfile":"709a43f74f807462af96e6fa3dee48a1b4f9d7cb",
 "app/gradle.lockfile":"e7dca7b0debbd22a42f23f49a34426e4f4057300",
 "contract/gradle.lockfile":"836625a126406855ebfb099b434e41c1d727f3eb",
 "contract/build.gradle":"8432f78be8c40dc53d67acc43f47158a5306c2ca",
}
M14={**COMMON,
 "app/build.gradle":"7bdabca678f08a72de658618bc20e55dbd690274",
 "settings.gradle":"3fe099496023c19bf703c332627a81608a061fa5",
 "gradle/libs.versions.toml":"336f2fa70063e6ee93f29eaa94b3353549ce1ddb",
 "gradle/verification-metadata.xml":"c53ecd27c882643f27cd3ce786bdcee18f1e66b6",
}
M567={**COMMON,
 "app/build.gradle":"6672f8224cf8a4e9f0b04e46099b92a039fde6ee",
 "settings.gradle":"a5ac20f03cf1f20c7b83d13bde516f33d5545256",
 "gradle/libs.versions.toml":"cc4ea4cf19e9832e49a592d6e776d26ba15f770b",
 "gradle/verification-metadata.xml":"1411e81e73806521eac80ff8fa50aea078fd52b7",
 "app/m5Hc.lockfile":"a68b3c864ea81facdea000782d9a9c16c843128d",
 "m6CareLab/gradle.lockfile":"4e58d990919ff53757da514537805c182cd4af9f",
 "m7Lab/gradle.lockfile":"746284e143c98c9903fd92920064356a306ac5e5",
 "m6CareLab/build.gradle":"f0a49dd8868a4d9e0a97da986907f2d87a68dd74",
 "m7Lab/build.gradle":"94ac2b98fc92bd25a4b69f7c7038ab44b47d1cf4",
}
MODES14=["ordinary","m4"]
MODES567=["ordinary","m4","m5-synthetic","m5-readiness-arm64","m5-readiness-x86_64","m5-hc","m6","m7"]

class PolicyTest(unittest.TestCase):
    def test_actual_base_and_candidate_profiles(self):
        self.assertEqual(gate.profile(M14),"m14")
        self.assertEqual(gate.profile(M567),"m567")
        self.assertEqual(gate.modes("m14"),MODES14)
        self.assertEqual(gate.modes("m567"),MODES567)
    def test_partial_lock_unknown_build_reject(self):
        for bad in ({k:v for k,v in M567.items() if k!="app/m5Hc.lockfile"},
                    {**M14,"app/m5Hc.lockfile":M567["app/m5Hc.lockfile"]},
                    {**M567,"app/build.gradle":"a"*40},
                    {**M567,"gradle/wrapper/gradle-wrapper.jar":"b"*40}):
            with self.assertRaises(ValueError):gate.profile(bad)
    def test_mode_drop_rejected(self):
        with self.assertRaises(ValueError):gate.layout_transition("m567","m14")
        gate.layout_transition("m14","m567")
    def test_layout_cannot_be_not_applicable(self):
        with self.assertRaises(ValueError):gate.plan_data("m14","m567",["README.md"])
    def test_duplicate_or_unexpected_mode_rejected(self):
        plan=gate.plan_data("m14","m14",["mobile/android/app/build.gradle"])
        plan["matrix"]["include"]=[{"mode":"ordinary"},{"mode":"ordinary"}]
        with self.assertRaises(ValueError):gate.aggregate("success","success","success",plan)
    def test_actual_git_identity_and_union_of_changed_paths(self):
        with tempfile.TemporaryDirectory() as tmp:
            d=pathlib.Path(tmp)
            def git(*args): return subprocess.check_output(["git","-C",str(d),*args],stderr=subprocess.STDOUT,text=True).strip()
            git("init","-b","main");git("config","user.name","Synthetic Fixture");git("config","user.email","fixture@example.invalid")
            (d/"removed.txt").write_text("old");git("add",".");git("commit","-m","common")
            ancestor=git("rev-parse","HEAD");git("checkout","-b","head")
            (d/"removed.txt").unlink();(d/"mobile.txt").write_text("new");git("add","-A");git("commit","-m","head")
            head=git("rev-parse","HEAD");git("checkout","main")
            (d/"unrelated.txt").write_text("base only");git("add",".");git("commit","-m","base")
            base=git("rev-parse","HEAD");git("merge","--no-ff","head","-m","merge")
            merge=git("rev-parse","HEAD")
            self.assertEqual(gate.identity(d,base,head,merge),ancestor)
            self.assertEqual(set(gate.names(d,ancestor,head)+gate.names(d,base,merge)),{"mobile.txt","removed.txt"})
            with self.assertRaises(ValueError):gate.identity(d,head,base,merge)
            with self.assertRaises(ValueError):gate.identity(d,base,head,head)
    def test_flags_and_readiness_isolation(self):
        self.assertEqual(gate.mode_spec("m7")["flags"],["m7Lab=true","m7NativeLab=true"])
        self.assertEqual(gate.mode_spec("m5-readiness-arm64")["abis"],["arm64-v8a"])
        self.assertEqual(gate.mode_spec("m5-readiness-x86_64")["dir"],"m5Readiness-x86_64")
        self.assertEqual(gate.mode_spec("ordinary")["flags"],[])
        self.assertEqual(gate.mode_spec("m5-hc")["suffix"],".m5hc")
    def test_matrix_and_aggregate_reject_fake_success(self):
        p=gate.plan_data("m14","m567",["mobile/android/app/build.gradle"])
        self.assertEqual(p["matrix"]["include"],[{"mode":m} for m in MODES567])
        self.assertEqual(gate.aggregate("success","success","success",p),"PASS_STATIC_BUILD_ONLY")
        for results in (("failure","success","success"),("success","skipped","success"),("success","success","cancelled")):
            with self.assertRaises(ValueError):gate.aggregate(*results,p)
        bad=dict(p,matrix={"include":[{"mode":"ordinary"}]})
        with self.assertRaises(ValueError):gate.aggregate("success","success","success",bad)
        n=gate.plan_data("m14","m14",["docs/sport/t01.md"])
        self.assertEqual(gate.aggregate("success","skipped","skipped",n),"NOT_APPLICABLE")
        with self.assertRaises(ValueError):gate.aggregate("success","success","skipped",n)

class ArtifactTest(unittest.TestCase):
    def make_elf(self, machine=62, align=16384, delta=0):
        ident=b"\x7fELF\x02\x01\x01"+b"\x00"*9
        header=ident+struct.pack("<HHIQQQIHHHHHH",3,machine,1,0,64,0,0,64,56,1,0,0,0)
        ph=struct.pack("<IIQQQQQQ",1,5,0,delta,0,120,120,align)
        return header+ph
    def test_detached_sdk_stub_rejects_arbitrary_bytes(self):
        import android_ci_build as build
        with self.assertRaises(ValueError):build.verify_stub_bytes(b"unapproved android.jar")
    def test_elf_alignment_machine_and_truncation(self):
        import android_ci_build as build
        self.assertEqual(build.elf_alignments(self.make_elf(),"x86_64"),[16384])
        self.assertEqual(build.elf_alignments(self.make_elf(machine=183),"arm64-v8a"),[16384])
        for binary,abi in [(self.make_elf(align=4096),"x86_64"),(self.make_elf(delta=1),"x86_64"),
                           (self.make_elf(),"arm64-v8a"),(self.make_elf()[:-1],"x86_64")]:
            with self.assertRaises(ValueError):build.elf_alignments(binary,abi)
    def test_permissions_are_exact_and_bound_to_package(self):
        import android_ci_build as build
        pkg="org.healthdesk.preview"
        expected={pkg+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION","android.permission.USE_BIOMETRIC"}
        dump="package: "+pkg+"\n"+"\n".join("uses-permission: name='"+v+"'" for v in sorted(expected))
        self.assertEqual(build.requested_permissions(dump,pkg),expected)
        self.assertEqual(build.app_permissions(pkg,"ordinary"),expected)
        with self.assertRaises(ValueError):build.requested_permissions(dump,"wrong.pkg")
        with self.assertRaises(ValueError):build.requested_permissions(dump+"\nuses-permission: bogus",pkg)
        self.assertNotIn("android.permission.health.READ_WEIGHT",build.app_permissions(pkg,"ordinary"))
    def test_junit_rejects_skip_empty_small_or_failure(self):
        import android_ci_build as build
        with tempfile.TemporaryDirectory() as tmp:
            d=pathlib.Path(tmp)
            p=d/"TEST-fixture.xml"
            for tests,failed,skipped in [(0,0,0),(1,1,0),(1,0,1)]:
                p.write_text(f'<testsuite tests="{tests}" failures="{failed}" errors="0" skipped="{skipped}">'+('<testcase name="x"/>' if tests else '')+'</testsuite>')
                with self.assertRaises(ValueError):build.junit_counts(d,1)
            p.write_text('<testsuite tests="1" failures="0" errors="0" skipped="0"><testcase name="x"/></testsuite>')
            self.assertEqual(build.junit_counts(d,1)["tests"],1)
            with self.assertRaises(ValueError):build.junit_counts(d,2)
    def test_actual_lint_report_and_preview_version_are_required(self):
        import android_ci_build as build
        with tempfile.TemporaryDirectory() as tmp:
            p=pathlib.Path(tmp)/"lint.xml"
            p.write_text('<issues><issue severity="Warning"/></issues>')
            self.assertEqual(build.lint_counts(p),{"Warning":1})
            for body in ('<issues><issue severity="Fatal"/></issues>','<issues><issue severity="Error"/></issues>','<wrong/>'):
                p.write_text(body)
                with self.assertRaises(ValueError):build.lint_counts(p)
            p.unlink()
            with self.assertRaises(ValueError):build.lint_counts(p)
        self.assertEqual(build.app_version("package: name='org.healthdesk.preview' versionCode='3' versionName='0.3-m2'"),{"versionCode":"3","versionName":"0.3-m2"})
        with self.assertRaises(ValueError):build.app_version("package: name='org.healthdesk.preview' versionCode='4' versionName='0.3-m2'")
    def test_unittest_rejects_incomplete_missing_or_skipped(self):
        import android_ci_build as build
        self.assertEqual(build.unittest_counts("Ran 5 tests in 0.014s\n\nOK",5),5)
        for log in ("Ran 0 tests in 0s\nOK","Ran 5 tests in 0s\nOK (skipped=1)","Ran 5 tests in 0s\nFAILED","OK"):
            with self.assertRaises(ValueError):build.unittest_counts(log,5)
    def test_positive_and_negative_logs_require_correct_reasons(self):
        import android_ci_build as build
        build.check_tasks("assembleDebug - Builds Debug\nBUILD SUCCESSFUL",False)
        with self.assertRaises(ValueError):build.check_tasks("assembleRelease\nassembleDebug\nBUILD SUCCESSFUL",False)
        with self.assertRaises(ValueError):build.check_tasks("assembleDebug\nBUILD FAILED",False)
        build.check_negative(1,"BUILD FAILED\nAndroid application experiments are mutually exclusive","Android application experiments are mutually exclusive")
        with self.assertRaises(ValueError):build.check_negative(1,"BUILD FAILED\nDependency download error","Android application experiments are mutually exclusive")
        with self.assertRaises(ValueError):build.check_negative(0,"BUILD FAILED\nAndroid application experiments are mutually exclusive","Android application experiments are mutually exclusive")

if __name__=="__main__": unittest.main()
