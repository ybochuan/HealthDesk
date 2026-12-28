"""Offline, detached contract verification only. Does not build an APK or access an Android device."""
import argparse
import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
from xml.etree import ElementTree as ET

HERE = Path(__file__).resolve().parent
DEPS = (
    "annotations-13.0.jar", "hamcrest-core-1.3.jar", "junit-4.13.2.jar",
    "kotlin-compiler-embeddable-2.0.21.jar", "kotlin-daemon-embeddable-2.0.21.jar",
    "kotlin-reflect-1.6.10.jar", "kotlin-script-runtime-2.0.21.jar", "kotlin-stdlib-2.0.21.jar",
    "kotlinx-coroutines-core-jvm-1.6.4.jar", "trove4j-1.0.20200330.jar",
)
def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--deps", type=Path, required=True)
    ap.add_argument("--android-jar", type=Path, required=True, help="AOSP API 36 public stub, pinned below")
    a = ap.parse_args()
    android = HERE.parent
    meta = ET.parse(android / "gradle/verification-metadata.xml")
    libs = [(a.deps / name).resolve() for name in DEPS]
    for f in libs:
        allowed = {d.get("value") for e in meta.iterfind(".//{*}artifact[@name='%s']" % f.name)
                   for d in e.findall("{*}sha256")}
        if sha(f) not in allowed:
            raise SystemExit("Frozen dependency checksum mismatch: " + f.name)
    if sha(a.android_jar) != "738e68485655e955b2703adfdd838f27b62a2f5fc4f95b2ad1be82ca3d7a9f46":
        raise SystemExit("Unexpected SDK stub (see candidate note)")
    cp = os.pathsep.join(map(str, libs))
    compiler = ["java", "-cp", cp, "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler",
                "-no-stdlib", "-no-reflect", "-jvm-target", "17"]
    source = android / "m7Lab/src/main/kotlin/org/healthdesk/ble/SigMeasurement.kt"
    core = sorted((HERE / "core").rglob("*.kt"))
    with tempfile.TemporaryDirectory(prefix="hd-m7-contract-") as d:
        jvm = Path(d) / "contract.jar"
        sdk = Path(d) / "sdk-edge.jar"
        ble = android / "m7Lab/src"
        gate = android / "app/src/main/kotlin/org/healthdesk/preview/ExperimentRevocations.kt"
        gate_test = android / "app/src/m7NativeTest/kotlin/org/healthdesk/preview/ExperimentRevocationsTest.kt"
        scope = android / "contract/src/main/kotlin/org/healthdesk/contract/Scope.kt"
        # Fail closed if baseline tests disappear rather than silently reducing coverage.
        original = ["FixtureNativeBridgeTest", "NativeCallbackBindingTest", "NativeFixtureSessionTest",
                    "ProcessBleOwnerTest", "SigMeasurementTest", "SyntheticBleAdapterTest", "SyntheticBleTest"]
        tests = [ble / ("test/kotlin/org/healthdesk/ble/" + n + ".kt") for n in original]
        subprocess.run([*compiler, "-classpath", cp, "-d", jvm, *sorted((ble/"main").rglob("*.kt")),
                        *tests, gate, gate_test, scope, *core,
                        *sorted((HERE/"test").rglob("*.kt"))], check=True)
        subprocess.run(["java", "-cp", str(jvm)+os.pathsep+cp, "org.junit.runner.JUnitCore",
                        *["org.healthdesk.ble." + n for n in original], "org.healthdesk.preview.ExperimentRevocationsTest",
                        "org.healthdesk.ble.GattIngressTest", "org.healthdesk.ble.SubscriptionLifecycleTest",
                        "org.healthdesk.ble.AttemptDriverTest"], check=True)
        subprocess.run([*compiler, "-classpath", str(a.android_jar.resolve())+os.pathsep+cp,
                        "-d", sdk, gate, source, *core, *sorted((HERE/"android").rglob("*.kt")), *sorted((HERE/"sdkTest").rglob("*.kt"))], check=True)
        subprocess.run(["java", "-cp", str(sdk)+os.pathsep+str(a.android_jar.resolve())+os.pathsep+cp,
                        "org.junit.runner.JUnitCore", "org.healthdesk.ble.Api36AdmissionTest"], check=True)
        print("API 36 typed GATT driver and callback compilation passed; no APK or radio test.")

if __name__ == "__main__":
    main()
