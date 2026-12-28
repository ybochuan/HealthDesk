"""Source ownership negative controls; the real APK DEX guard remains mandatory."""
from pathlib import Path
import re
import unittest

APP=Path(__file__).resolve().parents[1]/"mobile/android/app"
PKG="kotlin/org/healthdesk/preview"
FIXTURE=("HcAuthority","HcProvider","HcPermissionState","HcPermission","HcSnapshot","SyntheticHcProvider",
         "PageFeed","WeightFeed","SleepFeed","StepsFeed","syntheticWeightFeed","syntheticSleepFeed","syntheticStepsFeed","collectSource")
UI=("HcLabController","HcLabEntryKt","HcScenario")

def lane(name):return APP/"src"/name/PKG

def text(name):
    return "\n".join(p.read_text(encoding="utf-8") for p in sorted(lane(name).glob("*.kt")))

class HcFixtureSourceIsolation(unittest.TestCase):
    def test_only_fixture_source_directory_debug_or_test_selected(self):
        gradle=(APP/"build.gradle").read_text(encoding="utf-8")
        debug="sourceSets.debug.java.srcDir 'src/m5Fixture/kotlin'"
        instrumentation="sourceSets.androidTest.java.srcDir 'src/m5Fixture/kotlin'"
        self.assertEqual(gradle.count("src/m5Fixture/kotlin"),2)
        synthetic=gradle.split("if (m5Lab || m5Readiness) {",1)[1].split("    if (m5Readiness) {",1)[0]
        hc=gradle.split("    if (m5Hc) {",1)[1].split("    if (!m5Lab",1)[0]
        self.assertIn(debug,synthetic);self.assertNotIn(instrumentation,synthetic)
        self.assertIn(instrumentation,hc);self.assertNotIn(debug,hc)
        self.assertNotIn("src/m5Synthetic/kotlin",hc)
        self.assertIn("sourceSets.debug.java.srcDir 'src/m5Lab/kotlin'",hc)
        self.assertIn("sourceSets.androidTest.java.srcDir 'src/m5Test/kotlin'",hc)
        self.assertIn("sourceSets.androidTest.java.srcDir 'src/m5HcTest/kotlin'",hc)

    def test_real_app_common_sources_do_not_reference_fixture_classes(self):
        for name in FIXTURE+UI:
            with self.subTest(marker=name):
                for source in ("m5Lab","m5Hc"):
                    self.assertIsNone(re.search(r"\b"+name+r"\b",text(source)),source)
        self.assertIn("internal class HcPlatform",text("m5Hc"))
        self.assertIn("HealthConnectClient",text("m5Hc"))
        for actual in ("HcOwner","HcKind","HcProjection","HcLedger","HcWeight","HcSleep","HcSteps"):
            self.assertRegex(text("m5Lab"),r"\b"+actual+r"\b")

    def test_single_fixture_and_four_original_native_test_consumers(self):
        fixture=text("m5Fixture")
        for name in FIXTURE:
            match=re.compile(r"\b(?:class|interface|fun)\s+(?:<[^>]+>\s+)?"+name+r"\b")
            self.assertEqual(len(match.findall(fixture)),1,name)
            for source in ("m5Lab","m5Hc","m5Synthetic","m5Test","m5HcTest"):
                self.assertFalse(match.search(text(source)),(source,name))
        self.assertFalse(re.search(r"\bHcLabController\b",fixture))
        self.assertTrue((lane("m5Synthetic")/"HcLabController.kt").is_file())
        self.assertFalse((lane("m5Lab")/"HcLabController.kt").exists())
        for name in ("HcAuthorityTest","HcWeightTest","HcSleepTest","HcStepsTest"):
            original=lane("m5Test")/(name+".kt")
            self.assertTrue(original.is_file())
            self.assertIn("SyntheticHcProvider",original.read_text(encoding="utf-8"))
        self.assertIn('ctx.packageName=="org.healthdesk.preview.m5"',(lane("m5Synthetic")/"HcLabController.kt").read_text())

    def test_original_concrete_authority_fence_stays_test_only(self):
        auth=(lane("m5Fixture")/"HcFixtureAuthority.kt").read_text(encoding="utf-8")
        pages=(lane("m5Fixture")/"HcFixturePages.kt").read_text(encoding="utf-8")
        self.assertIn('val local=provider as? SyntheticHcProvider ?: refuse("internal.unavailable")',auth)
        self.assertIn('return local.fence(p) { block { verify();local.fence(p) {} } }',auth)
        self.assertIn('device!=p.device || permissions[p.kind]!=HcPermission(HcPermissionState.GRANTED,p.generation,p.firstGranted)',auth)
        self.assertIn('if(closed || actor!=owner || !live()) refuse("session.locked")',auth)
        self.assertIn('if(grants[permit.kind]!==permit) refuse("session.locked")',auth)
        self.assertLess(pages.index("lease.commit {"),pages.index("auth.publishSource(owner,permit,feed.kind)"))
        self.assertLess(pages.index("auth.publishSource(owner,permit,feed.kind)"),pages.index("store.write(source,saved,next"))

if __name__=="__main__": unittest.main()
