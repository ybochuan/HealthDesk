"""Test-only SQLite staging: synthetic in-memory data, no HealthDesk DB or protocol.

'Raw' strings in this module are opaque fixture evidence after the separate P2
typed eligibility gate. There is no decoder, sender, credential or durable ACK.
"""
from dataclasses import asdict, dataclass
from enum import Enum, auto
from hashlib import sha256
import json
import re
import sqlite3

TOKEN = re.compile(r"[A-Za-z0-9][A-Za-z0-9:._-]{0,95}")
KINDS = {"bp","spo2-point","spo2-series","bodyfat","temp","pulse-point",
         "pulse-series","sport-pulse-series","glucose-point","cgm-series"}
MAX_BYTES=2*1024*1024
MAX_REV=9_007_199_254_740_991

@dataclass(frozen=True)
class Scope:
    account:str;member:str;binding:str;provider:str;instance:str;issuer:str
@dataclass
class Holder:
    scope:Scope;epoch:int;generation:int;active:bool;principal:str='owner-A'
@dataclass(frozen=True)
class Fact:
    record_id:str;client:str;revision:int;kind:str;raw:str
@dataclass(frozen=True)
class Batch:
    scope:Scope;epoch:int;generation:int;group_id:str;facts:tuple
class AbortTrial(Exception): pass
class Denied(Exception): pass
class Outcome(Enum):
    DENIED=auto();REVIEW=auto();LOCAL_TEST_COMMIT=auto();SEEN=auto();UNKNOWN=auto()
def canon(value):
    return json.dumps(value,sort_keys=True,ensure_ascii=False,separators=(",",":"))
def scope_text(s):return canon(asdict(s))
def partition(s):return canon((s.account,s.member,s.binding))
def body(b):return canon(asdict(b))
def digest(text):return sha256(text.encode("utf-8")).hexdigest()
def tok(s):return isinstance(s,str) and TOKEN.fullmatch(s) is not None
def key(b):return (partition(b.scope),scope_text(b.scope),b.generation,b.group_id)
def valid(b):
    if type(b) is not Batch or type(b.facts) is not tuple or not (1<=len(b.facts)<=100):return False
    if not tok(b.group_id) or not all(map(tok,asdict(b.scope).values())):return False
    if type(b.epoch) is not int or type(b.generation) is not int or not(0<b.epoch<=2**32-1 and 0<b.generation<=2**32-1):return False
    seen=set();n=0
    for f in b.facts:
        if (type(f) is not Fact or not tok(f.record_id) or not tok(f.client) or f.record_id in seen or
            f.kind not in KINDS or type(f.revision) is not int or not 1<=f.revision<=MAX_REV or
            not isinstance(f.raw,str) or not f.raw):return False
        seen.add(f.record_id)
        try:n+=len(f.raw.encode("utf-8"))
        except UnicodeError:return False
        if n>MAX_BYTES:return False
    return len(body(b).encode("utf-8"))<=MAX_BYTES

ACCOUNT_DDL="""
CREATE TABLE test_binding (
 binding TEXT PRIMARY KEY, scope TEXT NOT NULL, epoch INTEGER NOT NULL,
 generation INTEGER NOT NULL, principal TEXT NOT NULL, active INTEGER NOT NULL CHECK(active IN (0,1)),
 one_time INTEGER NOT NULL CHECK(one_time IN (0,1))) STRICT;
CREATE TABLE test_route (package TEXT, route TEXT, target TEXT NOT NULL,
 PRIMARY KEY(package,route)) STRICT;
"""
MEMBER_DDL="""
CREATE TABLE test_owner(account TEXT NOT NULL, member TEXT NOT NULL) STRICT;
CREATE TABLE test_receipt(
 seq INTEGER PRIMARY KEY,part TEXT NOT NULL,scope TEXT NOT NULL,
 generation INTEGER NOT NULL,group_id TEXT NOT NULL,principal TEXT NOT NULL,body TEXT NOT NULL,
 digest TEXT NOT NULL,record_count INTEGER NOT NULL CHECK(record_count BETWEEN 1 AND 100),
 UNIQUE(part,scope,generation,group_id)) STRICT;
CREATE TABLE test_fact(
 seq INTEGER PRIMARY KEY,scope TEXT NOT NULL,record_id TEXT NOT NULL,client TEXT NOT NULL,
 revision INTEGER NOT NULL CHECK(revision BETWEEN 1 AND 9007199254740991),
 kind TEXT NOT NULL,raw TEXT NOT NULL,receipt INTEGER NOT NULL REFERENCES test_receipt(seq),
 UNIQUE(scope,record_id,revision)) STRICT;
CREATE TABLE test_receipt_item(
 receipt INTEGER REFERENCES test_receipt(seq),pos INTEGER NOT NULL, fact INTEGER NOT NULL REFERENCES test_fact(seq),
 PRIMARY KEY(receipt,pos)) STRICT;
CREATE TABLE test_head(id INTEGER PRIMARY KEY CHECK(id=1),
 receipts INTEGER NOT NULL CHECK(receipts>=0),facts INTEGER NOT NULL CHECK(facts>=0)) STRICT;
INSERT INTO test_head VALUES(1,0,0);
"""
def db():
    c=sqlite3.connect(":memory:",isolation_level=None)
    c.execute("PRAGMA foreign_keys=ON")
    return c
class ReviewDb:
    production_send=False # no transport or production entry point exists at all
    def __init__(self,account,member,principal='owner-A'):
        self.account_id,self.member_id,self.principal=account,member,principal
        self.account,self.member=db(),db()
        self.account.executescript(ACCOUNT_DDL)
        self.member.executescript(MEMBER_DDL)
        self.member.execute("INSERT INTO test_owner VALUES(?,?)",(account,member))
        self.pending=None
    def close(self):
        self.pending=None
        self.member.close();self.account.close()
    def authorize(self,holder,once):
        """Fixture-only new local grant resolver; never invoked by restore or batch."""
        if not holder.active or holder.principal!=self.principal or (holder.scope.account,holder.scope.member)!=(self.account_id,self.member_id):
            raise Denied()
        self.account.execute("""INSERT INTO test_binding VALUES(?,?,?,?,?,?,?) ON CONFLICT(binding) DO UPDATE SET
             scope=excluded.scope,epoch=excluded.epoch,generation=excluded.generation,principal=excluded.principal,active=1,one_time=excluded.one_time""",
             (holder.scope.binding,scope_text(holder.scope),holder.epoch,holder.generation,holder.principal,1,int(once)))
    def revoke(self,binding):
        self.account.execute("UPDATE test_binding SET active=0 WHERE binding=?",(binding,))
    def _authority(self,h,b):
        if (not h.active or h.principal!=self.principal or (self.account_id,self.member_id)!=(h.scope.account,h.scope.member) or
            (h.scope,h.epoch,h.generation)!=(b.scope,b.epoch,b.generation)):
            raise Denied()
        owner=self.member.execute("SELECT account,member FROM test_owner").fetchall()
        if owner!=[(h.scope.account,h.scope.member)]:raise Denied()
        row=self.account.execute("SELECT scope,epoch,generation,principal,active,one_time FROM test_binding WHERE binding=?",(h.scope.binding,)).fetchone()
        if row is None or row[:5]!=(scope_text(h.scope),h.epoch,h.generation,h.principal,1):raise Denied()
        return bool(row[5])
    def prepare(self,h,b):
        # A new local review invalidates old tickets. Preview is memory only.
        self.pending=None
        if not valid(b):return None
        try:self._authority(h,b)
        except (Denied,sqlite3.Error):return None
        t=object()
        self.pending=(t,b,body(b),digest(body(b)))
        return t
    def _state(self):
        r,f=self.member.execute("SELECT receipts,facts FROM test_head WHERE id=1").fetchone()
        real=(self.member.execute("SELECT COUNT(*) FROM test_receipt").fetchone()[0],
              self.member.execute("SELECT COUNT(*) FROM test_fact").fetchone()[0])
        v=self.member.execute("PRAGMA user_version").fetchone()[0]
        if (r,f)!=real or v!=int(r>0) or self.member.execute("PRAGMA foreign_key_check").fetchone():
            raise AbortTrial()
        return r,f,v
    def summary(self):
        return self._state()
    def raw_values(self):
        return tuple(x[0] for x in self.member.execute("SELECT raw FROM test_fact ORDER BY seq"))
    def snapshot(self):
        return (self.summary(),*(tuple(self.member.execute(f"SELECT * FROM {t} ORDER BY rowid"))
             for t in ("test_receipt","test_fact","test_receipt_item","test_head")))
    @staticmethod
    def _fact_tuple(f):return (f.record_id,f.client,f.revision,f.kind,f.raw)
    def _previous(self,b,raw,checksum,principal):
        row=self.member.execute("""SELECT seq,body,digest,record_count,principal FROM test_receipt
                                  WHERE part=? AND scope=? AND generation=? AND group_id=?""",key(b)).fetchone()
        if row is None:return None
        seq,prev,stored,count,actor=row
        if prev!=raw or stored!=checksum or digest(prev)!=stored or count!=len(b.facts) or actor!=principal:return Outcome.REVIEW
        items=self.member.execute("""SELECT i.pos,f.record_id,f.client,f.revision,f.kind,f.raw,f.scope
            FROM test_receipt_item i JOIN test_fact f ON i.fact=f.seq WHERE i.receipt=? ORDER BY i.pos""",(seq,)).fetchall()
        expected=[(pos,*self._fact_tuple(f),scope_text(b.scope)) for pos,f in enumerate(b.facts)]
        if items!=expected:return Outcome.REVIEW
        return Outcome.SEEN # inside local test only, not an ACK or permission
    def _plan(self,b):
        existing=[]
        for f in b.facts:
            old=self.member.execute("""SELECT seq,client,revision,kind,raw FROM test_fact WHERE scope=? AND record_id=?
                                       ORDER BY revision DESC LIMIT 1""",(scope_text(b.scope),f.record_id)).fetchone()
            if old is None:existing.append(None);continue
            seq,client,rev,kind,raw=old
            if client!=f.client or kind!=f.kind:raise AbortTrial()
            if rev==f.revision and raw==f.raw:existing.append(seq)
            elif f.revision>rev:existing.append(None)
            else:raise AbortTrial()
        return existing
    def confirm(self,h,ticket,hook=None):
        if self.pending is None or self.pending[0] is not ticket:return Outcome.DENIED
        _,b,raw,checksum=self.pending;self.pending=None # exact ticket is one use, even on failure
        hook=hook or (lambda phase:None)
        committed=False
        try:
            # R3-like authority lock remains held through the member commit.
            self.account.execute("BEGIN IMMEDIATE")
            once=self._authority(h,b)
            if not valid(b) or body(b)!=raw or digest(raw)!=checksum:raise Denied()
            self.member.execute("BEGIN IMMEDIATE")
            old_receipts,old_facts,_=self._state()
            replay=self._previous(b,raw,checksum,h.principal)
            if replay is not None:
                self._authority(h,b)
                return replay
            # A once grant consumes the stable native partition, NOT generation.
            # Native R3 derives consumption from an existing receipt, same as here.
            if once and self.member.execute("SELECT 1 FROM test_receipt WHERE part=? LIMIT 1",(partition(b.scope),)).fetchone():
                raise Denied()
            plan=self._plan(b)
            group=self.member.execute("""INSERT INTO test_receipt(part,scope,generation,group_id,principal,body,digest,record_count)
                 VALUES(?,?,?,?,?,?,?,?)""",(*key(b),h.principal,raw,checksum,len(b.facts))).lastrowid
            hook("after_receipt")
            inserted=0
            for index,(f,old_seq) in enumerate(zip(b.facts,plan)):
                seq=old_seq
                if seq is None:
                    seq=self.member.execute("""INSERT INTO test_fact(scope,record_id,client,revision,kind,raw,receipt)
                       VALUES(?,?,?,?,?,?,?)""",(scope_text(b.scope),*self._fact_tuple(f),group)).lastrowid
                    inserted+=1
                self.member.execute("INSERT INTO test_receipt_item VALUES(?,?,?)",(group,index,seq))
                if index==0:hook("after_first_fact")
            self.member.execute("UPDATE test_head SET receipts=?,facts=? WHERE id=1",(old_receipts+1,old_facts+inserted))
            self.member.execute("PRAGMA user_version=1") # synthetic marker only; NOT a production archive version
            hook("after_head")
            self._state()
            hook("before_commit")
            self._authority(h,b)
            self.member.commit()
            committed=True
            hook("after_commit")
            self._authority(h,b)
            return Outcome.LOCAL_TEST_COMMIT
        except Denied:
            return Outcome.UNKNOWN if committed else Outcome.DENIED
        except (sqlite3.Error,AbortTrial):
            return Outcome.UNKNOWN if committed else Outcome.REVIEW
        finally:
            if self.member.in_transaction:self.member.rollback()
            if self.account.in_transaction:self.account.rollback()
    def restore_snapshot(self,account,member,principal='owner-B'):
        """Synthetic historical copy only. Fresh owner account and empty grant/ticket state."""
        if account==self.account_id or member==self.member_id or principal==self.principal:raise Denied()
        restored=ReviewDb(account,member,principal)
        self.member.backup(restored.member)
        restored.member.execute("UPDATE test_owner SET account=?,member=?",(account,member))
        restored._state()
        return restored
    def reserve_file_target(self,package,slot,source,instance,target):
        """Separate account-side R2 routing intent after a trusted local selection."""
        routes=[canon(("slot",slot)),canon(("source",source,instance))]
        try:
            self.account.execute("BEGIN IMMEDIATE")
            for route in routes:
                found=self.account.execute("SELECT target FROM test_route WHERE package=? AND route=?",(package,route)).fetchone()
                if found is not None and found[0]!=target:return False
            for route in routes:
                self.account.execute("INSERT OR IGNORE INTO test_route VALUES(?,?,?)",(package,route,target))
            self.account.commit()
            return True
        finally:
            if self.account.in_transaction:self.account.rollback()

