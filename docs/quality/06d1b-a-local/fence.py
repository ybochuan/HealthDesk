"""Source and scope checks only. Run from repository root."""
from pathlib import Path
import re
import runpy
import subprocess
import xml.etree.ElementTree as ET

base="ac6b944e65df830f19f5caae585762dec074983c"
here=Path(__file__).parent
lab=Path("mobile/android/app/src/m6Lab")
src=lab/"kotlin/org/healthdesk/preview"
def git(*args):
    return subprocess.check_output(["git",*map(str,args)])

for path in ["p1/core/src/encounter.rs","p1/core/src/follow.rs","p1/web/src/encounter.ts",
             "p1/web/src/follow.ts","p1/web/src/calendar.ts","p1/web/src/EncounterPage.vue"]:
    assert Path(path).read_bytes()==git("show",base+":"+path)
adapter=runpy.run_path(str(here/"hooks.py"))
for name in adapter["hooks"]:
    path=src/name
    assert adapter["before_encounters"](path)==git("show",base+":"+str(path)),name
assert sum(map(len,adapter["hooks"].values()))==7
existing=set(git("ls-tree","-r","--name-only",base,"mobile/android").decode().splitlines())
changed=set(git("diff","--name-only",base,"--","mobile/android").decode().splitlines())
changed -= runpy.run_path("docs/quality/06c2b-a-local/paths.py")["files"]
assert changed & existing == {str(src/name) for name in adapter["hooks"]}
assert not git("diff","--name-only",base,"--","p1",".github","docs/quality/06b1-f1-local")
ui=(src/"MeasurementUi.kt").read_text()+(src/"EncounterPanel.kt").read_text()
keys=set(re.findall(r"R\.string\.(vis_\w+)",ui))
assert keys
for locale in ("values","values-zh"):
    strings=ET.parse(lab/"res"/locale/"encounter.xml").findall("string")
    assert len(strings)==len(keys) and {i.attrib["name"] for i in strings if i.text}==keys
assert changed-existing==adapter["added_paths"](src,lab)
repo=(src/"EncounterRepository.kt").read_text()
assert "lease.commit { member.measurements.encounters.change(edit,lease::live) }" in repo
assert repo.count("checkAccess(live)")==2 and "room.runInTransaction" in repo
assert "room.members().read().spaceId!=space" in repo
assert re.findall(r"CREATE TABLE IF NOT EXISTS (\w+)",repo)==["m6_encounters_event"]
assert "state.follow.show()" in ui
for directory in [src,Path("mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care")]:
    for file in directory.glob("Encounter*.kt"):
        assert not re.search(r"CareLink|CareStore|FollowPlan|LinkKind|\.facts\(|Notification|https?://|CardId|Calendar|\.measurements\.(?!encounters\.)",file.read_text()),file
print(f"D1b-A source checks OK. 7 hooks, 6 desktop sources, {len(keys)} strings x 2, no other Android changes")
