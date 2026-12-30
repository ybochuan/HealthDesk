"""Source and scope checks only. Run from repository root."""
from pathlib import Path
import re
import runpy
import subprocess
import xml.etree.ElementTree as ET

base="83333d71a1826aa2aafb276633886b7d0fee51c0"
fixture="aaa089d9536dba0569074384da2a2eca330abb49"
here=Path(__file__).parent
lab=Path("mobile/android/app/src/m6Lab")
src=lab/"kotlin/org/healthdesk/preview"
def git(*args):
    return subprocess.check_output(["git",*map(str,args)])

for name in ["source-lock.tsv","oracle.mjs","timeline.tsv","fields.tsv"]:
    assert (here/name).read_bytes()==git("show",fixture+":docs/quality/m6-d1a-contract/"+name)
locks=(here/"source-lock.tsv").read_text().splitlines()
assert len(locks)==16
for line in locks:
    ref,path,blob=line.split("\t")
    if path.startswith("docs/"):
        assert git("rev-parse",ref+":"+path).decode().strip()==blob
    else:
        assert git("hash-object",path).decode().strip()==blob,path

adapter=runpy.run_path(str(here/"hooks.py"))
for name in adapter["hooks"]:
    path=src/name
    assert adapter["before_episodes"](path)==git("show",base+":"+str(path)),name
assert sum(map(len,adapter["hooks"].values()))==7
existing=set(git("ls-tree","-r","--name-only",base,"mobile/android").decode().splitlines())
changed=set(git("diff","--name-only",base,"--","mobile/android").decode().splitlines())
changed -= runpy.run_path("docs/quality/06c2b-a-local/paths.py")["files"]
assert changed & existing == {str(src/name) for name in adapter["hooks"]}
assert not git("diff","--name-only",base,"--","p1",".github","docs/quality/06b1-f1-local")
ui=(src/"MeasurementUi.kt").read_text()+(src/"EpisodePanel.kt").read_text()
keys=set(re.findall(r"R\.string\.(d1_\w+)",ui))
assert keys
for locale in ("values","values-zh"):
    strings=ET.parse(lab/"res"/locale/"episode.xml").findall("string")
    assert len(strings)==len(keys) and {i.attrib["name"] for i in strings if i.text}==keys
repo=(src/"EpisodeRepository.kt").read_text()
assert "lease.commit { member.measurements.episodes.change(edit,lease::live) }" in repo
assert "room.runInTransaction" in repo and repo.count("checkAccess(live)")==2
assert re.findall(r"CREATE TABLE IF NOT EXISTS (\w+)",repo)==["m6_episodes_event"]
for directory in [src,Path("mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care")]:
    for file in directory.glob("Episode*.kt"):
        assert not re.search(r"MealRepository|CareStore|m6_care|m6_meals|LifeRepository|LifeBook|LifeChange|m6_life|m6_water|measurements\.life|CardId|CareLink|Notification|https?://",file.read_text()),file
print(f"D1a source checks OK. 7 hooks, 9 desktop locks, 6 mobile locks, C2 types, {len(keys)} strings x 2")
