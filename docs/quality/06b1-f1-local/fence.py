"""Static source checks only. Run from repository root."""
from pathlib import Path
import re
import subprocess
import xml.etree.ElementTree as ET

base = "82bbc8e7229e8d1dbb9c54568364e2d34082f494"
root = Path("mobile/android")
app = root / "app"
lab = app / "src/m6Lab"
src = lab / "kotlin/org/healthdesk/preview"
for path in [root/"settings.gradle", app/"build.gradle", app/"src/main", app/"src/noM6", root/"contract"]:
    subprocess.run(["git", "diff", "--exit-code", "--quiet", base, "--", str(path)], check=True)
build = (app/"build.gradle").read_text()
assert "def m6Lab = providers.gradleProperty('m6Lab').orNull == 'true'" in build
assert "if (m6Lab) {" in build and "sourceSets.debug.java.srcDir 'src/m6Lab/kotlin'" in build
assert "sourceSets.androidTest.java.srcDir 'src/m6Test/kotlin'" in build
assert "withBuildType('release')) { it.enable = false }" in build
assert "if (appExperiments > 1)" in build
ui = "".join((src/name).read_text() for name in ["MeasurementUi.kt","MedicationPanel.kt","MedicationState.kt"])
keys = set(re.findall(r'R\.string\.(b1_\w+)', ui))
assert keys
for locale in ["values","values-zh"]:
    entries = ET.parse(lab/"res"/locale/"medication.xml").findall("string")
    assert len(entries)==len(keys) and {e.attrib["name"] for e in entries if e.text}==keys
store = (src/"CareStore.kt").read_text()
assert "rules { before.appendForLocalWrite(event) }" in store
assert "lease.commit { m.measurements.care.change(request,lease::live) }" in store
assert "MedicationWorkspace(m.measurements.care.read(lease::live).book)" in store
print(f"Static M6 gates, unchanged main/noM6/contract/build, {len(keys)} strings x 2, controller/store wiring OK")
