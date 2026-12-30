"""Allow the exact oral delta in historical checks. Any unreviewed byte fails closed."""
from pathlib import Path
import subprocess

base="063291c0cab88c4a3dd41f130a1e2e70e184389f"
lab=Path("mobile/android/app/src/m6Lab")
src=lab/"kotlin/org/healthdesk/preview"
core=Path("mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care")
existing={src/"OralPanel.kt",src/"OralState.kt",core/"OralRules.kt",core/"OralEvent.kt",
          lab/"res/values/oral.xml",lab/"res/values-zh/oral.xml",
          Path(str(src).replace("/m6Lab/","/m6Test/"))/"M6OralNativeTest.kt"}
test=Path(str(core).replace("/main/","/test/"))/"OralClinicalTest.kt"
files={str(path) for path in existing|{test}}
locks=Path(__file__).with_name("clinical-lock.tsv").read_text().splitlines()
assert len(locks)==8 and {line.split("\t")[1] for line in locks}==files
for line in locks:
    blob,path=line.split("\t")
    assert subprocess.check_output(["git","hash-object",path]).decode().strip()==blob,path
