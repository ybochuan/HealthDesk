"""Offline release tooling. This utility only accepts PUBLIC material; it never signs or deploys."""
import argparse
import base64
import contextlib
import hashlib
import json
import sqlite3
import time
from pathlib import Path

LIMIT = 16 * 1024 * 1024

def save_new(path, value):
    data = json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")
    with path.open("xb") as out:
        out.write(data)

def prepare(args):
    pack = args.pack
    if not 100 <= pack.stat().st_size <= LIMIT:
        raise ValueError("Wrong database size")
    for note in (args.summary_zh, args.summary_en):
        if (not note.strip() or len(note.encode()) > 1024 or
            any(ord(c)<32 or 127<=ord(c)<=159 or 0x202a<=ord(c)<=0x202e or 0x2066<=ord(c)<=0x2069 for c in note)):
            raise ValueError("Invalid release notes")
    if not 1 <= args.sequence <= 2**32-1 or not 1<=args.valid_days<=31:
        raise ValueError("Invalid sequence or validity")
    if len(args.revoke)>2048 or any(not 1<=v<=2**32-1 for v in args.revoke):
        raise ValueError("Invalid revocation")
    uri = pack.resolve().as_uri()+"?mode=ro&immutable=1"
    with contextlib.closing(sqlite3.connect(uri, uri=True)) as db:
        db.execute("PRAGMA trusted_schema=OFF")
        if db.execute("PRAGMA application_id").fetchone()!=(0x48444d52,) or db.execute("PRAGMA user_version").fetchone()!=(1,):
            raise ValueError("Not a HealthDesk medical reference package")
        if db.execute("PRAGMA integrity_check").fetchall()!=[("ok",)]:
            raise ValueError("Invalid SQLite integrity")
        version,=db.execute("SELECT version FROM meta WHERE id=1").fetchone()
    if not isinstance(version,int) or not 1<=version<=2**32-1:
        raise ValueError("Invalid pack version")
    data = pack.read_bytes()
    now = int(time.time())
    save_new(args.output, dict(format=1, channel="healthdesk-medref", sequence=args.sequence,
        version=version, issued=now, expires=now+args.valid_days*86400, size=len(data),
        sha256=hashlib.sha256(data).hexdigest(), summary_zh=args.summary_zh, summary_en=args.summary_en,
        revoked=sorted(set(args.revoke))))

def envelope(args):
    # cryptography is a release workstation dependency only, never shipped in the client.
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    if args.payload.stat().st_size > 46*1024 or args.signature.stat().st_size != 64:
        raise ValueError("Invalid payload or detached signature size")
    raw = args.payload.read_bytes()
    sig = args.signature.read_bytes()
    key = Ed25519PublicKey.from_public_bytes(base64.b64decode(args.public_key_b64,validate=True))
    key.verify(sig,raw)
    save_new(args.output,dict(payload=base64.b64encode(raw).decode(),signature=base64.b64encode(sig).decode()))

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    sub=parser.add_subparsers(required=True)
    prep=sub.add_parser("prepare")
    for name in ("pack","output"):
        prep.add_argument("--"+name,required=True,type=Path)
    prep.add_argument("--sequence",required=True,type=int)
    prep.add_argument("--valid-days",type=int,default=7)
    prep.add_argument("--revoke",type=int,action="append",default=[])
    prep.add_argument("--summary-zh",required=True)
    prep.add_argument("--summary-en",required=True)
    prep.set_defaults(run=prepare)
    env=sub.add_parser("envelope")
    for name in ("payload","signature","output"):
        env.add_argument("--"+name,required=True,type=Path)
    env.add_argument("--public-key-b64",required=True)
    env.set_defaults(run=envelope)
    args=parser.parse_args()
    args.run(args)
