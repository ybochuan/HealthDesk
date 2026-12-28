"""Pure synthetic negative controls. No actual APK, Android, device or SDK."""
import contextlib
import io
import pathlib
import subprocess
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

    def test_hc_checker_calls_aapt_and_checks_old_dex_assertions(self):
        import verify_m567_hc_apk as v
        package="org.healthdesk.preview.m5hc"
        expected={"android.permission.health.READ_WEIGHT","android.permission.health.READ_SLEEP",
                  "android.permission.health.READ_STEPS","android.permission.USE_BIOMETRIC",
                  package+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"}
        perms="package: "+package+"\n"+"\n".join("uses-permission: name='"+n+"'" for n in expected)
        badge="package: name='"+package+"' versionCode='3'\nsdkVersion:'36'\ntargetSdkVersion:'36'\n"
        with tempfile.TemporaryDirectory() as work:
            apk=pathlib.Path(work)/"fixture.apk"
            base=b" ".join(("Lorg/healthdesk/preview/"+n+";").encode() for n in
                ("HcPlatform","HcAuthority","HcLedger","HcWeight","HcSleep","HcSteps")) + b" androidx/health/connect/client"
            for extra in (b"",b"Lorg/healthdesk/preview/M7NativeController;"):
                with zipfile.ZipFile(apk,"w") as z:z.writestr("classes.dex",base+extra)
                with patch("subprocess.check_output",side_effect=[perms,badge]) as aapt, contextlib.redirect_stdout(io.StringIO()):
                    if extra:
                        with self.assertRaises(AssertionError): v.verify(pathlib.Path("aapt"),apk)
                    else: v.verify(pathlib.Path("aapt"),apk)
                    self.assertTrue(all(call.args[0][-1]==str(apk) for call in aapt.call_args_list))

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
