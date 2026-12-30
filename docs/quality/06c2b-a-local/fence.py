"""Run at the repo root after staging. No Android execution."""
from pathlib import Path
import runpy
import re
import subprocess
import xml.etree.ElementTree as ET

def git(*args):
    return subprocess.check_output(["git",*map(str,args)])

scope=runpy.run_path(str(Path(__file__).with_name("paths.py")))
base,lab,src,core,files=(scope[k] for k in ("base","lab","src","core","files"))
assert set(git("diff","--name-only",base,"--","mobile/android").decode().splitlines())==files
assert not git("ls-files","--others","--exclude-standard","mobile/android")
assert not git("diff","--name-only",base,"--","p1",".github","docs/quality/06c2-f1-local")
for file in ["p1/core/src/oral.rs","p1/web/src/oral.ts","p1/web/src/OralPage.vue",src/"OralRepository.kt"]:
    assert Path(file).read_bytes()==git("show",base+":"+str(file))
codec=core/"OralEvent.kt"
assert codec.read_bytes().replace(b"care, supplies and clinical records",b"care and supplies only")==git("show",base+":"+str(codec))
for lang in ["values","values-zh"]:
    path=lab/"res"/lang/"oral.xml"
    old=ET.fromstring(git("show",base+":"+str(path)))
    new=ET.parse(path).getroot()
    values={x.attrib["name"]:x.text for x in new}
    assert len(old)==30 and len(new)==len(values)==39
    assert all(values[x.attrib["name"]]==x.text for x in old)
rules=(core/"OralRules.kt").read_text()
assert "val product:String,val detail:String,val note:String)" in rules
assert "kind!=OralKind.PROFILE || teeth.isNotEmpty()" in rules
for path in [core/"OralRules.kt",src/"OralPanel.kt",src/"OralState.kt",src/"OralRepository.kt"]:
    assert not re.search(r"\b(?:lot|visit|plan)\s*:",path.read_text()),path
    for token in ["CareLink","FollowPlan","EncounterRepository","ReportSession","Notification","Calendar","https://"]:
        assert token not in path.read_text(),(path,token)
print("C2b-A: 8 Android files locked, codec behavior and repository unchanged, 30+9 strings x 2")
