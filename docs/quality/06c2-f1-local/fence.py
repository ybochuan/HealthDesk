"""Run at the repo root. Static source comparisons, not APK or runtime evidence."""
from pathlib import Path
import runpy
before_meals=runpy.run_path("docs/quality/06c3-f1-local/hooks.py")["before_meals"]
import re
import subprocess
import xml.etree.ElementTree as ET

parent = "e67782dec15fbee2b0a9a2593545c7a98a3e5440"
candidate = "f90315f0f67c82a8ac425bc1dc3097300a9be8a0"
lab = Path("mobile/android/app/src/m6Lab")
src = lab / "kotlin/org/healthdesk/preview"
here = Path(__file__).parent

def git(*args):
    return subprocess.check_output(["git", *args])

# The earlier contract pinned older Android metadata. Check the current lock
# separately against the exact C1 parent and verify individual jars in check.sh.
locks = (here/"source-lock.tsv").read_text().splitlines()
assert len(locks)==11
for entry in locks:
    _, path, blob = entry.split("\t")
    if path.startswith("mobile/"):
        blob = git("rev-parse", parent+":"+path).decode().strip()
    assert git("hash-object", path).decode().strip()==blob, path
for name in ["source-lock.tsv","fields.tsv","timeline.tsv","oracle.mjs"]:
    assert (here/name).read_bytes()==git("show", candidate+":docs/quality/m6-c2-contract/"+name)

# Reconstruct the expected parent plus exactly the new hooks, including placement.
hooks = {
    "ManualMeasurements.kt": [
        ("    val cycles by lazy { CycleRepository(room,space,slot) }\n", "    val cycles by lazy { CycleRepository(room,space,slot) }\n    val oral by lazy { OralRepository(room,space,slot) }\n")],
    "ManualState.kt": [
        ("    val cycles=CycleState(CycleController(gate,epoch))\n", "    val cycles=CycleState(CycleController(gate,epoch))\n    val oral=OralState(OralController(gate,epoch))\n"),
        (" && !cycles.busy\n"," && !cycles.busy && !oral.busy\n"),
        (" || cycles.open\n"," || cycles.open || oral.open\n"),
        ("        if(cycles.open)", "        if(oral.open) return oral.back()\n        if(cycles.open)")],
    "MeasurementUi.kt": [
        ("    if(state.follow.open)", "    if(state.oral.open) { OralPanel(state.oral);return }\n    if(state.follow.open)"),
        ("    if(date==null) HdButton(stringResource(R.string.c1_title),state.ready) { state.cycles.show() }\n",
         "    if(date==null) HdButton(stringResource(R.string.c1_title),state.ready) { state.cycles.show() }\n"
         "    if(date==null) HdButton(stringResource(R.string.c2_title),state.ready) { state.oral.show() }\n")]
}
# Apply the C4 additions only after reconstructing the original seven C2 hooks.
life_hooks = {
    "ManualMeasurements.kt": [
        ("    val oral by lazy { OralRepository(room,space,slot) }\n",
         "    val oral by lazy { OralRepository(room,space,slot) }\n    val life by lazy { LifeRepository(room,space,slot) }\n")],
    "ManualState.kt": [
        ("    val oral=OralState(OralController(gate,epoch))\n",
         "    val oral=OralState(OralController(gate,epoch))\n    val life=LifeState(LifeController(gate,epoch))\n"),
        (" && !oral.busy\n"," && !oral.busy && !life.busy\n"),
        (" || oral.open\n"," || oral.open || life.open\n"),
        ("        if(oral.open)", "        if(life.open) return life.back()\n        if(oral.open)")],
    "MeasurementUi.kt": [
        ("    if(state.follow.open)", "    if(state.life.open) { LifePanel(state.life);return }\n    if(state.follow.open)"),
        ("    if(date==null) HdButton(stringResource(R.string.c2_title),state.ready) { state.oral.show() }\n",
         "    if(date==null) HdButton(stringResource(R.string.c2_title),state.ready) { state.oral.show() }\n"
         "    if(date==null) HdButton(stringResource(R.string.c4_title),state.ready) { state.life.show() }\n")]
}
for name, replacements in hooks.items():
    path = src/name
    expected = git("show",parent+":"+str(path)).decode()
    for before, after in replacements + life_hooks[name]:
        assert expected.count(before)==1
        expected = expected.replace(before,after)
    assert expected.encode()==before_meals(path), name

assert not git("diff","--name-only",parent,"--","mobile/android/app/src/main","mobile/android/app/src/noM6",
               "mobile/android/app/build.gradle","mobile/android/settings.gradle","mobile/android/contract",
               "p1","docs/quality/06b1-f1-local")
for path in git("diff","--name-only", "ce9b52fbdf80c547c2b78d56418fa3ff3486e035",parent).decode().splitlines():
    if Path(path).name not in hooks and path!="docs/quality/06c1-f1-local/fence.py":
        assert Path(path).read_bytes()==git("show",parent+":"+path),path
ui = (src/"OralPanel.kt").read_text()+(src/"MeasurementUi.kt").read_text()
keys = set(re.findall(r"R\.string\.(c2_\w+)",ui))
for locale in ("values","values-zh"):
    strings = ET.parse(lab/"res"/locale/"oral.xml").findall("string")
    assert len(strings)==len(keys) and {s.attrib["name"] for s in strings if s.text}==keys
repo = (src/"OralRepository.kt").read_text()
assert "lease.commit { member.measurements.oral.change(edit,lease::live) }" in repo
assert "room.runInTransaction" in repo and repo.count("checkAccess(live)")==2
assert "m6_cycle_event" not in repo and "m6_care_event" not in repo
print(f"C2 static source checks OK, 7 exact hooks, 10 desktop locks, parent metadata, {len(keys)} strings x 2")
