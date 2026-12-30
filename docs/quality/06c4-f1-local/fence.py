"""Static frozen-source checks only. Run from repository root."""
from pathlib import Path
import runpy
before_meals=runpy.run_path("docs/quality/06c3-f1-local/hooks.py")["before_meals"]
from xml.etree import ElementTree as ET
import re
import subprocess

base="4013510d5e5f945086f7665661f8bc5551af9a7f"
lab=Path("mobile/android/app/src/m6Lab")
src=lab/"kotlin/org/healthdesk/preview"

def git(*args):
    return subprocess.check_output(["git",*map(str,args)]).decode().strip()

# After reviewing the seven individual additions, lock the complete shared files.
for name,blob in {
    "ManualMeasurements":"20de46933aed2017367840c011cbec842c4f29bd",
    "ManualState":"65f730525cef3a7ffa7b48223ca534b30df2a32a",
    "MeasurementUi":"7b0e9c113593475803fcd817ef8a477d0a36bb57"
}.items():
    data=before_meals(src/(name+".kt"))
    assert subprocess.check_output(["git","hash-object","--stdin"],input=data).decode().strip()==blob,name

assert not git("diff","--name-only",base,"--","p1","mobile/android/app/build.gradle",
               "mobile/android/settings.gradle","mobile/android/app/src/main","mobile/android/app/src/noM6",
               "mobile/android/contract","docs/quality/06b1-f1-local",".github")
clinical=runpy.run_path("docs/quality/06c2b-a-local/paths.py")["files"]
for file in git("diff","--name-only","82bbc8e7229e8d1dbb9c54568364e2d34082f494",base,"--","mobile/android").splitlines():
    if Path(file).name not in {"ManualState.kt","MeasurementUi.kt","ManualMeasurements.kt"}:
        actual=git("rev-parse","063291c0cab88c4a3dd41f130a1e2e70e184389f:"+file) if file in clinical else git("hash-object",file)
        assert actual==git("rev-parse",base+":"+file),file

ui=(src/"LifePanel.kt").read_text()+(src/"MeasurementUi.kt").read_text()
keys=set(re.findall(r"R\.string\.(c4_\w+)",ui))
assert keys and "if(date==null) HdButton(stringResource(R.string.c4_title)" in ui
for locale in ("values","values-zh"):
    strings=ET.parse(lab/"res"/locale/"life.xml").findall("string")
    assert len(strings)==len(keys) and {i.attrib["name"] for i in strings if i.text}==keys
repo=(src/"LifeRepository.kt").read_text()
assert "lease.commit { member.measurements.life.change(edit,lease::live) }" in repo
assert repo.count("checkAccess(live)")==2 and "room.runInTransaction" in repo
assert re.findall(r"CREATE TABLE IF NOT EXISTS (\w+)",repo)==["m6_life_event"]
assert not any("m6_water" in p.read_text() for p in src.glob("*.kt"))
assert "m6_life_event" not in Path("mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberStore.kt").read_text()
print(f"Static C4 gates OK. 3 shared files, prior Android sources, 1 life table, {len(keys)} strings x 2")
