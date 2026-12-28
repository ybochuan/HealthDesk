"""One-shot final candidate 05e cold acceptance after public Health Connect UI grants.
No permission grant/revoke command, no AVD creation/reboot, no APK installation,
no Health Connect private storage access, no aggregate retry. Synthetic AVD only.
"""
import argparse
import datetime
import hashlib
import json
import pathlib
import re
import subprocess
import tempfile
import time

APP="org.healthdesk.preview.m5hc"
WRITER="org.healthdesk.synthetic.hc05e"
TEST=APP+".test"
FROZEN_WRITER="3aba131860c46cc6692f8fdf969e79ed03a6a37c8a3812050fecdb37d2346561"
FROZEN_WRITER_SIGNER="f595aaf153f53615b5dcef3e6743902f34326806b3586e6620a4f967b7c7dc59"
FROZEN_WRITER_SOURCE="b7f422619aef3fff37c2aed776514a12c32821ea"
UI_PRE=("writer-permissions","reader-permissions","activity-sources-before")
UI_AFTER=("activity-sources-after","writer-steps-entries","writer-revoked","reader-revoked")
LANES={
    4096: {"name":"HD05eFinal4K","model":"sdk_gphone64_x86_64",
           "image":"system-images;android-36;google_apis;x86_64"},
    16384: {"name":"HD05eFinal16K","model":"sdk_gphone16k_x86_64",
            "image":"system-images;android-36;google_apis_ps16k;x86_64"}
}
def manifest_validate(value):
    keys={"schema","source_commit","source_tree","page_size","image_package","image_revision",
          "writer_source_commit","apk_sha256","signer_sha256"}
    if not isinstance(value,dict) or set(value)!=keys or value["schema"]!="m5hc-final-ui-cold/v1":
        raise ValueError("Invalid artifact manifest schema")
    page=value["page_size"]
    if type(page) is not int or page not in LANES or value["image_package"]!=LANES[page]["image"] or value["image_revision"]!=7:
        raise ValueError("Unrecognized official image or page lane")
    for key in ("source_commit","source_tree","writer_source_commit"):
        if not isinstance(value[key],str) or not re.fullmatch(r"[0-9a-f]{40}",value[key]):
            raise ValueError("Invalid commit or tree")
    for key in ("apk_sha256","signer_sha256"):
        field=value[key]
        if not isinstance(field,dict) or set(field)!={APP,TEST,WRITER} or any(not isinstance(x,str) or not re.fullmatch(r"[0-9a-f]{64}",x) for x in field.values()):
            raise ValueError("Invalid three-package artifact identity")
    if value["signer_sha256"][APP]!=value["signer_sha256"][TEST] or len(set(value["apk_sha256"].values()))!=3:
        raise ValueError("Candidate signer or artifact identity mismatch")
    if page==4096:
        if (value["apk_sha256"][WRITER],value["signer_sha256"][WRITER],value["writer_source_commit"])!=(FROZEN_WRITER,FROZEN_WRITER_SIGNER,FROZEN_WRITER_SOURCE):
            raise ValueError("4KB lane requires original frozen writer")
    elif (value["apk_sha256"][WRITER]==FROZEN_WRITER or value["writer_source_commit"]!=value["source_commit"]):
        raise ValueError("16KB requires rebuilt writer from exact candidate")
    return value
def load_manifest(path,root):
    value=manifest_validate(json.loads(path.read_text(encoding="utf-8-sig")))
    def git(*args):
        return subprocess.check_output(["git","-C", str(root),*args],timeout=20,text=True).strip()
    if git("rev-parse","HEAD")!=value["source_commit"] or git("rev-parse","HEAD^{tree}")!=value["source_tree"]:
        raise ValueError("Artifact/source mismatch")
    if git("status","--porcelain","--untracked-files=no"):
        raise ValueError("Tracked checkout is dirty")
    return value
def expected_props(page):
    lane=LANES[page]
    result={"name":lane["name"],"guest_name":lane["name"],"sdk":"36","hardware":"ranchu","abi":"x86_64",
            "model":lane["model"],"page":str(page),"boot_complete":"1","airplane":"1"}
    if page==16384:result.update({"linker_compat":"false","pm_compat_disabled":"true"})
    return result

def validate_serial(serial):
    m=re.fullmatch(r"emulator-(\d{4})",serial)
    if not m or int(m[1])%2 or not 5554<=int(m[1])<=5598:
        raise ValueError("Dedicated emulator serial only")

def guard_device(serial,props,page):
    validate_serial(serial)
    if any(props.get(k)!=v for k,v in expected_props(page).items()):
        raise ValueError("Unexpected fixture identity/model/page/offline state")
    if not re.fullmatch(r"[0-9a-fA-F]{8}(?:-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}",props.get("boot_id","")):
        raise ValueError("No trustworthy boot ID")
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}",props.get("utc_day","")):
        raise ValueError("No trustworthy UTC date")
    try: datetime.date.fromisoformat(props.get("utc_day",""))
    except ValueError: raise ValueError("No trustworthy UTC date") from None

def verify_same_boot(before,after):
    if before!=after:
        raise ValueError("Fixture identity, offline state, boot or UTC date changed")

def strict_result(rc,text):
    codes=re.findall(r"^INSTRUMENTATION_STATUS_CODE: (-?\d+)\s*$",text,re.M)
    return (rc==0 and codes==["1","0"] and
            len(re.findall(r"^OK \(1 test\)\s*$",text,re.M))==1 and
            re.findall(r"^INSTRUMENTATION_CODE: (-?\d+)\s*$",text,re.M)==["-1"] and
            not re.search(r"FAILURES!!!|INSTRUMENTATION_(?:FAILED|ABORTED)",text))

def strict_writer_guard_result(rc,text):
    return (rc==0 and re.findall(r"^INSTRUMENTATION_RESULT: fixture=(.*)\s*$",text,re.M)==["guard-ok"] and
            re.findall(r"^INSTRUMENTATION_CODE: (-?\d+)\s*$",text,re.M)==["-1"] and
            not re.search(r"FAILURES!!!|INSTRUMENTATION_(?:FAILED|ABORTED)|Process crashed",text))

def diagnostic_result(text):
    # Only presence/provenance, never read or record steps counts here.
    if re.findall(r"^HC05E_DIAG sdk=(\d+) extension=(\d+)\s*$",text,re.M)!=[("36","17")]:
        return "INCONCLUSIVE_FIXTURE"
    lines=re.findall(r"^HC05E_DIAG ago=(\d+) segments=(\d+) defaultMetric=(true|false) defaultSources=(\d+) defaultWriter=(true|false) filteredMetric=(true|false) filteredSources=(\d+) filteredWriter=(true|false)\s*$",text,re.M)
    if len(lines)!=7 or [int(r[0]) for r in lines]!=list(range(7,0,-1)) or [int(r[1]) for r in lines]!=[0,0,0,0,0,1,1]:
        return "INCONCLUSIVE_FIXTURE"
    absent=("false","0","false")*2
    visible=("true","1","true")*2
    if not all(tuple(r[2:])==absent for r in lines[:5]):return "INCONCLUSIVE_FIXTURE"
    if all(tuple(r[2:])==absent for r in lines[5:]):return "RAW_PRESENT_AGGREGATE_ABSENT"
    if all(tuple(r[2:])==visible for r in lines[5:]):return "AGGREGATE_VISIBLE"
    return "INCONCLUSIVE_MIXED"

def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def save_json(path,value):
    with path.open("x",encoding="utf-8") as out: json.dump(value,out,indent=2,sort_keys=True)

class Fixture:
    def __init__(self,adb,serial,evidence,manifest,manifest_sha):
        validate_serial(serial)
        self.base=[str(adb),"-s",serial]
        self.serial=serial
        self.evidence=evidence
        self.manifest=manifest_validate(manifest)
        self.manifest_sha=manifest_sha
        self.frozen=self.manifest["apk_sha256"]

    def adb(self,*args,timeout=25):
        return subprocess.check_output(self.base+list(args),timeout=timeout).decode("utf-8",errors="strict").strip()

    def shell(self,*args):return self.adb("shell",*args)

    def identity(self):
        first=self.adb("emu","avd","name").splitlines()[0]
        props={
            "name":first,"guest_name":self.shell("getprop","ro.boot.qemu.avd_name"),
            "sdk":self.shell("getprop","ro.build.version.sdk"),"hardware":self.shell("getprop","ro.hardware"),
            "abi":self.shell("getprop","ro.product.cpu.abi"),"model":self.shell("getprop","ro.product.model"),
            "page":self.shell("getconf","PAGE_SIZE"),"boot_complete":self.shell("getprop","sys.boot_completed"),
            "airplane":self.shell("settings","get","global","airplane_mode_on"),
            "boot_id":self.shell("cat","/proc/sys/kernel/random/boot_id"),"utc_day":self.shell("date","-u","+%F")}
        if self.manifest["page_size"]==16384:
            props["linker_compat"]=self.shell("getprop","bionic.linker.16kb.app_compat.enabled")
            props["pm_compat_disabled"]=self.shell("getprop","pm.16kb.app_compat.disabled")
        guard_device(self.serial,props,self.manifest["page_size"])
        return props

    def load(self):
        state=json.loads((self.evidence/"preflight.json").read_text(encoding="utf-8"))
        if state["serial"]!=self.serial or state["manifest_sha256"]!=self.manifest_sha or state["artifact_manifest"]!=self.manifest:raise ValueError("Preflight mismatch")
        verify_same_boot(state["identity"],self.identity())
        return state

    def apks(self):
        # Read package paths and installed bytes only; no application database.
        actual=self.shell("pm","list","packages","org.healthdesk").splitlines()
        if set(actual)!={"package:"+name for name in self.frozen}:raise ValueError("Unexpected installed fixture packages")
        with tempfile.TemporaryDirectory() as temp:
            for pkg,expected in self.frozen.items():
                location=self.shell("pm","path",pkg)
                if not re.fullmatch(r"package:/data/app/[A-Za-z0-9_.~=/+-]+/base.apk",location):
                    raise ValueError("Unexpected installed APK path/split")
                path=pathlib.Path(temp)/f"{pkg}.apk"
                self.adb("pull",location.removeprefix("package:"),str(path),timeout=45)
                if sha(path)!=expected:raise ValueError("Frozen APK identity mismatch: "+pkg)
        return dict(self.frozen)

    def marker(self,phase,state):
        # Only the original synthetic test's fixed rendezvous marker, no cache contents.
        path=f"cache/hc05e-{phase}-{state}"
        result=subprocess.run(self.base+["shell","run-as",APP,"ls","-d",path],capture_output=True,text=True,timeout=15)
        if result.returncode==0:
            if result.stdout.strip()!=path:raise RuntimeError("Unexpected marker path")
            return True
        missing=result.stderr+result.stdout
        if result.returncode==1 and "No such file or directory" in missing and "Permission denied" not in missing:return False
        raise RuntimeError("Could not prove fixture rendezvous marker state")

    def preflight(self):
        proof=self.identity()
        self.apks()
        if any(self.marker(phase,flag) for phase in ("initial","delta") for flag in ("ready","done")):
            raise ValueError("Stale rendezvous marker; fresh fixture required")
        self.evidence.mkdir(parents=True,exist_ok=False)
        save_json(self.evidence/"preflight.json",{"serial":self.serial,"identity":proof,
            "manifest_sha256":self.manifest_sha,"artifact_manifest":self.manifest})

    def capture(self,label):
        self.load()
        if label in UI_PRE and (self.evidence/"run-started.json").exists():raise ValueError("Capture pre-seed UI before starting")
        if label in UI_AFTER and not (self.evidence/"run-started.json").exists():raise ValueError("No acceptance attempt")
        shot=subprocess.check_output(self.base+["exec-out","screencap","-p"],timeout=15)
        if not shot.startswith(b"\x89PNG\r\n\x1a\n"):raise ValueError("No PNG")
        file=self.evidence/(label+".png")
        with file.open("xb") as out:out.write(shot)
        print(label,sha(file))

    def seed(self,phase,before):
        verify_same_boot(before,self.identity())
        # Original unmodified, frozen writer instrumentation; finite fixture and no retry.
        if self.marker(phase,"done") or not self.marker(phase,"ready"):raise ValueError("Unexpected writer handshake")
        result=subprocess.run(self.base+["shell","am","instrument","-w","-e","mode",phase,WRITER+"/.Seed"],
                              stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=45)
        (self.evidence/f"seed-{phase}.log").write_text(result.stdout,encoding="utf-8")
        if (result.returncode or f"fixture={phase}-ok" not in result.stdout or
            "INSTRUMENTATION_CODE: -1" not in result.stdout):
            raise RuntimeError("Frozen synthetic writer failed (no retry)")
        self.shell("run-as",APP,"touch",f"cache/hc05e-{phase}-done")

    def guard_only(self):
        """Actual reader/writer app-UID property guard, before any HC grant or seed."""
        if self.manifest["page_size"]!=16384:raise ValueError("New 16KB guard-only lane, not old 4KB writer")
        state=self.load()
        self.apks()
        if (self.evidence/"run-started.json").exists() or any((self.evidence/(n+".png")).exists() for n in UI_PRE):
            raise ValueError("Guard-only is pre-authorization and pre-seed")
        if any(self.marker(phase,flag) for phase in ("initial","delta") for flag in ("ready","done")):
            raise ValueError("Stale marker")
        save_json(self.evidence/"guard-only-started.json",{"identity":state["identity"],"manifest_sha256":self.manifest_sha})
        reader=False;writer=False;hashes={}
        try:
            # The reader test itself validates the ordinary app UID and all three permissions denied.
            rc=subprocess.run(self.base+["shell","am","instrument","-w","-r","-e","class",
                "org.healthdesk.preview.HcSdkColdFixtureGateTest#ordinaryUidGuestPropertyMatches",
                TEST+"/androidx.test.runner.AndroidJUnitRunner"],capture_output=True,text=True,timeout=60)
            path=self.evidence/"guard-reader.log"
            path.write_text(rc.stdout+rc.stderr,encoding="utf-8");hashes["reader"]=sha(path)
            reader=strict_result(rc.returncode,path.read_text(encoding="utf-8"))
            if not reader:raise RuntimeError("Actual ordinary-UID reader guard RED, no health permission or seed")
            verify_same_boot(state["identity"],self.identity())
            rc=subprocess.run(self.base+["shell","am","instrument","-w","-e","mode","guard",WRITER+"/.Seed"],
                capture_output=True,text=True,timeout=45)
            path=self.evidence/"guard-writer.log"
            path.write_text(rc.stdout+rc.stderr,encoding="utf-8");hashes["writer"]=sha(path)
            writer=strict_writer_guard_result(rc.returncode,path.read_text(encoding="utf-8"))
            if not writer:raise RuntimeError("Actual ordinary-UID writer guard RED, no health permission or seed")
            verify_same_boot(state["identity"],self.identity())
            self.apks()
            if any(self.marker(phase,flag) for phase in ("initial","delta") for flag in ("ready","done")):
                raise ValueError("Guard-only unexpectedly left a writer marker")
            save_json(self.evidence/"guard-only-result.json",{"passed":True,"reader":reader,"writer":writer,
                "identity":state["identity"],"manifest_sha256":self.manifest_sha,"log_sha256":hashes})
        except Exception:
            save_json(self.evidence/"guard-only-result.json",{"passed":False,"reader":reader,"writer":writer,
                "identity":state["identity"],"manifest_sha256":self.manifest_sha,"log_sha256":hashes})
            raise

    def require_guard_only(self,before):
        result=json.loads((self.evidence/"guard-only-result.json").read_text(encoding="utf-8"))
        if (result.get("passed") is not True or result.get("reader") is not True or result.get("writer") is not True or
            result.get("manifest_sha256")!=self.manifest_sha or result.get("identity")!=before or
            result.get("log_sha256")!={k:sha(self.evidence/("guard-"+k+".log")) for k in ("reader","writer")}):
            raise ValueError("No verified ordinary-UID dual guard")
        if not strict_result(0,(self.evidence/"guard-reader.log").read_text(encoding="utf-8")) or not strict_writer_guard_result(0,(self.evidence/"guard-writer.log").read_text(encoding="utf-8")):
            raise ValueError("Guard-only log did not pass strict checks")

    def run_once(self,priority):
        state=self.load()
        self.apks()
        if self.manifest["page_size"]==16384:self.require_guard_only(state["identity"])
        witness={name:sha(self.evidence/(name+".png")) for name in UI_PRE}
        before=state["identity"]
        if any(self.marker(phase,flag) for phase in ("initial","delta") for flag in ("ready","done")):
            raise ValueError("Stale rendezvous marker")
        # Exclusive one-shot marker; any attempted run, even aborted, consumes this directory.
        save_json(self.evidence/"run-started.json",{"phase":"all","identity":before,
            "operator_attests_manual_ui_only":True,"operator_observed_priority_before":priority,"ui_sha256":witness})
        cmd=self.base+["shell","am","instrument","-w","-r","-e","class",
                       "org.healthdesk.preview.HcEmulatorTest","-e","synthetic05e","all",TEST+"/androidx.test.runner.AndroidJUnitRunner"]
        log=self.evidence/"cold-all.log"
        executed=[]
        try:
            with log.open("x",encoding="utf-8") as out:
                # A regular file avoids blocked PIPE while a test is waiting at the bounded rendezvous.
                proc=subprocess.Popen(cmd,stdout=out,stderr=subprocess.STDOUT,text=True)
                try:
                    for phase in ("initial","delta"):
                        deadline=time.monotonic()+100
                        while proc.poll() is None and time.monotonic()<deadline:
                            if self.marker(phase,"ready"):
                                self.seed(phase,before)
                                executed.append(phase)
                                break
                            time.sleep(.5) # rendezvous only, never a repeated health query
                        else:
                            break
                    rc=proc.wait(timeout=75)
                finally:
                    if proc.poll() is None:
                        proc.kill() # only this host client; operator stops exact fixture if abandoned
                        proc.wait(timeout=10)
            verify_same_boot(before,self.identity())
            self.apks()
            result=strict_result(rc,log.read_text(encoding="utf-8"))
            passed=result and executed==["initial","delta"]
            save_json(self.evidence/"result.json",{"passed":passed,"rc":rc,"phases":executed,
                "log_sha256":sha(log),"identity":before,"artifact_manifest":self.manifest,"manifest_sha256":self.manifest_sha})
            if not passed:raise RuntimeError("Cold gate RED or incomplete; do not re-seed")
        except Exception as exc:
            with (self.evidence/"stop-reason.txt").open("x",encoding="utf-8") as out:
                out.write(type(exc).__name__+"\n")
            raise

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--adb",type=pathlib.Path,required=True)
    p.add_argument("--serial",required=True)
    p.add_argument("--evidence",type=pathlib.Path,required=True)
    p.add_argument("--manifest",type=pathlib.Path,required=True)
    sub=p.add_subparsers(dest="command",required=True)
    sub.add_parser("preflight")
    sub.add_parser("guard-only")
    cap=sub.add_parser("capture")
    cap.add_argument("label",choices=UI_PRE+UI_AFTER)
    go=sub.add_parser("run")
    go.add_argument("--priority-before",choices=("present",),required=True)
    go.add_argument("--confirm-only-synthetic-normal-ui-grants",action="store_true",required=True)
    a=p.parse_args()
    if not a.adb.is_file() or a.adb.name.lower() not in ("adb","adb.exe"):
        raise ValueError("Use the existing verified SDK platform-tools adb executable")
    root=pathlib.Path(__file__).resolve().parents[2]
    manifest=load_manifest(a.manifest,root)
    f=Fixture(a.adb.resolve(),a.serial,a.evidence,manifest,sha(a.manifest))
    if a.command=="preflight":f.preflight()
    elif a.command=="guard-only":f.guard_only()
    elif a.command=="capture":f.capture(a.label)
    elif a.command=="run":f.run_once(a.priority_before)

if __name__=="__main__":main()
