"""Actual Compose + M1 credential gate + R3 fixture acceptance on the dedicated API36 AVD.
Requires local M4 test APK and receiver. PIN read from ignored local test file; never logged.
No physical phones, real data, real LAN or ordinary APK. No automatic credential retry.
"""
import argparse
import base64
import json
import os
import re
import secrets
import subprocess
import tempfile
import time
from pathlib import Path
from m4_enroll import Lab, digest
from verify_android_auth import open_slot, wait_for, hierarchy, current_focus

PKG="org.healthdesk.preview.m4"
RUNNER=PKG+".test/androidx.test.runner.AndroidJUnitRunner"
MAIN=PKG+"/org.healthdesk.preview.MainActivity"
ROOT=Path(__file__).resolve().parents[1]

class AVD:
    def __init__(self,adb,serial,pin):
        self.exe=adb; self.serial=serial; self.pin=pin
        if not re.fullmatch(r"emulator-\d+",serial) or not re.fullmatch(r"\d{6}",pin):
            raise ValueError("synthetic AVD only")
        if (self.adb("emu","avd","name").splitlines()[0]!="HealthDesk_API36_M4" or
            self.adb("shell","getprop","ro.kernel.qemu")!="1" or self.adb("shell","getprop","ro.build.version.sdk")!="36"):
            raise ValueError("wrong AVD")
    def raw(self,*args,data=None):
        p=subprocess.run([self.exe,"-s",self.serial,*args],input=data,capture_output=True,timeout=60)
        if p.returncode: raise RuntimeError("isolated ADB action failed")
        return p.stdout
    def adb(self,*args):
        return self.raw(*args).decode(errors="replace").replace("\r","").strip()
    def root(self):
        return hierarchy(self.adb)
    def all(self,text):
        root=self.root()
        if root is None: return []
        return [n for n in root.iter("node") if n.get("text")==text]
    def tap(self,node):
        b=list(map(int,re.findall(r"\d+",node.get("bounds",""))))
        assert len(b)==4 and b[2]>b[0] and b[3]>b[1]
        self.adb("shell","input","tap",str((b[0]+b[2])//2),str((b[1]+b[3])//2))
    def find(self,text,click=False):
        root=self.root()
        if root is None:return None
        parents={child:parent for parent in root.iter() for child in parent}
        for node in root.iter("node"):
            if node.get("text")!=text or node.get("package")!=PKG:continue
            if not click:return node
            n=node
            while n is not None:
                if n.get("clickable")=="true" and n.get("enabled")=="true":return n
                n=parents.get(n)
        return None
    def click(self,text,scroll=False):
        for i in range(8 if scroll else 1):
            node=self.find(text,True)
            if node is not None:
                self.tap(node);return
            if scroll:self.adb("shell","input","swipe","540","1850","540","640","250")
            time.sleep(.2)
        wait_for(lambda:self.find(text,True) is not None,"button "+text,12)
        self.tap(self.find(text,True))
    def assert_visible(self,text,scroll=False):
        for i in range(8 if scroll else 1):
            v=self.find(text)
            if v is not None:return
            if scroll:self.adb("shell","input","swipe","540","1850","540","640","250")
            time.sleep(.2)
        wait_for(lambda:self.find(text) is not None,"visible "+text,10)
    def assert_absent(self,text):
        if self.find(text) is not None: raise RuntimeError("unexpected visible "+text)
    def launch(self):
        self.adb("shell","am","start","-W","-n",MAIN)
    def lock(self):
        # Process restart invalidates the active member lease. Never bypass M1.
        self.adb("shell","am","force-stop",PKG)
        self.launch()
    def member(self,slot):
        return open_slot(self.adb,PKG,slot,self.pin)
    def field_node(self,label):
        root=self.root()
        if root is None:return None
        for n in root.iter("node"):
            if n.get("class")!="android.widget.EditText":continue
            if any(c.get("text")==label for c in n.iter("node")) or n.get("content-desc")==label:return n
        parents={c:p for p in root.iter() for c in p}
        for node in root.iter("node"):
            if node.get("text")!=label: continue
            for a in [parents.get(node),parents.get(parents.get(node))]:
                if a is not None:
                    es=[n for n in a.iter("node") if n.get("class")=="android.widget.EditText"]
                    if len(es)==1:return es[0]
        return None
    def field(self,label,value):
        node=None
        for _ in range(6):
            node=self.field_node(label)
            if node is not None:break
            self.adb("shell","input","swipe","540","1800","540","870","350")
        if node is None:raise RuntimeError("field missing: "+label)
        # Field input is not assumed successful merely because ADB returned 0.
        # Read real focus, read exactly the edited value, and confirm it remains
        # when the IME is dismissed. Test data only, no blind retries on save.
        def focused():
            n=self.field_node(label)
            return n is not None and n.get("focused")=="true"
        self.tap(node)
        wait_for(focused,"actual synthetic field focus "+label,10)
        self.adb("shell","input","keycombination","113","29")
        self.adb("shell","input","text",value)
        def exact():
            n=self.field_node(label)
            return n is not None and n.get("text")==value
        wait_for(exact,"exact synthetic field "+label,10)
        self.adb("shell","input","keyevent","4")
        wait_for(exact,"retained synthetic field "+label,10)
    def seed(self,slot):
        self.lock()
        self.member(slot)
        self.click("Log weight",True)
        self.field("Original reading","62.40")
        self.field("Date (YYYY-MM-DD)","2026-01-18")
        self.field("Local time (HH:mm)","12:00")
        # Re-read all three actual fields in a single editor before committing;
        # subsequent changes must not restore stale default dates.
        expected=[("Original reading","62.40"),("Date (YYYY-MM-DD)","2026-01-18"),("Local time (HH:mm)","12:00")]
        for label,value in expected:
            n=self.field_node(label)
            if n is None:
                self.adb("shell","input","swipe","540","650","540","1850","250")
                n=self.field_node(label)
            assert n is not None and n.get("text")==value,"synthetic draft changed: "+label
        self.click("Save",True)
        wait_for(lambda:self.field_node("Original reading") is None and self.find("Log weight",True) is not None,
                 "actual saved synthetic editor exit",10)
        raw=self.raw("exec-out",f"run-as {PKG} cat no_backup/space-{slot}.v2/manifest")
        instance=raw[:36].decode("ascii").replace("-","")
        if not re.fullmatch(r"[a-f0-9]{32}",instance):raise RuntimeError("invalid synthetic member identity")
        return instance
    def fixture(self,name,body):
        if not re.fullmatch(r"(?:run|root.der|leaf.der|challenge|csr|proof|pin|label|offer|confirmed|verified|receiver|ui-[AB]-(?:run|offer|confirmed|receiver|root.der|leaf.der|resume|resume-confirmed))",name):
            raise RuntimeError("invalid fixed artifact")
        assert len(body)<=8192
        self.raw("shell","-T",f"run-as {PKG} sh -c 'base64 -d > files/{name}'",data=base64.b64encode(body)+b"\n")
        if self.get(name)!=body:raise RuntimeError("fixture integrity")
    def get(self,name):return self.raw("exec-out",f"run-as {PKG} cat files/{name}")
    def instrument(self,name):
        text=self.adb("shell","am","instrument","-w","-e","class","org.healthdesk.preview."+name,RUNNER)
        if not re.search(r"OK \(1 test\)",text):raise RuntimeError("enrollment fixture failed")
    def permission_choice(self,allow):
        expected="permission_allow_button" if allow else "permission_deny_button"
        def find():
            root=self.root()
            if root is None:return None
            return next((n for n in root.iter("node") if n.get("package") in ("com.google.android.permissioncontroller","com.android.permissioncontroller") and
                         n.get("resource-id","").endswith("/"+expected)),None)
        wait_for(lambda:find() is not None,"real local-network permission prompt",40)
        self.tap(find())
        time.sleep(.5)
    def me(self):
        button=self.find("Me",True)
        if button is not None:self.tap(button)
        elif self.find("Me") is None: raise RuntimeError("member navigation unavailable")
    def panel(self,slot=None):
        self.me()
        self.click("Open synthetic delivery",True)
        if slot:
            self.assert_visible("Space A · Self manual recording" if slot=="A" else "Space B · Caregiver manual recording",True)
        self.click("Preview independent invitation",True)
        try:
            self.assert_visible("Confirm exact scope and pair",True)
        except RuntimeError:
            # Diagnose only the synthetic UI: an expanded START card changes scroll
            # anchoring, and the confirmation may be above the old scroll position.
            for _ in range(6):
                if self.find("Confirm exact scope and pair") is not None:
                    print("Observed confirmation above previous scroll position (test navigation)",flush=True)
                    return
                if self.find("Action unavailable or result unknown. Reopen to inspect the original batch; never resend.") is not None:
                    raise RuntimeError("synthetic preview failed before confirmation")
                if self.find("No unique eligible synthetic measurement. No pairing or send.") is not None:
                    raise RuntimeError("synthetic weight missing")
                self.adb("shell","input","swipe","540","650","540","1850","250")
            raise
    def inspect_original(self):
        self.me()
        self.click("Open synthetic delivery",True)
        self.click("Preview independent invitation",True)
        self.assert_visible("Check original batch",True)
        self.assert_absent("Confirm and send once")
        self.assert_absent("Confirm exact scope and pair")

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--adb",required=True,type=Path)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--pin-file",required=True,type=Path)
    ap.add_argument("--receiver",type=Path)
    ap.add_argument("--prepare-only",action="store_true")
    ap.add_argument("--reset-synthetic",action="store_true",help="recreate only this disposable lab package data after prior synthetic acceptance")
    ap.add_argument("--continue-granted",action="store_true",help="resume previously observed lab permission grant")
    a=ap.parse_args()
    pinfile=a.pin_file.resolve(strict=True)
    if pinfile!=(ROOT/".p0"/"m4-ui-pin").resolve():raise RuntimeError("expected lab PIN file")
    v=AVD(a.adb,a.serial,pinfile.read_text().strip())
    if a.reset_synthetic:
        # This is the sole package used for synthetic acceptance on the named AVD.
        # The ordinary app and any other device are never cleared.
        assert PKG=="org.healthdesk.preview.m4"
        assert "Success" in v.adb("shell","pm","clear",PKG)
    instance={}
    # Read only the manifest's existing local UUID, never an archive or key.
    for label in "AB":
        try: raw=v.raw("exec-out",f"run-as {PKG} cat no_backup/space-{label}.v2/manifest")
        except RuntimeError: raw=b""
        if b"No such file or directory" in raw: raw=b""
        marker=ROOT/".p0"/("m4-ui-seeded-"+label)
        if raw and marker.is_file():
            assert len(raw)==96
            instance[label]=raw[:36].decode("ascii").replace("-","")
            assert re.fullmatch(r"[0-9a-f]{32}",instance[label]) and marker.read_text()==instance[label]
            print("Reused synthetic member identity; record still requires exact preview",label,flush=True)
        else:
            instance[label]=v.seed(label)
            marker.write_text(instance[label],encoding="ascii")
            print("PASS actual credential and exact synthetic draft save",label,flush=True)
    if a.prepare_only:return
    receiver=a.receiver.resolve(strict=True)
    assert receiver.is_relative_to((ROOT/".p0").resolve()) and re.fullmatch(r"healthdesk-[0-9a-f]+\.exe",receiver.name)
    perm="android.permission.NEARBY_WIFI_DEVICES"
    def granted():
        return perm+": granted=true" in v.adb("shell","dumpsys","package",PKG)
    # On a fresh run, request and deny/allow in actual system UI.
    if not granted():
        if "GrantPermissionsActivity" not in current_focus(v.adb):
            v.lock();v.member("A");v.click("Me",True)
            v.click("Allow local network (lab)",True)
        v.permission_choice(False)
        assert not granted()
        print("PASS real permission denial",flush=True)
        v.lock();v.member("A");v.click("Me",True)
        v.click("Allow local network (lab)",True)
        v.permission_choice(True)
        wait_for(granted,"real permission grant")
        print("PASS real permission dialog deny then allow",flush=True)
    elif not a.continue_granted:
        raise RuntimeError("permission already granted; use explicit continuation only after observed user grant")
    else:
        print("Continuing observed synthetic permission grant",flush=True)
    try:
        with tempfile.TemporaryDirectory(prefix="healthdesk-m4-ui-") as folder:
            d=Path(folder);lab=Lab(d)
            v.adb("shell","run-as",PKG,"mkdir","-p","files")
            run=secrets.token_hex(16); v.fixture("run",run.encode())
            proc=None
            try:
                for label in "AB":
                    msg=lab.challenge(label);v.fixture("challenge",msg);v.instrument("EnrollmentTest#enroll")
                    lab.issue(label,v.get("csr"),v.get("pin").decode(),v.get("proof"))
                (d/"config.json").write_text(json.dumps([dict(label=l,slot=l.lower()*32,instance=instance[l],weight="62.40",wait_for_complete=(l=="B"),drop_complete_200=(l=="A"),resume_window=(l=="A"),key_run=run) for l in "AB"]))
                with (d/"host.log").open("wb") as out:
                    proc=subprocess.Popen([receiver,"m4_android_loopback","--ignored","--nocapture"],cwd=ROOT,
                        env={**os.environ,"HD_M4_DIR":folder},stdout=out,stderr=subprocess.STDOUT)
                    for label in "AB":
                        ready=d/f"ready-{label}.json"; trace=d/f"trace-{label}.txt"; accepted=d/f"accept-{label}.txt"
                        wait_for(ready.exists,"Windows receiver offer",30)
                        r=json.loads(ready.read_bytes()); assert r["spki"]==lab.server
                        fields=["1",r["receiver"],"10.0.2.2",str(r["port"]),lab.ca,lab.server,r["challenge"],str(r["expires"]),r["scope"]]
                        raw="|".join(fields).encode()
                        for name,data in [("run",run.encode()),("offer",raw),("confirmed",digest(raw).encode()),
                             ("receiver",r["receiver"].encode()),("root.der",(d/"ca.der").read_bytes()),("leaf.der",(d/f"client-{label}.der").read_bytes())]:
                            v.fixture("ui-"+label+"-"+name,data)
                        v.lock();v.member(label);v.panel(label)
                        assert not accepted.exists() and not trace.exists(),"preview caused network request"
                        v.click("Close and invalidate this preview",True)
                        assert not accepted.exists() and not trace.exists(),"cancel caused network request"
                        v.panel(label)
                        assert not accepted.exists() and not trace.exists()
                        if label=="A":
                            # Actual logical-window resize, not a physical hinge.
                            size=v.adb("shell","wm","size")
                            if "Override size" in size: raise RuntimeError("unexpected pre-existing display override")
                            try:
                                v.adb("shell","wm","size","1800x1800")
                                wait_for(lambda:"Override size: 1800x1800" in v.adb("shell","wm","size"),"actual resized display")
                                wait_for(lambda:v.find("Confirm exact scope and pair") is None,"stale preview removed")
                                assert not accepted.exists() and not trace.exists()
                            finally: v.adb("shell","wm","size","reset")
                            print("PASS logical window resize invalidates preview before socket",flush=True)
                            v.lock();v.member(label);v.panel(label)
                            # Current M1 normal Lock and switch (not force-stop).
                            v.click("Space A · Lock and switch")
                            v.assert_visible("Unlock space B",True)
                            assert not accepted.exists()
                            v.member("B")
                            v.assert_absent("Confirm exact scope and pair")
                            v.click("Space B · Lock and switch")
                            v.member("A")
                            v.panel(label)
                            assert not accepted.exists()
                            print("PASS normal lock and A-B-A invalidation before socket",flush=True)
                        v.click("Confirm exact scope and pair",True)
                        if label=="A":
                            v.assert_visible("Pairing completion response unknown. Check the original pairing once within its remaining challenge and 60 seconds. Never start a second pairing.",True)
                            wait_for(lambda:"complete 200 dropped" in trace.read_text(),"native committed 200 withheld before TLS response")
                            assert trace.read_text().count("start 202")==1 and "upload" not in trace.read_text()
                            v.click("Check the same pairing once",True)
                            wait_for(lambda:trace.read_text().splitlines().count("complete 200")==1,"same pairing native restoration")
                            assert trace.read_text().count("start 202")==1 and trace.read_text().count("complete 200")==2 and "upload" not in trace.read_text()
                            print("PASS real native Complete 200 committed then withheld; same pairing recovery before any upload",flush=True)
                        if label=="B":
                            v.assert_visible("Check the same pairing once",True)
                            wait_for(lambda:"complete 202" in trace.read_text(),"desktop pairing pending")
                            assert trace.read_text().count("start 202")==1 and "upload" not in trace.read_text()
                            v.click("Check the same pairing once",True)
                            print("PASS explicit same-pairing continuation after 202 Pending",flush=True)
                        v.assert_visible("Confirm and send once",True)
                        wait_for(lambda:trace.exists() and "complete 200" in trace.read_text(),"pair response")
                        assert "upload" not in trace.read_text(),"pair sent record before confirmation"
                        v.click("Confirm and send once",True)
                        wait_for(lambda:"upload 202" in trace.read_text(),"original upload",20)
                        # Real Android process restart. Durable row must be present, no replay.
                        if label=="A":
                            # Desktop already committed, invalidated the old native gate and closed
                            # its socket; new random native receive window retains the original grant.
                            locator=d/f"resume-{label}.json"
                            newtrace=d/f"resume-trace-{label}.txt"
                            newaccept=d/f"resume-accept-{label}.txt"
                            wait_for(locator.exists,"native new receive window",20)
                            r=json.loads(locator.read_bytes())
                            assert r["oldPort"]!=r["newPort"]
                            raw=r["locator"].encode()
                            v.adb("shell","run-as",PKG,"rm","-f","files/ui-A-offer","files/ui-A-confirmed")
                            v.fixture("ui-A-resume",raw)
                            v.fixture("ui-A-resume-confirmed",digest(raw).encode())
                            v.fixture("ui-B-resume",raw)
                            v.fixture("ui-B-resume-confirmed",digest(raw).encode())
                            v.lock();v.member("B");v.me();v.click("Open synthetic delivery",True)
                            v.click("Resume original binding in new window",True)
                            v.assert_visible("Action unavailable or result unknown. Reopen to inspect the original batch; never resend.",True)
                            assert not newaccept.exists()
                            v.lock();v.member("A");v.me();v.click("Open synthetic delivery",True)
                            v.click("Resume original binding in new window",True)
                            v.assert_visible("Check original batch",True)
                            v.assert_absent("Confirm exact scope and pair")
                            v.assert_absent("Confirm and send once")
                            assert not newaccept.exists()
                            v.click("Check original batch",True)
                            v.assert_visible("Desktop committed this batch.",True)
                            wait_for(lambda:newtrace.exists() and "lookup 200" in newtrace.read_text(),"original receipt across native windows")
                            assert newtrace.read_text().splitlines()==["renew 200","lookup 200"]
                            assert trace.read_text().count("start 202")==1 and trace.read_text().count("upload 202")==1
                            assert "renew" not in trace.read_text() and "lookup" not in trace.read_text()
                            print("PASS native old gate closed and distinct port, Android restart B denied / A exact original Renew+Lookup only",flush=True)
                        else:
                            v.lock();v.member(label);v.inspect_original()
                            assert trace.read_text().count("upload 202")==1
                            v.click("Check original batch",True)
                            v.assert_visible("Desktop committed this batch.",True)
                            wait_for(lambda:"lookup 200" in trace.read_text(),"original receipt")
                        entry=v.root()
                        proofs=[n.get("text","") for n in entry.iter("node") if
                            re.fullmatch(r"[a-f0-9-]{36} · [a-f0-9]{64}",n.get("text",""))]
                        if len(proofs)!=1:
                            v.adb("shell","input","swipe","540","700","540","1500","350")
                            entry=v.root()
                            proofs=[n.get("text","") for n in entry.iter("node") if re.fullmatch(r"[a-f0-9-]{36} · [a-f0-9]{64}",n.get("text",""))]
                        proof=proofs[0].replace(" · ","|")
                        assert re.fullmatch(r"[a-f0-9-]{36}\|[a-f0-9]{64}",proof)
                        (d/f"done-{label}").write_text(proof,encoding="ascii")
                        print("PASS Compose preview/cancel/pair/send/restart/original check",label,flush=True)
                    if proc.wait(timeout=30):raise RuntimeError("Windows acceptance failed")
                    print("PASS both members and exact native receipts",flush=True)
            finally:
                if proc is not None and proc.poll() is None:proc.terminate();proc.wait(timeout=10)
                v.instrument("EnrollmentTest#dropLocalFixture")
                for label in "AB":
                    for name in ("run","offer","confirmed","receiver","root.der","leaf.der","resume","resume-confirmed"):
                        v.adb("shell","run-as",PKG,"rm","-f","files/ui-"+label+"-"+name)
    finally:
        if granted():
            v.adb("shell","pm","revoke",PKG,perm)
            wait_for(lambda:not granted(),"system permission revoked")
        print("Restored dedicated lab permission OFF",flush=True)
if __name__=="__main__":main()
