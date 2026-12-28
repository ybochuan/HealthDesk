"""T08 design-only synthetic state model. All SQLite storage is :memory: plaintext.
No actual HDMB codec, crypto/password/keystore, Android authorization, Room, app
DDL/I/O, network or member records. Fixture fields are NOT a proposed wire schema."""
import hashlib
import json
import sqlite3
from dataclasses import dataclass

class Reject(Exception): pass
@dataclass
class Approval:
    origin: str
    dest: str
    slot: str
    operation: str
    live: bool
    role: str = "self"

def canonical(a):
    return json.dumps(a,sort_keys=True,separators=(",",":"),allow_nan=False)
def canonical_hash(a):
    return hashlib.sha256(canonical(a).encode()).hexdigest()
def require(ok):
    if not ok: raise Reject("fixture-unsupported")
def fields(obj,wanted):
    require(isinstance(obj,dict) and set(obj)==set(wanted.split()))
def nonempty(v):
    return isinstance(v,str) and bool(v)
def verify(a,digest):
    fields(a,"format snapshot origin role revisions heads draft tombstones outbox")
    require(a["format"]=="t08-fixture-schema1" and digest==canonical_hash(a))
    require(all(nonempty(a[k]) for k in ("snapshot","origin","role")) and a["role"] in ("self","delegate"))
    origin=a["origin"]
    revisions={}
    heads={}
    ops=set()
    for row in a["revisions"]:
        fields(row,"space record revision parent operation action raw")
        rec,rev,op=row["record"],row["revision"],row["operation"]
        require(row["space"]==origin and all(nonempty(x) for x in (rec,rev,op)))
        require(rev not in revisions and op not in ops and isinstance(row["raw"],str))
        require(row["action"] in ("CREATE","CORRECT","VOID","RESTORE"))
        parent=heads.get(rec)
        require(row["parent"]==parent)
        if parent is None:
            require(row["action"]=="CREATE")
        else:
            prior=revisions[parent]["action"]
            require((prior=="VOID" and row["action"]=="RESTORE") or (prior!="VOID" and row["action"] in ("CORRECT","VOID")))
        revisions[rev]=row
        heads[rec]=rev
        ops.add(op)
    require(a["heads"]==heads)
    d=a["draft"]
    if d is not None:
        fields(d,"space record parent version raw")
        require(d["space"]==origin and isinstance(d["version"],int) and d["version"]>0 and isinstance(d["raw"],str))
        require(d["parent"] in revisions and revisions[d["parent"]]["record"]==d["record"])
    deleted=set()
    for row in a["tombstones"]:
        fields(row,"space source record version")
        key=(row["source"],row["record"])
        require(row["space"]==origin and all(nonempty(v) for v in key+(row["version"],)) and key not in deleted)
        deleted.add(key)
    sent=set()
    for row in a["outbox"]:
        fields(row,"space binding generation batch digest revision state body")
        key=(row["binding"],row["generation"],row["batch"])
        require(row["space"]==origin and nonempty(key[0]) and isinstance(key[1],int) and key[1]>0 and nonempty(key[2]))
        require(key not in sent and row["revision"] in revisions and row["state"] in ("FROZEN","PENDING","UNKNOWN","COMMITTED","REJECTED","CANCELLED"))
        body=row["body"]
        require(isinstance(row["digest"],str) and len(row["digest"])==64 and all(x in "0123456789abcdef" for x in row["digest"]))
        if row["state"] in ("COMMITTED","REJECTED","CANCELLED"):
            require(body is None)
        else:
            require(isinstance(body,str) and hashlib.sha256(body.encode()).hexdigest()==row["digest"])
        sent.add(key)
    return revisions

TABLES=("spaces","revisions","heads","drafts","tombstones","holds")
class ArchiveModel:
    def __init__(self):
        self.db=sqlite3.connect(":memory:")
        self.db.row_factory=sqlite3.Row
        self.db.execute("PRAGMA foreign_keys=ON")
        self.db.executescript("""
          CREATE TABLE spaces(dest TEXT PRIMARY KEY,slot TEXT UNIQUE NOT NULL,origin TEXT NOT NULL,
           snapshot TEXT UNIQUE NOT NULL,operation TEXT UNIQUE NOT NULL,digest TEXT NOT NULL,role TEXT NOT NULL,visible INTEGER NOT NULL CHECK(visible IN(0,1)));
          CREATE TABLE revisions(dest TEXT NOT NULL REFERENCES spaces(dest),ordinal INTEGER NOT NULL,
           local_revision TEXT NOT NULL,local_record TEXT NOT NULL,local_parent TEXT,
           origin_rev TEXT NOT NULL,origin_record TEXT NOT NULL,original TEXT NOT NULL,
           PRIMARY KEY(dest,local_revision),UNIQUE(dest,origin_rev));
          CREATE TABLE heads(dest TEXT NOT NULL REFERENCES spaces(dest),origin_record TEXT NOT NULL,
           action TEXT NOT NULL,local_revision TEXT NOT NULL,PRIMARY KEY(dest,origin_record),
           FOREIGN KEY(dest,local_revision) REFERENCES revisions(dest,local_revision));
          CREATE TABLE drafts(dest TEXT PRIMARY KEY REFERENCES spaces(dest),original TEXT NOT NULL,local_parent TEXT NOT NULL);
          CREATE TABLE tombstones(dest TEXT NOT NULL REFERENCES spaces(dest),origin_record TEXT NOT NULL,
           source TEXT NOT NULL,original TEXT NOT NULL,PRIMARY KEY(dest,source,origin_record));
          CREATE TABLE holds(dest TEXT NOT NULL REFERENCES spaces(dest),binding TEXT NOT NULL,generation INTEGER NOT NULL,
           batch TEXT NOT NULL,status TEXT NOT NULL CHECK(status='review-required'),local_revision TEXT NOT NULL,
           original TEXT NOT NULL,PRIMARY KEY(dest,binding,generation,batch),
           FOREIGN KEY(dest,local_revision) REFERENCES revisions(dest,local_revision));
          INSERT INTO spaces VALUES('existing-space-X','existing-slot-X','fixture-origin-X','snapshot-X','op-X','digest-X','self',1);
        """)
        self.db.commit()
    def close(self):
        self.db.close()
    def existing_records(self):
        return tuple(tuple(r) for r in self.db.execute("SELECT * FROM spaces WHERE dest='existing-space-X'"))
    def rows(self):
        return {**{t:tuple(tuple(r) for r in self.db.execute("SELECT * FROM "+t+" ORDER BY rowid")) for t in TABLES},
                "published_baseline":self.existing_records()}
    def visible(self,dest):
        return self.db.execute("SELECT count(*) FROM spaces WHERE dest=? AND visible=1",(dest,)).fetchone()[0]
    def actual_revisions(self,dest):
        return [dict(r) for r in self.db.execute("SELECT r.* FROM revisions r JOIN spaces s ON r.dest=s.dest WHERE r.dest=? AND s.visible=1 ORDER BY ordinal",(dest,))]
    def draft(self,dest):
        return dict(self.db.execute("SELECT drafts.* FROM drafts JOIN spaces USING(dest) WHERE dest=? AND visible=1",(dest,)).fetchone())
    def head(self,dest,rec):
        return dict(self.db.execute("SELECT heads.* FROM heads JOIN spaces USING(dest) WHERE dest=? AND origin_record=? AND visible=1",(dest,rec)).fetchone())
    def holds(self,dest):
        return [dict(r) for r in self.db.execute("SELECT holds.* FROM holds JOIN spaces USING(dest) WHERE dest=? AND visible=1",(dest,))]
    def tombstone(self,dest,record):
        row=self.db.execute("SELECT original FROM tombstones JOIN spaces USING(dest) WHERE dest=? AND origin_record=? AND visible=1",(dest,record)).fetchone()
        return json.loads(row[0]) if row else None
    def can_replay_source(self,dest,record):
        # A tombstone is a blocking history fact; no actual source lane exists.
        return self.visible(dest)==1 and self.tombstone(dest,record) is None
    def can_resend(self,dest,record):
        # No send capability in this model; restored original transfer facts must remain quarantined.
        return False
    def restore(self,a,digest,approval,checkpoint):
        incoming=a
        a=json.loads(canonical(incoming)) # detached fixture copy, no mutation of verified input can alter rows
        origin_revs=verify(a,digest)
        require(approval.role==a["role"] and approval.live is True and approval.origin==a["origin"] and
                all(nonempty(x) for x in (approval.dest,approval.slot,approval.operation)) and approval.dest!=approval.origin)
        dest,slot,op,origin,role=approval.dest,approval.slot,approval.operation,approval.origin,approval.role
        def still():
            return approval.live is True and (approval.dest,approval.slot,approval.operation,approval.origin,approval.role)==(dest,slot,op,origin,role)
        def map_id(kind,identifier):
            # Deterministic synthetic local IDs; a real mapped codec must be separately frozen.
            return "local:"+canonical_hash([dest,kind,identifier])
        try:
            with self.db:
                self.db.execute("INSERT INTO spaces VALUES(?,?,?,?,?,?,?,0)",(dest,slot,origin,a["snapshot"],op,digest,role))
                checkpoint("after-stage")
                for i,row in enumerate(a["revisions"]):
                    self.db.execute("INSERT INTO revisions VALUES(?,?,?,?,?,?,?,?)",(
                        dest,i,map_id("rev",row["revision"]),map_id("rec",row["record"]),
                        None if row["parent"] is None else map_id("rev",row["parent"]),
                        row["revision"],row["record"],canonical(row)))
                for rec,rev in a["heads"].items():
                    self.db.execute("INSERT INTO heads VALUES(?,?,?,?)",(dest,rec,origin_revs[rev]["action"],map_id("rev",rev)))
                if a["draft"] is not None:
                    self.db.execute("INSERT INTO drafts VALUES(?,?,?)",(dest,canonical(a["draft"]),map_id("rev",a["draft"]["parent"])))
                for row in a["tombstones"]:
                    self.db.execute("INSERT INTO tombstones VALUES(?,?,?,?)",(dest,row["record"],row["source"],canonical(row)))
                checkpoint("after-facts")
                for row in a["outbox"]:
                    self.db.execute("INSERT INTO holds VALUES(?,?,?,?,?,?,?)",(dest,row["binding"],row["generation"],row["batch"],"review-required",map_id("rev",row["revision"]),canonical(row)))
                checkpoint("after-holds")
                expected={"revisions":len(a["revisions"]),"heads":len(a["heads"]),"drafts":int(a["draft"] is not None),
                          "tombstones":len(a["tombstones"]),"holds":len(a["outbox"])}
                for table,n in expected.items():
                    require(self.db.execute("SELECT count(*) FROM "+table+" WHERE dest=?",(dest,)).fetchone()[0]==n)
                require(not self.db.execute("PRAGMA foreign_key_check").fetchall())
                checkpoint("before-publish")
                require(still() and canonical_hash(incoming)==digest)
                require(self.db.execute("UPDATE spaces SET visible=1 WHERE dest=? AND visible=0",(dest,)).rowcount==1)
        except sqlite3.IntegrityError as exc:
            raise Reject("fixture-conflict") from exc
        checkpoint("after-commit")
        return "committed" if still() else "unknown"
    def reconcile(self,approval,digest):
        if approval.live is not True:return "unknown"
        row=self.db.execute("SELECT 1 FROM spaces WHERE dest=? AND slot=? AND origin=? AND operation=? AND digest=? AND role=? AND visible=1",
                            (approval.dest,approval.slot,approval.origin,approval.operation,digest,approval.role)).fetchone()
        return "committed" if row else "unknown"

def make_model():
    return ArchiveModel()

