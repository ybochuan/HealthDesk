"""F0 source-backed SQLite contract; entirely synthetic :memory: files.
No real account/Vault, SQLCipher, auth, production copier, DDL, wire, key, grant
or transport. Actual frozen old SQL executes through source_contract.py. New
schema and proof objects here are test-only; actual native verification is F1."""
from dataclasses import dataclass
from hashlib import sha256
import json
import sqlite3
import source_contract as sc

class Reject(Exception):pass
def need(ok):
    if not ok:raise Reject("unsupported")
def canonical(value):
    return json.dumps(value,sort_keys=True,separators=(",",":"),ensure_ascii=False,allow_nan=False).encode("utf-8")
# These are NOT the native product table names, data schema or proposed format.
FORMAT="ordinary-only-f0"
ORDINARY_DDL="CREATE TABLE ordinary_fact(id TEXT PRIMARY KEY,reading TEXT NOT NULL,ref_kind TEXT NOT NULL,ref_id TEXT)"
F0_HEADER_DDL="CREATE TABLE member_archive_scope_ordinary_f0(slot INTEGER PRIMARY KEY CHECK(slot=1),payload TEXT NOT NULL,digest TEXT NOT NULL)"
QUERY="SELECT id,reading,ref_kind,ref_id FROM ordinary_fact ORDER BY id"
HEADER_QUERY="SELECT payload,digest FROM member_archive_scope_ordinary_f0 WHERE slot=1"
DEFAULT_ROWS=[("ordinary-1","60.00","none",None)]

def source_db(variant,rows=None):
    db=sqlite3.connect(":memory:")
    db.execute(ORDINARY_DDL)
    db.executemany("INSERT INTO ordinary_fact VALUES(?,?,?,?)",DEFAULT_ROWS if rows is None else rows)
    if variant=="malformed-fixture":
        # Excluded-only malformed SHAPE, not a physically corrupted SQLite file.
        db.execute("CREATE TABLE excluded_fixture(unexpected BLOB,another TEXT)")
        db.execute("INSERT INTO excluded_fixture VALUES(?,?)",(b"synthetic-excluded-sentinel-invalid",None))
    elif variant!="absent":
        db.execute("CREATE TABLE excluded_fixture(target TEXT,opaque TEXT)")
        if variant=="present-a":
            db.execute("INSERT INTO excluded_fixture VALUES(?,?)",("fixture-target","synthetic-excluded-sentinel-a"))
        if variant=="present-b":
            db.executemany("INSERT INTO excluded_fixture VALUES(?,?)",[("other-target","synthetic-excluded-sentinel-b") for _ in range(5)])
        if variant=="locked-fixture":
            db.execute("INSERT INTO excluded_fixture VALUES(?,?)",("fixture-target","synthetic-locked-fixture"))
        if variant=="deletion-fixture":
            db.execute("CREATE TABLE excluded_fixture_pending(opaque BLOB)")
            db.execute("INSERT INTO excluded_fixture_pending VALUES(?)",(b"synthetic-excluded-sentinel-pending",))
    db.commit()
    return db

class OrdinarySource:
    def __init__(self,db,verified_layout):
        self.db=db;self.verified_layout=verified_layout
        self.trace=[];self.reads=[];self.denied=[]
        # The synthetic owner supplies the prevalidated *ordinary coverage* flag;
        # not obtained by scanning source private metadata/presence here.
        def auth(action,a,b,dbname,trigger):
            if action==sqlite3.SQLITE_SELECT:return sqlite3.SQLITE_OK
            if action==sqlite3.SQLITE_READ:
                if dbname=="main" and a=="ordinary_fact" and b in ("id","reading","ref_kind","ref_id"):
                    self.reads.append((a,b));return sqlite3.SQLITE_OK
            self.denied.append((action,a,b,dbname))
            return sqlite3.SQLITE_DENY
        db.set_authorizer(auth)
        db.set_trace_callback(self.trace.append)

def rows_verified(rows):
    seen=set();out=[]
    for raw in rows:
        need(len(raw)==4)
        ident,reading,kind,ref=raw
        need(isinstance(ident,str) and ident and ident not in seen and isinstance(reading,str))
        # Reject an unapproved foreign reference **by kind** before asking
        # whether the target exists. Only ordinary references can be resolved.
        need(kind in ("none","ordinary"))
        need((kind=="none" and ref is None) or (kind=="ordinary" and isinstance(ref,str) and ref))
        seen.add(ident);out.append(list(raw))
    for ident,reading,kind,ref in out:
        if kind=="ordinary":need(ref in seen)
    return out

def manifest_for(rows):
    return {"format":FORMAT,"coverage":["ordinary-fact"],"row_count":len(rows),
            "ordinary_sha256":sha256(canonical(rows)).hexdigest()}

def ordinary_stage(source,scope):
    need(scope==FORMAT and source.verified_layout is True)
    rows=rows_verified(source.db.execute(QUERY).fetchall())
    out=sqlite3.connect(":memory:")
    try:
        out.execute(ORDINARY_DDL);out.execute(F0_HEADER_DDL)
        out.executemany("INSERT INTO ordinary_fact VALUES(?,?,?,?)",rows)
        manifest=canonical(manifest_for(rows))
        out.execute("INSERT INTO member_archive_scope_ordinary_f0 VALUES(1,?,?)",
                    (manifest.decode(),sha256(manifest).hexdigest()))
        out.commit()
        inspect_ordinary(out)
        return out
    except Exception:
        out.close();raise

def inspect_ordinary(db):
    # Only inspect the STAGED ordinary output (never an existing full source
    # profile or a private store), against exact expected positive layout.
    reference=sqlite3.connect(":memory:")
    try:
        reference.execute(ORDINARY_DDL);reference.execute(F0_HEADER_DDL)
        need(not db.execute(sc.ATTACHED).fetchone() and not db.execute(sc.TEMP_ANY).fetchone())
        need(sc.schema_objects(db)==sc.schema_objects(reference))
        rows=rows_verified(db.execute(QUERY).fetchall())
        headers=db.execute(HEADER_QUERY).fetchall()
        need(len(headers)==1)
        raw,digest=headers[0]
        require=canonical(manifest_for(rows))
        need(raw.encode()==require and sha256(require).hexdigest()==digest)
        return {**manifest_for(rows),"rows":rows}
    finally:reference.close()

@dataclass(frozen=True)
class RestoreProof:
    owner:str;member:str;manifest:str;origin_account:str;origin_member:str;binding:str
    local_record:str;origin_record:str;namespace:str;instance:str;generation:int;batch:str;digest:str;verified:bool
@dataclass(frozen=True)
class Locator:
    partition:str;generation:int;namespace:str;instance:str;batch:str
def key(account,member,binding,generation,namespace,instance,batch):
    return Locator(sc.partition(account,member,binding),generation,namespace,instance,batch)
def current_locator(proof):
    # Demonstrates why the existing holder's current account/member partition
    # cannot retrieve the pre-restore original receipt. Does not issue credentials.
    return key(proof.owner,proof.member,proof.binding,proof.generation,proof.namespace,proof.instance,proof.batch)
def fixture_receipt(db,locator,batch_digest,record,include_fact=True):
    # Actual old DDL with a deliberately SIMPLE synthetic payload/position,
    # not a real R3 payload or head/chain proof. Never call native read ACK.
    seq=db.execute("SELECT count(*)+1 FROM r2_receipt").fetchone()[0]
    evidence=canonical({"fixture":True,"partition":locator.partition,"generation":locator.generation,
                        "namespace":locator.namespace,"instance":locator.instance,"batch":locator.batch,
                        "batch_digest":batch_digest,"record":record})
    db.execute("INSERT INTO r2_receipt VALUES(?,?,?,?,?,?,?)",
        (seq,sc.receipt_ns(locator.partition,locator.generation,locator.namespace),locator.instance,locator.batch,
         evidence.decode(),sha256(evidence).digest(),bytes(32)))
    if include_fact:
        db.execute("INSERT INTO r2_fact VALUES(?,?,?,?,?,?,?)",
            (seq,sc.fact_ns(locator.partition,locator.namespace),locator.instance,record,1,seq,0))
def exact_lookup(db,locator):
    return db.execute(sc.RECEIPT_SELECT,(sc.receipt_ns(locator.partition,locator.generation,locator.namespace),
                                       locator.instance,locator.batch)).fetchone()

def lookup_historical(db,proof,owner,member,manifest,local_record,digest,authorized):
    result={"status":"unknown","current_ack":False,"allow_send":False}
    if (authorized is not True or proof.verified is not True or (owner,member,manifest,local_record,digest)!=
            (proof.owner,proof.member,proof.manifest,proof.local_record,proof.digest) or
            (owner,member)==(proof.origin_account,proof.origin_member)):
        return result
    original=key(proof.origin_account,proof.origin_member,proof.binding,proof.generation,
                 proof.namespace,proof.instance,proof.batch)
    raw=exact_lookup(db,original)
    if raw is None:return result
    payload,blob,seq=raw
    expect=canonical({"fixture":True,"partition":original.partition,"generation":original.generation,
        "namespace":original.namespace,"instance":original.instance,"batch":original.batch,
        "batch_digest":digest,"record":proof.origin_record})
    if payload.encode()!=expect or sha256(expect).digest()!=blob:return result
    # Tiny one-fact fixture closure; real device_counts checks native Payload,
    # whole receipt chain/projection/positions/labels, which remain F1 gates.
    rows=db.execute("SELECT ns,instance,ident,ver,receipt,pos FROM r2_fact WHERE receipt=? ORDER BY pos",(seq,)).fetchall()
    if rows!=[(sc.fact_ns(original.partition,original.namespace),original.instance,proof.origin_record,1,seq,0)]:return result
    return {**result,"status":"historical-committed"}

