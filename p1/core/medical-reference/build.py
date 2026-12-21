"""Build the *public* reference database. No clinical decisions, network, or user data.
python build.py [--input catalog.json] [--output medical-reference.sqlite] [--check]
Use one SQLite toolchain version to obtain byte-for-byte identical releases.
"""
import argparse
import contextlib
import json
import os
from pathlib import Path
import re
import sqlite3
import tempfile
from decimal import Decimal
from urllib.parse import urlsplit

HERE = Path(__file__).resolve().parent
MAX = 16 * 1024 * 1024
APP_ID = 0x48444D52
ASCII_LOWER = str.maketrans("ABCDEFGHIJKLMNOPQRSTUVWXYZ","abcdefghijklmnopqrstuvwxyz")

def need(v, what):
    if not v: raise ValueError("invalid reference package: "+what)

def unique_pairs(pairs):
    out = {}
    for key, val in pairs:
        need(key not in out, "duplicate field "+key); out[key] = val
    return out

def load(path):
    need(Path(path).stat().st_size<=MAX,"oversize input")
    return json.loads(Path(path).read_text("utf-8"),object_pairs_hook=unique_pairs)

def shape(v,must,opt=()):
    need(isinstance(v,dict) and set(must)<=v.keys()<=set(must)|set(opt), "unexpected or missing fields")

def txt(v, n=8192, empty=False):
    need(isinstance(v,str) and (v.strip() or empty) and len(v.encode())<=n and
         not any(ord(c)<32 or 127<=ord(c)<=159 for c in v), "text")

def ident(v):
    need(isinstance(v,str) and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,95}",v), "id")
def seq(v,n,minimum=0):
    need(isinstance(v,list) and minimum<=len(v)<=n,"list size")
def decbound(v):
    shape(v,["inclusive","value"]); need(type(v["inclusive"])==bool,"inclusivity")
    need(isinstance(v["value"],str) and len(v["value"])<=32 and re.fullmatch(r"-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?",v["value"]),"decimal")
    return Decimal(v["value"])

def validate(p):
    shape(p,["version","schemaVersion","sources","indicators"])
    need(type(p["version"])==int and 1<=p["version"]<=4294967295,"version")
    need(type(p["schemaVersion"])==int and p["schemaVersion"]==1,"schema")
    seq(p["sources"],4096,1); seq(p["indicators"],4096,1)
    src=set(); ids=set(); rule_ids=set()
    for x in p["sources"]:
        shape(x,"id titleZh titleEn publisher version url locator".split())
        ident(x["id"]); need(x["id"] not in src,"duplicate source");src.add(x["id"])
        for k in ("titleZh","titleEn","publisher","version","url","locator"): txt(x[k],1024)
        u=urlsplit(x["url"]); need(u.scheme=="https" and u.hostname and not u.username and not u.password and not any(c.isspace() or c=="\\" for c in x["url"]), "source URL")
    for x in p["indicators"]:
        shape(x,"id category nameZh nameEn aliases unit summaryZh summaryEn sections sourceIds rules".split())
        ident(x["id"]); ident(x["category"]); need(x["id"] not in ids,"duplicate id");ids.add(x["id"])
        for k in ("nameZh","nameEn"): txt(x[k],512)
        txt(x["unit"],128,True)
        for k in ("summaryZh","summaryEn"): txt(x[k])
        seq(x["aliases"],80); seq(x["sourceIds"],128,1); seq(x["sections"],64,1);seq(x["rules"],128)
        for alias in x["aliases"]: txt(alias,512)
        for sid in x["sourceIds"]: ident(sid);need(sid in src,"source reference")
        need(len(set(x["sourceIds"]))==len(x["sourceIds"]),"repeated source link")
        for s in x["sections"]:
            shape(s,["titleZh","titleEn","bodyZh","bodyEn"])
            for value in s.values(): txt(value)
        for r in x["rules"]:
            shape(r,"id indicatorId status unit requiredContext kind labelZh labelEn noteZh noteEn sourceId locator".split(),("lower","upper"))
            ident(r["id"]);need(r["id"] not in rule_ids and r["indicatorId"]==x["id"],"rule identity");rule_ids.add(r["id"])
            need(r["status"] in ("informational","comparable") and r["kind"] in ("threshold","interval"),"rule type")
            need(r["sourceId"] in x["sourceIds"],"rule source")
            for k in ("labelZh","labelEn","noteZh","noteEn","locator"): txt(r[k])
            txt(r["unit"],128,r["status"]=="informational")
            ctx=r["requiredContext"];need(isinstance(ctx,dict) and len(ctx)<=32,"rule context")
            for k,v in ctx.items(): ident(k);txt(v,256)
            lo=decbound(r["lower"]) if "lower" in r else None
            hi=decbound(r["upper"]) if "upper" in r else None
            if lo is not None and hi is not None: need(lo<hi or (lo==hi and r["lower"]["inclusive"] and r["upper"]["inclusive"]),"reversed bounds")
            if r["status"]=="comparable":
                need(ctx and (lo is not None or hi is not None),"rule lacking context/bounds")
                need((lo is not None and hi is not None)==(r["kind"]=="interval"),"bound count")

def encoded(x):
    return json.dumps(x,sort_keys=True,separators=(",",":"),ensure_ascii=False,allow_nan=False)
def lookup(x):
    terms=(x["id"],x["nameZh"],x["nameEn"],*x["aliases"])
    return "\x1f"+"\x1f".join(dict.fromkeys(t.strip().translate(ASCII_LOWER) for t in terms))+"\x1f"
def build(package, dest):
    validate(package)
    dest=Path(dest)
    with tempfile.NamedTemporaryFile(dir=dest.parent,suffix=".stage",delete=False) as f: tmp=Path(f.name)
    try:
        db=sqlite3.connect(tmp)
        try:
            db.executescript(f"PRAGMA page_size=4096; PRAGMA journal_mode=DELETE; PRAGMA encoding='UTF-8'; PRAGMA application_id={APP_ID}; PRAGMA user_version=1;")
            db.executescript((HERE/"schema.sql").read_text("utf-8"))
            db.execute("INSERT INTO meta VALUES(1,?)",(package["version"],))
            for x in sorted(package["sources"],key=lambda v:v["id"]):
                db.execute("INSERT INTO sources VALUES(?,?)",(x["id"],encoded(x)))
            for x in sorted(package["indicators"],key=lambda v:v["id"]):
                db.execute("INSERT INTO indicators VALUES(?,?,?,?)",(x["id"],x["category"],lookup(x),encoded(x)))
            db.commit()
            need(db.execute("PRAGMA integrity_check").fetchall()==[("ok",)],"integrity")
        finally: db.close()
        need(tmp.stat().st_size<=MAX,"oversize database")
        os.replace(tmp,dest)
    finally: tmp.unlink(missing_ok=True)

if __name__=="__main__":
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument("--input",type=Path,default=HERE/"catalog.json")
    ap.add_argument("--output",type=Path,default=HERE/"medical-reference.sqlite");ap.add_argument("--check",action="store_true")
    args=ap.parse_args(); data=load(args.input)
    if args.check:
        with tempfile.TemporaryDirectory() as tmp:
            test=Path(tmp)/"candidate.sqlite";build(data,test)
            # sqlite records the generating engine's version in the file header, so logical
            # comparison works across supported builder versions while same-engine builds remain identical.
            def dump(path):
                uri=path.resolve().as_uri()+"?mode=ro&immutable=1"
                with contextlib.closing(sqlite3.connect(uri,uri=True)) as db:
                    return (db.execute("PRAGMA application_id").fetchone(),db.execute("PRAGMA user_version").fetchone(),
                            db.execute("PRAGMA integrity_check").fetchall(),list(db.iterdump()))
            need(dump(test)==dump(args.output),"packaged database differs from source")
    else: build(data,args.output)
    print(f"reference catalog v{data['version']}: {len(data['indicators'])} indicators, {len(data['sources'])} sources; SQLite {sqlite3.sqlite_version}")
