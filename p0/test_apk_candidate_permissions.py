"""Pure synthetic negative controls. No actual APK, Android, device or SDK."""
import contextlib
import io
import pathlib
import subprocess
import struct
import sys
import tempfile
import unittest
from unittest.mock import patch
import zipfile

class PermissionProofTests(unittest.TestCase):
    def test_legacy_report_was_not_bound_to_apk(self):
        # A fake zip with exactly the old string markers is not a real APK.
        # It demonstrates the old tool never asks aapt which permissions this file requests.
        with tempfile.TemporaryDirectory() as work:
            d = pathlib.Path(work)
            apk = d / "fixture.zip"
            names = ("HcPlatform","HcAuthority","HcLedger","HcWeight","HcSleep","HcSteps")
            with zipfile.ZipFile(apk, "w") as z:
                z.writestr("classes.dex", b" ".join(("Lorg/healthdesk/preview/"+n+";").encode() for n in names)
                           + b" androidx/health/connect/client")
            txt = d / "unrelated-permissions.txt"
            txt.write_text("package: org.healthdesk.preview.m5hc\n" +
                "\n".join("uses-permission: name='"+n+"'" for n in (
                "android.permission.health.READ_WEIGHT","android.permission.health.READ_SLEEP",
                "android.permission.health.READ_STEPS","android.permission.USE_BIOMETRIC",
                "org.healthdesk.preview.m5hc.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION")), encoding="utf8")
            p = subprocess.run([sys.executable, str(pathlib.Path(__file__).with_name("verify_m567_hc_apk.py")), str(apk), str(txt)], capture_output=True)
            self.assertNotEqual(p.returncode, 0, "unbound manifest report was accepted")

    def test_exact_permission_proof_requires_aapt_read_from_the_apk(self):
        import apk_candidate_permissions as p
        package = "org.healthdesk.preview.m6"
        allowed = p.ordinary_permissions(package)
        def perms(names): return "package: "+package+"\n"+"\n".join("uses-permission: name='"+n+"'" for n in names)
        def badging(): return "package: name='"+package+"' versionCode='3'\nsdkVersion:'36'\ntargetSdkVersion:'36'\n"
        with tempfile.TemporaryDirectory() as work:
            apk=pathlib.Path(work)/"fixture.apk"
            apk.write_bytes(b"synthetic fixture")
            with patch.object(p.subprocess,"check_output",side_effect=[perms(allowed),badging()]) as aapt:
                p.verify_permissions(pathlib.Path("aapt"),apk,package,allowed)
                self.assertEqual(aapt.call_count,2)
                self.assertTrue(all(str(call.args[0][-1])==str(apk) for call in aapt.call_args_list))
            for invalid in [perms(allowed | {"android.permission.READ_CONTACTS"}),
                            perms(allowed - {"android.permission.USE_BIOMETRIC"}),
                            perms(allowed).replace("package: "+package,"package: other"),
                            perms(allowed)+"\nuses-permission-sdk-23: name='android.permission.READ_SMS'\n",
                            perms(allowed)+"\nuses-permission: malformed\n"]:
                with patch.object(p.subprocess,"check_output",return_value=invalid):
                    with self.assertRaises(ValueError): p.verify_permissions(pathlib.Path("aapt"),apk,package,allowed)
            with patch.object(p.subprocess,"check_output",side_effect=[perms(allowed),badging().replace("targetSdkVersion:'36'","targetSdkVersion:'35'")]):
                with self.assertRaises(ValueError): p.verify_permissions(pathlib.Path("aapt"),apk,package,allowed)

    def test_ordinary_checker_rejects_unexpected_requested_permissions(self):
        import verify_m5_apks as v
        pkg="org.healthdesk.preview"
        good="package: "+pkg+"\nuses-permission: name='android.permission.USE_BIOMETRIC'\nuses-permission: name='"+pkg+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'\n"
        bad=good+"uses-permission: name='android.permission.READ_CONTACTS'\n"
        badging="package: name='"+pkg+"' versionCode='3'\nsdkVersion:'36'\ntargetSdkVersion:'36'\n"
        with tempfile.TemporaryDirectory() as work:
            root=pathlib.Path(work)
            app=root/"outputs/apk/debug/app-debug.apk"
            app.parent.mkdir(parents=True)
            with zipfile.ZipFile(app,"w") as z:z.writestr("classes.dex",b"synthetic")
            def report(permissions):
                return lambda argv, **kw: permissions if argv[2]=="permissions" else badging
            with patch.object(v,"root",root), patch("subprocess.check_output",side_effect=report(good)), contextlib.redirect_stdout(io.StringIO()):
                v.verify(pathlib.Path("aapt"),"")
            with patch.object(v,"root",root), patch("subprocess.check_output",side_effect=report(bad)), contextlib.redirect_stdout(io.StringIO()):
                with self.assertRaises((ValueError,AssertionError)): v.verify(pathlib.Path("aapt"),"")

    @staticmethod
    def dex_fixture(defined, references=(), extra_strings=()):
        # Synthetic minimal DEX table fixture, no executable bytecode. A descriptor
        # present in strings/types does not prove it exists in class_defs.
        names=list(dict.fromkeys([*defined,*references]));strings=[*names,*extra_strings]
        so=112;to=so+4*len(strings);co=to+4*len(names);data_off=co+32*len(defined)
        b=bytearray(data_off);b[:8]=b"dex\n039\x00"
        struct.pack_into("<II",b,36,112,0x12345678)
        struct.pack_into("<II",b,56,len(strings),so);struct.pack_into("<II",b,64,len(names),to)
        struct.pack_into("<II",b,96,len(defined),co)
        for i,desc in enumerate(names):struct.pack_into("<I",b,to+4*i,strings.index(desc))
        for i,desc in enumerate(defined):struct.pack_into("<I",b,co+32*i,names.index(desc))
        for i,name in enumerate(strings):
            struct.pack_into("<I",b,so+4*i,len(b));assert len(name)<128;b.extend(bytes([len(name)])+name+b"\x00")
        struct.pack_into("<I",b,32,len(b));return bytes(b)

    def hc_case(self, app_classes, test_classes, app_refs=(), test_refs=(), app_extra=(),
                test_extra=(), bad_target=False, extra_test_permission=False, valid=True):
        import verify_m567_hc_apk as v
        package="org.healthdesk.preview.m5hc";test_package=package+".test"
        expected={"android.permission.health.READ_WEIGHT","android.permission.health.READ_SLEEP",
                  "android.permission.health.READ_STEPS","android.permission.USE_BIOMETRIC",
                  package+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"}
        target_permissions={"android.permission.REORDER_TASKS"}
        if extra_test_permission:target_permissions.add("android.permission.health.READ_WEIGHT")
        def perms(pkg,names):return "package: "+pkg+"\n"+"\n".join("uses-permission: name='"+n+"'" for n in sorted(names))
        def badge(pkg):return "package: name='"+pkg+"' versionCode='3'\nsdkVersion:'36'\ntargetSdkVersion:'36'\n"
        def descs(names):return tuple(v.descriptor(n) for n in names)
        with tempfile.TemporaryDirectory() as work:
            app=pathlib.Path(work)/"app.apk";test=pathlib.Path(work)/"test.apk"
            with zipfile.ZipFile(app,"w") as z:
                z.writestr("classes.dex",self.dex_fixture(descs(app_classes),descs(app_refs),(b"androidx/health/connect/client",*app_extra)))
            with zipfile.ZipFile(test,"w") as z:
                z.writestr("classes.dex",self.dex_fixture(descs(test_classes),descs(test_refs),test_extra))
            def report(argv,**kw):
                self.assertIn(argv[3],(str(app),str(test)))
                is_app=argv[3]==str(app);pkg=package if is_app else test_package
                if argv[2]=="permissions":return perms(pkg,expected if is_app else target_permissions)
                if argv[2]=="badging":return badge(pkg)
                self.assertEqual(argv[2],"xmltree");self.assertFalse(is_app)
                target="wrong.package" if bad_target else package
                return 'A: android:targetPackage(0x0101021b)="'+target+'"\nA: android:name(0x01010003)="androidx.test.runner.AndroidJUnitRunner"'
            with patch("subprocess.check_output",side_effect=report) as aapt, contextlib.redirect_stdout(io.StringIO()):
                if valid:v.verify(pathlib.Path("aapt"),app,test)
                else:
                    with self.assertRaises((AssertionError,ValueError)):v.verify(pathlib.Path("aapt"),app,test)
                self.assertTrue(aapt.call_count>=2)
                if valid:self.assertTrue(any(call.args[0][3]==str(test) for call in aapt.call_args_list))

    def test_hc_checker_calls_exact_aapt_and_checks_app_test_definitions(self):
        import verify_m567_hc_apk as v
        self.hc_case(v.SHARED,v.FIXTURE+v.TESTS,test_refs=v.SHARED)

    def test_hc_checker_rejects_fixture_in_app_even_if_reference_only(self):
        import verify_m567_hc_apk as v
        for name in v.FIXTURE+v.FIXTURE_UI+v.LEGACY_FIXTURE_FACADES+v.OTHER_APP_FORBIDDEN:
            with self.subTest(name=name):
                self.hc_case(v.SHARED+(name,),v.FIXTURE+v.TESTS,valid=False)
                self.hc_case(v.SHARED,v.FIXTURE+v.TESTS,app_refs=(name,),valid=False)
        self.hc_case(v.SHARED,v.FIXTURE+v.TESTS,app_extra=(b"syntheticWeightFeed",),valid=False)

    def test_hc_checker_rejects_missing_or_wrong_side_actual_class_definitions(self):
        import verify_m567_hc_apk as v
        for name in v.SHARED:
            self.hc_case(tuple(n for n in v.SHARED if n!=name),v.FIXTURE+v.TESTS,app_refs=(name,),valid=False)
        for name in v.FIXTURE+v.TESTS:
            self.hc_case(v.SHARED,tuple(n for n in v.FIXTURE+v.TESTS if n!=name),test_refs=(name,),valid=False)
        self.hc_case(v.SHARED,v.FIXTURE+v.TESTS+("HcPlatform",),valid=False)
        self.hc_case(v.SHARED,v.FIXTURE+v.TESTS+("HcLabController",),valid=False)
        self.hc_case(v.SHARED,v.FIXTURE+v.TESTS,bad_target=True,valid=False)
        self.hc_case(v.SHARED,v.FIXTURE+v.TESTS,extra_test_permission=True,valid=False)

    def test_digest_stays_bound_to_original_file(self):
        import apk_candidate_permissions as p
        with tempfile.TemporaryDirectory() as work:
            apk=pathlib.Path(work)/"fixture.apk";apk.write_bytes(b"before")
            with self.assertRaises(ValueError):
                with p.frozen_apk(apk) as digest:
                    apk.write_bytes(b"after")
            with p.frozen_apk(apk) as digest:
                self.assertEqual(len(digest),64)

if __name__ == "__main__":
    unittest.main()
