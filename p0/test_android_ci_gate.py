import json
import pathlib
import struct
import subprocess
import tempfile
import unittest
from unittest.mock import patch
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
 "gradle/verification-metadata.xml":"39497d66f3ecc8bbb44c6bb54791ac42e1fad9de",
}
M567={**COMMON,
 "app/build.gradle":"e1d2fd5cf794fdad53813adb948369a6dc84e172",
 "settings.gradle":"a5ac20f03cf1f20c7b83d13bde516f33d5545256",
 "gradle/libs.versions.toml":"cc4ea4cf19e9832e49a592d6e776d26ba15f770b",
 "gradle/verification-metadata.xml":"437527ed19fadd5661ad0f4e363d32507d924443",
 "app/m5Hc.lockfile":"a68b3c864ea81facdea000782d9a9c16c843128d",
 "m6CareLab/gradle.lockfile":"4e58d990919ff53757da514537805c182cd4af9f",
 "m7Lab/gradle.lockfile":"746284e143c98c9903fd92920064356a306ac5e5",
 "m6CareLab/build.gradle":"f0a49dd8868a4d9e0a97da986907f2d87a68dd74",
 "m7Lab/build.gradle":"94ac2b98fc92bd25a4b69f7c7038ab44b47d1cf4",
}
LEGACY_M14={**M14,"gradle/verification-metadata.xml":"c53ecd27c882643f27cd3ce786bdcee18f1e66b6"}
LEGACY_M567={**M567,"gradle/verification-metadata.xml":"1411e81e73806521eac80ff8fa50aea078fd52b7"}
CLASSIFIER_ONLY_M14={**M14,"gradle/verification-metadata.xml":"f3956fcddf359eb8cbebff9f90015cd68f8539ff"}
CLASSIFIER_ONLY_M567={**M567,"gradle/verification-metadata.xml":"1004b48e20b2fe06cd8da1eb4bd4aba13ff16f68"}
MODES14=["ordinary","m4"]
MODES567=["ordinary","m4","m5-synthetic","m5-readiness-arm64","m5-readiness-x86_64","m5-hc","m6","m7"]

class PolicyTest(unittest.TestCase):
    def test_actual_base_and_candidate_profiles(self):
        self.assertEqual(gate.profile(M14),"m14")
        self.assertEqual(gate.profile(M567),"m567")
        self.assertEqual(gate.modes("m14"),MODES14)
        self.assertEqual(gate.modes("m567"),MODES567)
    def test_reject_reviewed_but_leaking_old_m567_build_profile(self):
        bad={**M567,"app/build.gradle":"6672f8224cf8a4e9f0b04e46099b92a039fde6ee"}
        with self.assertRaises(ValueError):gate.profile(bad)
        with self.assertRaises(ValueError):gate.profile(bad,allow_first_rollout_base=True)
    def test_exact_fixture_sources_required_in_m567_tree(self):
        root="mobile/android/"
        fixture="app/src/m5Fixture/kotlin/org/healthdesk/preview/"
        required=[fixture+n+".kt" for n in ("HcFixtureAuthority","HcFixturePages","HcFixtureWeight","HcFixtureSleep","HcFixtureSteps")]
        synthetic="app/src/m5Synthetic/kotlin/org/healthdesk/preview/HcLabController.kt"
        obsolete="app/src/m5Lab/kotlin/org/healthdesk/preview/HcLabController.kt"
        prefixes=["m6CareLab/src/A.kt","m7Lab/src/A.kt","m7PlatformContract/A.kt","app/src/m5Hc/A.kt","app/src/m6Lab/A.kt","app/src/m7NativeLab/A.kt"]
        def tree(paths,symlink=None):
            pairs=list(M567.items())+[(p,"a"*40) for p in paths]
            return b"".join(f"{'120000' if p==symlink else '100644'} blob {oid}\t{root}{p}\0".encode() for p,oid in pairs)
        good=prefixes+required+[synthetic]
        # Substitute the revised config map so the negative tests exercise the path fence independently.
        with patch.dict(gate.PROFILES,{"m567":M567}):
            with patch.object(gate,"git",return_value=tree(good)):
                self.assertEqual(gate.tree_profile(ROOT,"a"*40),"m567")
            for missing in required+[synthetic]:
                with patch.object(gate,"git",return_value=tree([p for p in good if p!=missing])):
                    with self.subTest(missing=missing),self.assertRaises(ValueError):gate.tree_profile(ROOT,"a"*40)
            with patch.object(gate,"git",return_value=tree(good+[obsolete])):
                with self.assertRaises(ValueError):gate.tree_profile(ROOT,"a"*40)
            with patch.object(gate,"git",return_value=tree(good,symlink=required[0])):
                with self.assertRaises(ValueError):gate.tree_profile(ROOT,"a"*40)
    def test_legacy_windows_only_lock_rejected_except_exact_first_base(self):
        for p in (LEGACY_M14,LEGACY_M567,CLASSIFIER_ONLY_M14,CLASSIFIER_ONLY_M567):
            with self.assertRaises(ValueError):gate.profile(p)
        self.assertEqual(gate.profile(LEGACY_M14,allow_first_rollout_base=True),"m14")
        for p in (LEGACY_M567,CLASSIFIER_ONLY_M14,CLASSIFIER_ONLY_M567):
            with self.assertRaises(ValueError):gate.profile(p,allow_first_rollout_base=True)
    def metadata_fixture(self):
        def component(group,name,version):return f'      <component group="{group}" name="{name}" version="{version}">\n'.encode()
        def artifact(name,sha,origin="Generated by Gradle"):
            return f'         <artifact name="{name}">\n            <sha256 value="{sha}" origin="{origin}"/>\n         </artifact>\n'.encode()
        a=component("com.android.tools.build","aapt2","8.9.2-12782657")
        w=artifact("aapt2-8.9.2-12782657-windows.jar","a1c812cc3100ef5ae90d46c12b2b8288133691ab63c5ec7b0f9a5da23b26549e")
        p=artifact("aapt2-8.9.2-12782657.pom","ea462f7f0d66a2bce906d761f51e391aeaea30bf790d8c4fe2082c747ef3be0b")
        j1=component("org.junit","junit-bom","5.10.2")
        j2=component("org.junit","junit-bom","5.9.2")
        c=component("org.jetbrains.kotlinx","kotlinx-coroutines-bom","1.7.1")
        close=b'      </component>\n'
        before=(b'<verification-metadata>\n'+a+w+p+close+c+artifact("kotlinx-coroutines-bom-1.7.1.pom","b925aa988c40a5c7aa0c77b21373feb18c39414926bd51c76ef44434f5bae9c2")+close+j1+artifact("junit-bom-5.10.2.pom","169dd904a4b0f6520cffe658cc62292bfe9f3c14a989fa92120724cde43a9968")+close+j2+artifact("junit-bom-5.9.2.pom","2ed07d65845131f5336a86476c9a4056b59d0b58b9815ab3679bb0f36f35f705")+close+b'</verification-metadata>\n')
        add_a=artifact("aapt2-8.9.2-12782657-linux.jar","ffb7b7d419c7341dd013f2f87bfb0148f8bff0a2a47c222f54935b3b8f233605","Google Maven official SHA-256")
        add_j1=artifact("junit-bom-5.10.2.module","de23b114b3e4119a8fe6eb17bed5a3852816698bace67071579d6d927ebb080a","Maven Central official SHA-256")
        add_j2=artifact("junit-bom-5.9.2.module","ab137ba5a8e32c9b066bf9126a1c76dd5614b724ba5c0b02549772b5e9f4cf1f","Maven Central official SHA-256")
        add_c=component("org.jetbrains.kotlinx","kotlinx-coroutines-bom","1.6.4")+artifact("kotlinx-coroutines-bom-1.6.4.pom","ab2614855fba66aa8a42514dbe3d5a884315ffe1ed63f5932e710a8006245ce1","Maven Central official SHA-256")+close
        good=before.replace(a,a+add_a).replace(j1,j1+add_j1).replace(j2,j2+add_j2).replace(c,add_c+c)
        return before,good,(add_a,add_j1,add_j2,add_c)
    def test_first_rollout_only_four_exact_artifacts(self):
        before,good,additions=self.metadata_fixture()
        gate.verify_first_rollout_metadata_transition(before,good)
        for item in additions:
            with self.assertRaises(ValueError):gate.verify_first_rollout_metadata_transition(before,good.replace(item,b"",1))
            with self.assertRaises(ValueError):gate.verify_first_rollout_metadata_transition(before,good+item)
            with self.assertRaises(ValueError):gate.verify_first_rollout_metadata_transition(before+item,good+item)
        for token in (b'ffb7b7d4',b'de23b114',b'ab137ba5',b'ab261485',b'a1c812cc',b'ea462f7f',b'169dd904',b'2ed07d65',b'b925aa98'):
            with self.assertRaises(ValueError):gate.verify_first_rollout_metadata_transition(before,good.replace(token,b'aaaaaaaa'))
        with self.assertRaises(ValueError):gate.verify_first_rollout_metadata_transition(before,good.replace(b'1.6.4',b'1.6.5'))
    def test_first_rollout_actual_git_accepts_seven_paths_and_rejects_extra(self):
        with tempfile.TemporaryDirectory() as tmp:
            d=pathlib.Path(tmp)
            def git(*args):return subprocess.check_output(["git","-C",str(d),*args],stderr=subprocess.STDOUT,text=True).strip()
            git("init","-b","main");git("config","user.name","Synthetic Fixture");git("config","user.email","fixture@example.invalid")
            metadata=d/gate.METADATA_PATH;metadata.parent.mkdir(parents=True)
            original,expected,_=self.metadata_fixture()
            metadata.write_bytes(original);git("add",".");git("commit","-m","historical base")
            base=git("rev-parse","HEAD");old_blob=git("rev-parse",base+":"+gate.METADATA_PATH)
            git("checkout","-b","head")
            for file in gate.ROLLOUT_FILES:
                p=d/file;p.parent.mkdir(parents=True,exist_ok=True);p.write_text("synthetic rollout path\n")
            metadata.write_bytes(expected)
            git("add",".");git("commit","-m","exact six adds and one classifier")
            head=git("rev-parse","HEAD");new_blob=git("rev-parse",head+":"+gate.METADATA_PATH)
            git("checkout","main");git("merge","--no-ff","head","-m","merge")
            merge=git("rev-parse","HEAD")
            # Substitute only fixture-specific Git object IDs. Actual path rules and exact classifier bytes are unchanged.
            with patch.multiple(gate,ROLLOUT_BASE=base,FIRST_METADATA_BASE_BLOB=old_blob,M14_REVIEWED_METADATA_BLOB=new_blob):
                self.assertEqual(gate.identity(d,base,head,merge),base)
                gate.verify_first_rollout(d,base,merge)
                self.assertEqual(set(gate.names(d,base,merge,"A")),gate.ROLLOUT_FILES)
                self.assertEqual(gate.names(d,base,merge,"M"),[gate.METADATA_PATH])
                (d/"extra.txt").write_text("not authorized");git("add",".");git("commit","-m","extra changed path")
                with self.assertRaises(ValueError):gate.verify_first_rollout(d,base,git("rev-parse","HEAD"))
                git("reset","--hard",merge)
                metadata.write_bytes(metadata.read_bytes()+b"\n");git("add",".");git("commit","-m","extra metadata bytes")
                with self.assertRaises(ValueError):gate.verify_first_rollout(d,base,git("rev-parse","HEAD"))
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
    HC_SHARED=("HcPlatform","HcKind","HcOwner","HcProjection","HcLedger","HcWeight","HcSleep","HcSteps")
    HC_CORE=("HcAuthority","HcProvider","HcPermissionState","HcPermission","HcSnapshot","SyntheticHcProvider",
             "PageFeed","WeightFeed","SleepFeed","StepsFeed","HcFixturePagesKt","HcFixtureWeightKt","HcFixtureSleepKt","HcFixtureStepsKt")
    HC_TESTS=("HcAuthorityTest","HcWeightTest","HcSleepTest","HcStepsTest","HcCurrentFactTest","HcCurrentNativeLedgerTest",
              "HcFactFenceTest","HcSdkColdFixtureGateTest","HcEmulatorTest","HcPlatformLedgerTest")
    def marker(self,n):
        return ("L"+(n if "/" in n else "org/healthdesk/preview/"+n)+";").encode()
    def make_dex(self,defined,referenced=()):
        # A synthetic bounded DEX class/string table, not an Android-loadable APK.
        classes=sorted(set(self.marker(n) for n in defined))
        strings=sorted(set(classes)|set(self.marker(n) for n in referenced))
        st=112
        ty=st+4*len(strings)
        cd=ty+4*len(strings)
        data_off=cd+32*len(classes)
        data=bytearray()
        offsets=[]
        for value in strings:
            self.assertLess(len(value),128)
            offsets.append(data_off+len(data))
            data.extend(bytes([len(value)])+value+b"\0")
        header=bytearray(112)
        header[:8]=b"dex\n039\0"
        struct.pack_into("<III",header,32,data_off+len(data),112,0x12345678)
        struct.pack_into("<IIII",header,56,len(strings),st if strings else 0,len(strings),ty if strings else 0)
        struct.pack_into("<II",header,96,len(classes),cd if classes else 0)
        struct.pack_into("<II",header,104,len(data),data_off if data else 0)
        return (bytes(header)+b"".join(struct.pack("<I",x) for x in offsets)
            +b"".join(struct.pack("<I",i) for i in range(len(strings)))
            +b"".join(struct.pack("<8I",strings.index(c),1,0xffffffff,0,0xffffffff,0,0,0) for c in classes)
            +data)
    def fake_hc_apk_check(self,defined,referenced=(),second=(),test=True):
        import android_ci_build as build
        pkg="org.healthdesk.preview.m5hc"+(".test" if test else "")
        with tempfile.TemporaryDirectory() as tmp:
            apk=pathlib.Path(tmp)/"fixture.apk"
            with zipfile.ZipFile(apk,"w") as z:
                dex=self.make_dex(defined,referenced)
                if not test:
                    # For the raw marker check, bind a SDK class reference in the same valid-sized table.
                    dex=self.make_dex(defined,(*referenced,"androidx/health/connect/client/HealthConnectClient"))
                z.writestr("classes.dex",dex)
                if second:z.writestr("classes2.dex",self.make_dex(second))
                if not test:
                    for abi,machine in (("arm64-v8a",183),("x86_64",62)):
                        for lib in ("libsqlcipher.so","libsodium.so","libjnidispatch.so"):
                            z.writestr(f"lib/{abi}/{lib}",self.make_elf(machine))
            manifest= ('A: android:targetPackage(0x1234)="org.healthdesk.preview.m5hc"\nandroidx.test.runner.AndroidJUnitRunner' if test else
                "android:allowBackup(0x01)=(type 0x12)0x0\nandroid:usesCleartextTraffic(0x02)=(type 0x12)0x0\nSTART_VIEW_PERMISSION_USAGE ViewPermissionUsageActivity HcPrivacyActivity")
            def command(argv,**kwargs):
                tool=pathlib.Path(argv[0]).name
                if tool=="aapt" and argv[2]=="permissions":
                    permissions=[] if test else sorted(build.app_permissions(pkg,"m5-hc"))
                    return "package: "+pkg+"\n"+"\n".join("uses-permission: name='"+v+"'" for v in permissions)
                if tool=="aapt" and argv[2]=="badging":
                    return f"package: name='{pkg}' versionCode='3' versionName='0.3-m2'\nsdkVersion:'36'\ntargetSdkVersion:'36'\nlaunchable-activity: name='org.healthdesk.preview.MainActivity'\n"
                if tool=="aapt" and argv[2]=="xmltree":return manifest
                if tool=="apksigner":return "Signer #1 certificate SHA-256 digest: "+"a"*64+"\nVerified using v2 scheme (APK Signature Scheme v2): true\n"
                if tool=="zipalign":return ""
                self.fail("unexpected SDK invocation")
            with patch.object(build.subprocess,"check_output",side_effect=command):
                return build.inspect_apk(pathlib.Path(tmp),apk,"m5-hc",test)
    def test_hc_app_accepts_shared_without_synthetic_authority(self):
        import android_ci_build as build
        shared=b" ".join(self.marker(n) for n in self.HC_SHARED)+b" androidx/health/connect/client fixture.aggregate\x0dcollectSource\x00"
        build.dex_guard(shared,"m5-hc")
    def test_hc_app_old_authority_marker_is_now_a_leak(self):
        import android_ci_build as build
        old=b" ".join(self.marker(n) for n in (*self.HC_SHARED,"HcAuthority"))+b" androidx/health/connect/client"
        with self.assertRaises(ValueError):build.dex_guard(old,"m5-hc")
    def test_hc_app_rejects_each_fixture_and_nested_reference(self):
        import android_ci_build as build
        shared=b" ".join(self.marker(n) for n in self.HC_SHARED)+b" androidx/health/connect/client"
        for name in (*self.HC_CORE,"HcLabController","HcLabEntryKt","HcScenario","HcPagesKt","HcWeightKt","HcSleepKt","HcStepsKt"):
            for bad in (self.marker(name),self.marker(name+"$Fixture")):
                with self.subTest(name=name,bad=bad),self.assertRaises(ValueError):build.dex_guard(shared+bad,"m5-hc")
        for name in ("syntheticWeightFeed","syntheticSleepFeed","syntheticStepsFeed"):
            raw=name.encode()
            with self.subTest(name=name),self.assertRaises(ValueError):build.dex_guard(shared+bytes([len(raw)])+raw+b"\0","m5-hc")
    def test_hc_app_missing_shared_markers_rejected(self):
        import android_ci_build as build
        for missing in self.HC_SHARED:
            raw=b" ".join(self.marker(n) for n in self.HC_SHARED if n!=missing)+b" androidx/health/connect/client"
            with self.subTest(missing=missing),self.assertRaises(ValueError):build.dex_guard(raw,"m5-hc")
    def test_hc_test_apk_requires_definitions_not_references(self):
        all_defs=(*self.HC_CORE,*self.HC_TESTS)
        # The old guard accepts only a raw HcSdkColdFixtureGateTest descriptor.
        with self.assertRaises(ValueError):self.fake_hc_apk_check(("HcSdkColdFixtureGateTest",),all_defs)
        for missing in all_defs:
            with self.subTest(missing=missing),self.assertRaises(ValueError):
                self.fake_hc_apk_check(tuple(n for n in all_defs if n!=missing),(missing,*self.HC_SHARED))
        # Shared DTOs may be referenced from tests, never defined a second time.
        self.fake_hc_apk_check(self.HC_CORE,self.HC_SHARED,second=self.HC_TESTS)
        with self.assertRaises(ValueError):self.fake_hc_apk_check((*all_defs,"HcKind"))
    def test_hc_dex_class_definition_table_rejects_malformed_data(self):
        import android_ci_build as build
        valid=self.make_dex(("HcKind",),("SyntheticHcProvider",))
        self.assertEqual(build.dex_class_defs(valid),{self.marker("HcKind")})
        def replaced(offset,value):
            result=bytearray(valid)
            struct.pack_into("<I",result,offset,value)
            return bytes(result)
        class_off=struct.unpack_from("<I",valid,100)[0]
        string_off=struct.unpack_from("<I",valid,60)[0]
        bad=(b"",valid[:-1],b"dex\n041\0"+valid[8:],replaced(32,len(valid)+1),replaced(36,120),
             replaced(40,0x78563412),replaced(60,len(valid)),replaced(class_off,0xffffffff),
             replaced(string_off,len(valid)))
        for data in bad:
            with self.subTest(data_size=len(data)),self.assertRaises(ValueError):build.dex_class_defs(data)
    def test_hc_test_apk_rejects_duplicate_definition_across_dex(self):
        with self.assertRaises(ValueError):
            self.fake_hc_apk_check((*self.HC_CORE,*self.HC_TESTS),second=("HcAuthorityTest",))
    def test_hc_app_requires_shared_class_definitions(self):
        self.fake_hc_apk_check(self.HC_SHARED,test=False)
        with self.assertRaises(ValueError):self.fake_hc_apk_check((),self.HC_SHARED,test=False)
    def test_other_seven_modes_keep_existing_positive_and_negative_markers(self):
        import android_ci_build as build
        for mode in MODES567:
            if mode=="m5-hc":continue
            parts=[]
            if mode=="m4":parts.append(b"LabChannel;")
            if mode=="m5-synthetic" or mode.startswith("m5-readiness"):
                parts.extend(self.marker(n) for n in ("HcAuthority","SyntheticHcProvider"))
            if mode.startswith("m5-readiness"):
                parts.extend([self.marker("ReadinessActivity"),b"Landroid/health/connect/HealthConnectManager;"])
            if mode=="m6":parts.extend([self.marker("CareController"),b"Lorg/healthdesk/care/CareJournal;"])
            if mode=="m7":parts.extend([self.marker("M7NativeController"),b"Lorg/healthdesk/ble/NativeFixtureSession;"])
            raw=b" ".join(parts)+b" ordinary"
            with self.subTest(mode=mode):
                build.dex_guard(raw,mode)
                for forbidden in (self.marker("HcPlatform"),b"androidx/health/connect/client",b"Lorg/healthdesk/ble/AttemptDriver;"):
                    with self.assertRaises(ValueError):build.dex_guard(raw+forbidden,mode)
                if mode=="m5-synthetic" or mode.startswith("m5-readiness"):
                    with self.assertRaises(ValueError):build.dex_guard(raw.replace(self.marker("SyntheticHcProvider"),b""),mode)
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
    def test_verification_diagnostics_keeps_strict_and_no_write(self):
        import android_ci_build as build
        runner=build.Runner.__new__(build.Runner);runner.android=ROOT
        runner.run=lambda label,args,cwd,negative_reason:args
        args=runner.gradle("fixture",[":contract:test"],offline=True)
        self.assertEqual(args[args.index("--dependency-verification")+1],"strict")
        self.assertIn("--offline",args)
        self.assertNotIn("--write-verification-metadata",args)
        self.assertEqual(build.VERIFICATION_DIAGNOSTICS,b"org.gradle.dependency.verification.console=verbose\n")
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
