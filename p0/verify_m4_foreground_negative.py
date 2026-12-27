"""API36 M4 foreground-lease negative probes. Dedicated synthetic AVD only.
No real endpoint, health data, credential or LAN. A local dummy socket counts
any connection; it never responds. Permission is restored OFF; emulator Wi-Fi
returns to its initial state. The full UI loopback driver performs actual grants.
"""
import argparse
import re
import secrets
import socket
import tempfile
import time
from pathlib import Path
from m4_enroll import Lab,digest
from verify_m4_foreground import AVD,PKG,ROOT
from verify_android_auth import wait_for

PERM="android.permission.NEARBY_WIFI_DEVICES"
PAIR="Confirm exact scope and pair"
FAILED="Action unavailable or result unknown. Reopen to inspect the original batch; never resend."

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--adb",required=True,type=Path)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--pin-file",required=True,type=Path)
    a=ap.parse_args()
    if a.pin_file.resolve()!=(ROOT/".p0"/"m4-ui-pin").resolve():raise ValueError("lab PIN file only")
    v=AVD(a.adb,a.serial,a.pin_file.read_text().strip())
    def granted():return PERM+": granted=true" in v.adb("shell","dumpsys","package",PKG)
    if granted():raise RuntimeError("expected previous test to restore permission OFF")
    wifi=v.adb("shell","cmd","wifi","status")
    initially_on="Wifi is enabled" in wifi
    mobile_on=v.adb("shell","settings","get","global","mobile_data")=="1"
    def active():
        m=re.search(r"Active default network:\s*(\d+)",v.adb("shell","dumpsys","connectivity"),re.I)
        return int(m.group(1)) if m else None
    def active_transport(n):
        if n is None:return None
        for line in v.adb("shell","dumpsys","connectivity").splitlines():
            if "NetworkAgentInfo{" in line and re.search(r"network\{"+str(n)+r"\}",line):
                t=re.search(r"Transports: ([A-Z|_]+)",line)
                return t.group(1) if t else None
        return None
    def no_connection(server):
        try:
            client,_=server.accept();client.close()
        except BlockingIOError:return
        raise AssertionError("preview opened network socket")
    with tempfile.TemporaryDirectory(prefix="healthdesk-m4-ui-negative-") as name, socket.socket() as server:
        d=Path(name);lab=Lab(d)
        server.bind(("127.0.0.1",0));server.listen(1);server.setblocking(False)
        port=server.getsockname()[1];run=secrets.token_hex(16)
        receiver=secrets.token_hex(16);challenge=secrets.token_hex(16)
        raw=v.raw("exec-out",f"run-as {PKG} cat no_backup/space-A.v2/manifest")
        instance=raw[:36].decode("ascii").replace("-","")
        assert len(raw)==96 and re.fullmatch(r"[a-f0-9]{32}",instance)
        v.fixture("run",run.encode())
        v.fixture("challenge",lab.challenge("A"));v.instrument("EnrollmentTest#enroll")
        lab.issue("A",v.get("csr"),v.get("pin").decode(),v.get("proof"))
        def offer(expires):
            leaf=(d/"client-A.der").read_bytes()
            descriptor="|".join(["m4-scope-1","10.0.2.2",str(port),lab.server,receiver,challenge,str(expires),"a"*32,
                digest(leaf),"self","manual","android.manual.weight",instance,"weight",
                "2026-01-18T00:00:00.000Z","2026-01-18T23:59:59.999Z","once"])
            scope=digest(descriptor.encode())
            raw="|".join(["1",receiver,"10.0.2.2",str(port),lab.ca,lab.server,challenge,str(expires),scope]).encode()
            for n,b in [("run",run.encode()),("offer",raw),("confirmed",digest(raw).encode()),("receiver",receiver.encode()),
                        ("root.der",(d/"ca.der").read_bytes()),("leaf.der",leaf)]:
                v.fixture("ui-A-"+n,b)
        try:
            v.adb("shell","pm","grant","--user","0",PKG,PERM)
            wait_for(granted,"controlled lab permission")
            offer(int(time.time())+260)
            v.lock();v.member("A");v.panel("A")
            no_connection(server)
            before=active()
            transport=active_transport(before)
            switch="data" if transport=="CELLULAR" and mobile_on else (
                "wifi" if transport=="WIFI" and initially_on else None)
            if switch is not None:
                try:
                    v.adb("shell","svc",switch,"disable")
                    until=time.monotonic()+15
                    after=before
                    while after==before and time.monotonic()<until:
                        after=active();time.sleep(.4)
                    if after!=before:
                        def gone():
                            root=v.root()
                            return root is not None and not any(n.get("package")==PKG and n.get("text")==PAIR for n in root.iter("node"))
                        wait_for(gone,"old network consent no longer visible",20)
                        no_connection(server)
                        print("PASS real AVD default-network change invalidated preview with zero sockets",flush=True)
                    else:print("UNVERIFIED actual default network did not change",flush=True)
                finally:v.adb("shell","svc",switch,"enable")
            else:print("UNVERIFIED AVD default transport cannot be safely toggled",flush=True)
            time.sleep(3)
            offer(int(time.time())-5)
            v.lock();v.member("A");v.me()
            v.click("Open synthetic delivery",True)
            v.click("Preview independent invitation",True)
            v.assert_visible(FAILED,True)
            v.assert_absent(PAIR);no_connection(server)
            print("PASS expired invitation denied before any socket",flush=True)
            v.adb("shell","pm","revoke",PKG,PERM)
            wait_for(lambda:not granted(),"actual revoked permission")
            v.lock();v.member("A");v.me()
            v.click("Open synthetic delivery",True)
            v.click("View unresolved local originals",True)
            v.assert_visible("No unresolved local batch.",True)
            v.assert_absent(PAIR);no_connection(server)
            print("PASS actual revoked permission leaves local original-status page usable",flush=True)
        finally:
            if mobile_on and v.adb("shell","settings","get","global","mobile_data")!="1":
                v.adb("shell","svc","data","enable")
            if initially_on and "Wifi is enabled" not in v.adb("shell","cmd","wifi","status"):
                v.adb("shell","svc","wifi","enable")
            if granted():v.adb("shell","pm","revoke",PKG,PERM)
            v.instrument("EnrollmentTest#dropLocalFixture")
            for n in ("run","offer","confirmed","receiver","root.der","leaf.der"):
                v.adb("shell","run-as",PKG,"rm","-f","files/ui-A-"+n)
            assert not granted()
if __name__=="__main__":main()
