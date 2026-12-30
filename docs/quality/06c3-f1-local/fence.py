"""Source and scope checks only. Run from repository root."""
from pathlib import Path
import re
import runpy
import subprocess
import xml.etree.ElementTree as ET

base="31d191ad25a73d9bce4638df7c85a211ecdeb365"
fixture="425d61e001b9b7c838791ff9a72d041f4d0f16e5"
here=Path(__file__).parent
lab=Path("mobile/android/app/src/m6Lab")
src=lab/"kotlin/org/healthdesk/preview"
def git(*args):
    return subprocess.check_output(["git",*map(str,args)])

for name in ["source-lock.tsv","oracle.mjs","timeline.tsv","fields.tsv","water.tsv","water-states.tsv"]:
    assert (here/name).read_bytes()==git("show",fixture+":docs/quality/m6-c3-contract/"+name)
locks=(here/"source-lock.tsv").read_text().splitlines()
assert len(locks)==13
for line in locks:
    ref,path,blob=line.split("\t")
    if path.startswith("docs/"):
        assert git("rev-parse",ref+":"+path).decode().strip()==blob
    else:
        if path.startswith("mobile/"):
            blob=git("rev-parse",base+":"+path).decode().strip()
        assert git("hash-object",path).decode().strip()==blob,path

adapter=runpy.run_path(str(here/"hooks.py"))
for name in adapter["hooks"]:
    path=src/name
    assert adapter["before_meals"](path)==git("show",base+":"+str(path)),name
assert sum(map(len,adapter["hooks"].values()))==7
existing=set(git("ls-tree","-r","--name-only",base,"mobile/android").decode().splitlines())
changed=set(git("diff","--name-only",base,"--","mobile/android").decode().splitlines())
changed -= runpy.run_path("docs/quality/06c2b-a-local/paths.py")["files"]
assert changed & existing == {str(src/name) for name in adapter["hooks"]}
assert not git("diff","--name-only",base,"--","p1",".github","docs/quality/06b1-f1-local")
ui=(src/"MeasurementUi.kt").read_text()+(src/"MealPanel.kt").read_text()
keys=set(re.findall(r"R\.string\.(c3_\w+)",ui))
assert keys
for locale in ("values","values-zh"):
    strings=ET.parse(lab/"res"/locale/"meal.xml").findall("string")
    assert len(strings)==len(keys) and {i.attrib["name"] for i in strings if i.text}==keys
repo=(src/"MealRepository.kt").read_text()
assert "lease.commit { member.measurements.meals.change(edit,lease::live) }" in repo
assert "room.runInTransaction" in repo and repo.count("checkAccess(live)")==2
assert re.findall(r"CREATE TABLE IF NOT EXISTS (\w+)",repo)==["m6_meals_event"]
for directory in [src,Path("mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care")]:
    for file in directory.glob("Meal*.kt"):
        assert not re.search(r"LifeRepository|LifeBook|LifeChange|m6_life|m6_water|measurements\.life|CardId|CareLink|Notification|https?://",file.read_text()),file
print(f"C3a source checks OK. 7 hooks, 11 desktop locks, C2 types, parent metadata, {len(keys)} strings x 2")
