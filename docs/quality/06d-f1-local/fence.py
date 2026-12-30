"""Source and scope checks only. Run from repository root."""
from pathlib import Path
import re
import runpy
import subprocess
import xml.etree.ElementTree as ET

base="08b6894e55a63d160da22242d891ed9b7ec8fd08"
fixture="5f62825f308294e601897238c7b5599d8932f79e"
here=Path(__file__).parent
lab=Path("mobile/android/app/src/m6Lab")
src=lab/"kotlin/org/healthdesk/preview"
def git(*args):
    return subprocess.check_output(["git",*map(str,args)])

for name in ["source-lock.tsv","oracle.mjs","timeline.tsv","rows.tsv"]:
    assert (here/name).read_bytes()==git("show",fixture+":docs/quality/m6-d0-contract/"+name)
locks=(here/"source-lock.tsv").read_text().splitlines()
assert len(locks)==12
for line in locks:
    ref,path,blob=line.split("\t")
    if path.startswith("docs/"):
        assert git("rev-parse",ref+":"+path).decode().strip()==blob
    else:
        assert git("hash-object",path).decode().strip()==blob,path

adapter=runpy.run_path(str(here/"hooks.py"))
for name in adapter["hooks"]:
    path=src/name
    assert adapter["before_reports"](path)==git("show",base+":"+str(path)),name
assert sum(map(len,adapter["hooks"].values()))==7
existing=set(git("ls-tree","-r","--name-only",base,"mobile/android").decode().splitlines())
changed=set(git("diff","--name-only",base,"--","mobile/android").decode().splitlines())
changed -= runpy.run_path("docs/quality/06c2b-a-local/paths.py")["files"]
assert changed & existing == {str(src/name) for name in adapter["hooks"]}
assert not git("diff","--name-only",base,"--","p1",".github","docs/quality/06b1-f1-local")
ui=(src/"MeasurementUi.kt").read_text()+(src/"ReportPanel.kt").read_text()
keys=set(re.findall(r"R\.string\.(d0_\w+)",ui))
assert keys
for locale in ("values","values-zh"):
    strings=ET.parse(lab/"res"/locale/"report.xml").findall("string")
    assert len(strings)==len(keys) and {i.attrib["name"] for i in strings if i.text}==keys
repo=(src/"ReportSession.kt").read_text()
assert "lease.commit { member.measurements.reports.change(edit,lease::live) }" in repo
assert repo.count("checkAccess(live)")==4 and repo.count("@Synchronized")==2
assert "room.members().read().spaceId!=space" in repo
assert "ReportBook.sample(space,newId(),source" in repo
for directory in [src,Path("mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care")]:
    for file in directory.glob("Report*.kt"):
        assert not re.search(r"CREATE TABLE|execSQL|writableDatabase|\.query\(|\.insert\(|java.io|android.net|contentResolver|android.provider|permission\.|Camera|MediaStore|Intent\(|Outbox|Notification|https?://|CareLink|CardId|Calendar|\.measurements\.(?!reports\.)",file.read_text()),file
allow={str(src/("Report"+suffix+".kt")) for suffix in ("Session","Panel","State")}
allow.update(str(lab/"res"/locale/"report.xml") for locale in ("values","values-zh"))
allow.add(str(src/"M6ReportNativeTest.kt").replace("/m6Lab/","/m6Test/"))
allow.update("mobile/android/m6CareLab/src/"+name for name in (
    "main/kotlin/org/healthdesk/care/ReportRules.kt","test/kotlin/org/healthdesk/care/ReportContractTest.kt"))
allow.update(runpy.run_path("docs/quality/06d1b-a-local/hooks.py")["added_paths"](src,lab))
assert changed-existing==allow,(changed-existing)^allow
print(f"D0 source checks OK. 7 hooks, 10 desktop locks, Android metadata, C2 types, {len(keys)} strings x 2")
