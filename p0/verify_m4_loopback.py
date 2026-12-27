"""Offline API36 / Windows integration driver. Only the named synthetic AVD and the
debug-only .m4 package. No adb root, physical phone, source archive or LAN address.
Usage: python -B p0/verify_m4_loopback.py --adb .../adb.exe --serial emulator-5590 --receiver .../healthdesk-....exe
Requires Git OpenSSL and installed M4 instrumentation APKs; refuses stale key aliases
unless the dedicated run created them (per-run names). No secrets printed.
"""
import argparse
import base64
import json
import os
import re
import subprocess
import tempfile
import time
from pathlib import Path

from m4_enroll import Lab, digest

PKG = "org.healthdesk.preview.m4"
RUNNER = PKG + ".test/androidx.test.runner.AndroidJUnitRunner"
ROOT = Path(__file__).resolve().parents[1]
NAMES = {"run","root.der","leaf.der","challenge","csr","proof","pin","label","offer","confirmed","verified","receiver"}

def main():
    import secrets
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--adb",required=True,type=Path)
    ap.add_argument("--receiver",required=True,type=Path)
    ap.add_argument("--serial",required=True)
    ap.add_argument("--enroll-only", action="store_true", help="Exercise two real AVD keypairs without opening a listener")
    args=ap.parse_args()
    exe=args.receiver.resolve(strict=True)
    if not exe.is_relative_to((ROOT/".p0").resolve()) or not re.fullmatch(r"healthdesk-[0-9a-f]+\.exe",exe.name):
        raise ValueError("expected a local M4 Rust test binary")
    if not re.fullmatch(r"emulator-[0-9]{4,5}",args.serial):
        raise ValueError("physical devices are out of scope")
    def adb(*argv,data=None):
        p=subprocess.run([args.adb,"-s",args.serial,*argv],input=data,capture_output=True,timeout=60)
        if p.returncode: raise RuntimeError("adb synthetic operation failed")
        return p.stdout
    if (adb("emu","avd","name").decode().splitlines()[0].strip()!="HealthDesk_API36_M4" or
            adb("shell","getprop","ro.build.version.sdk").strip()!=b"36" or
            adb("shell","getprop","ro.kernel.qemu").strip()!=b"1"):
        raise RuntimeError("wrong AVD")
    def put(name,body):
        assert name in NAMES and len(body)<=8192
        # Windows adb's stdin is not an octet-preserving fixture stream on every build.
        adb("shell","-T",f"run-as {PKG} sh -c 'base64 -d > files/{name}'",data=base64.b64encode(body)+b"\n")
        if get(name)!=body: raise RuntimeError("fixture transfer integrity: "+name)
    def get(name):
        assert name in NAMES
        b=adb("exec-out",f"run-as {PKG} cat files/{name}")
        if not 0<len(b)<=8192: raise RuntimeError("invalid lab artifact length")
        return b
    def instrument(method):
        log=adb("shell","am","instrument","-w","-e","class","org.healthdesk.preview."+method,RUNNER).decode(errors="replace")
        if not re.search(r"OK \(1 test\)",log) or "FAILURES!!!" in log:
            print(log.replace("\r","")[-3500:])
            raise RuntimeError("failed M4 instrumentation: "+method)
    with tempfile.TemporaryDirectory(prefix="healthdesk-m4-lab-") as folder:
        d=Path(folder)
        lab=Lab(d)
        adb("shell","run-as",PKG,"mkdir","-p","files")
        run=secrets.token_hex(16)
        put("run",run.encode())
        proc=None
        try:
            for label in ("A","B"):
                msg=lab.challenge(label)
                put("challenge",msg)
                instrument("EnrollmentTest#enroll")
                lab.issue(label,get("csr"),get("pin").decode("ascii"),get("proof"))
            print("PASS 04a: two independent AndroidKeyStore CSR / challenge enrollments",flush=True)
            if args.enroll_only: return
            (d/"config.json").write_text(json.dumps([
                dict(label=l,slot=l.lower()*32,instance=str(i+1)*32,weight="62.40") for i,l in enumerate("AB")]))
            with (d/"host.log").open("wb") as out:
                proc=subprocess.Popen([exe,"m4_android_loopback","--ignored","--nocapture"],
                    cwd=ROOT,env={**os.environ,"HD_M4_DIR":folder},stdout=out,stderr=subprocess.STDOUT)
                try:
                    for label in ("A","B"):
                        ready=d/f"ready-{label}.json"
                        end=time.monotonic()+30
                        while not ready.exists():
                            if proc.poll() is not None or time.monotonic()>end: raise RuntimeError("receiver not ready")
                            time.sleep(.05)
                        r=json.loads(ready.read_bytes())
                        if r["spki"] != lab.server: raise ValueError("unexpected receiver key")
                        fields=["1",r["receiver"],"10.0.2.2",str(r["port"]),lab.ca,lab.server,r["challenge"],str(r["expires"]),r["scope"]]
                        raw="|".join(fields).encode("ascii")
                        put("offer",raw); put("confirmed",digest(raw).encode())
                        put("receiver",r["receiver"].encode("ascii"))
                        put("root.der",(d/"ca.der").read_bytes())
                        put("leaf.der",(d/f"client-{label}.der").read_bytes())
                        put("label",label.encode())
                        instrument("DeliveryLabTest#oneWeight")
                        proof=get("verified").decode("ascii")
                        if not re.fullmatch(r"[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}\|[a-f0-9]{64}",proof): raise ValueError("invalid acknowledgment identity")
                        # Native side compares both fields against the row it actually committed.
                        tmp=d/f"proof-{label}.tmp"
                        tmp.write_text(proof,encoding="ascii")
                        tmp.replace(d/f"done-{label}")
                        print("PASS 04d: Android slot "+label+" recovered original committed receipt",flush=True)
                    if proc.wait(timeout=20): raise RuntimeError("receiver validation failed")
                    host=(d/"host.log").read_text(errors="replace")
                    if not re.search(r"test result: ok\. 1 passed; 0 failed",host): raise RuntimeError("receiver test missing")
                    print("PASS 04d: both native ledgers, receipt identities and isolation verified")
                except BaseException:
                    # Only synthetic Rust test assertions, no HTTP messages or credentials.
                    print((d/"host.log").read_text(errors="replace")[-1700:])
                    raise
        finally:
            if proc is not None and proc.poll() is None: proc.terminate();proc.wait(timeout=10)
            instrument("EnrollmentTest#dropLocalFixture")

if __name__=="__main__":
    main()
