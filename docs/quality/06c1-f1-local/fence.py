"""Source checks only, run at repository root. No Android or permission claims."""
import re
import subprocess
from pathlib import Path
import runpy
before_meals=runpy.run_path("docs/quality/06c3-f1-local/hooks.py")["before_meals"]
from xml.etree import ElementTree as ET

parent = "ce9b52fbdf80c547c2b78d56418fa3ff3486e035"
app = Path("mobile/android/app/src")
lab = app / "m6Lab"
src = lab / "kotlin/org/healthdesk/preview"

def git(*args):
    return subprocess.check_output(["git", *args])

paths = git("diff", "--name-only", parent+"^", parent).decode().splitlines()
assert len(paths) == 16
for path in paths:
    current = Path(path).read_bytes()
    if Path(path).name in {"ManualState.kt", "MeasurementUi.kt"}:
        current = before_meals(Path(path))
        # C2 adds six exact hooks. Keep the original B1 comparison below.
        for hook in (
            b"    val oral=OralState(OralController(gate,epoch))\n",
            b"        if(oral.open) return oral.back()\n",
            b" && !oral.busy", b" || oral.open",
            b"    if(state.oral.open) { OralPanel(state.oral);return }\n",
            b"    if(date==null) HdButton(stringResource(R.string.c2_title),state.ready) { state.oral.show() }\n",
            b"    val life=LifeState(LifeController(gate,epoch))\n",
            b"        if(life.open) return life.back()\n",
            b" && !life.busy", b" || life.open",
            b"    if(state.life.open) { LifePanel(state.life);return }\n",
            b"    if(date==null) HdButton(stringResource(R.string.c4_title),state.ready) { state.life.show() }\n",
        ):
            current = current.replace(hook, b"", 1)
        current = b"".join(line for line in current.splitlines(keepends=True)
                           if b"val cycles=" not in line and b"if(cycles.open)" not in line
                           and b"state.cycles." not in line)
        current = current.replace(b" && !cycles.busy", b"").replace(b" || cycles.open", b"")
    assert current == git("show", parent+":"+path), path

assert not git("diff", "--name-only", parent, "--", str(app/"main"), str(app/"noM6"),
               "mobile/android/app/build.gradle", "mobile/android/settings.gradle", "mobile/android/contract",
               "p1/web/src/calendar.ts", "p1/web/src/cycle.ts", "p1/core/src/member_records.rs")
ui = (src/"MeasurementUi.kt").read_text()
assert 'if(date==null) HdButton(stringResource(R.string.c1_title),state.ready) { state.cycles.show() }' in ui
keys = set(re.findall(r"R\.string\.(c1_\w+)", ui+(src/"CyclePanel.kt").read_text()))
for locale in ("values", "values-zh"):
    strings = ET.parse(lab/"res"/locale/"cycle.xml").findall("string")
    assert len(strings)==len(keys) and {s.attrib["name"] for s in strings if s.text} == keys
repo = (src/"CycleRepository.kt").read_text()
assert "lease.commit { member.measurements.cycles.change(edit,lease::live) }" in repo
assert "room.runInTransaction" in repo and "m6_care_event" not in repo
print(f"B1 parent paths 16/16 after removing cycle hooks; C1 strings {len(keys)} x 2; default sources unchanged")
