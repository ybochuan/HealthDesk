"""T02 test-only review model. Not native Accounts/Vault, no production picker or FIT parser.

Only explicit synthetic fixture handles are read. No network, SQLite, product
profile, storage, user credentials, consent receipt, operation or IPC exists.
"""
from dataclasses import dataclass,asdict,replace
from hashlib import sha256
import json
import uuid

MAX_BYTES=4*1024*1024
STAGED_MAX=16*1024*1024
TICKET_MAX=20
TTL=300
def sha(raw):return sha256(raw).hexdigest()
def canonical(x):return json.dumps(x,sort_keys=True,separators=(",",":")).encode("utf-8")
def wipe(b):b[:]=b"\0"*len(b) # only this mutable fixture buffer; not a claim of runtime zeroization
@dataclass(frozen=True)
class Session:
    account:str;operator:str;member:str;epoch:int;token:str;lease:int;generation:int;deadline:int
@dataclass(frozen=True)
class Proof:
    session:Session;started:int;expires:int
@dataclass
class Selection:
    proof:Proof;handle:object;fixture_tag:object;reads:int=0
    def read_once(self):
        if self.reads:raise ValueError("already selected")
        self.reads+=1
        return bytearray(self.handle.read(MAX_BYTES+1))
class FixtureNative:
    """Deterministic analogue of native owner, not actual credentials or clocks."""
    def __init__(self):
        self.now=0;self.current=None;self.generation=1;self.serial=0
        self._fixture_tag=object()
    def open(self,account,operator,member,epoch,idle_remaining=900):
        self.serial+=1
        self.current=Session(account,operator,member,epoch,"synthetic-token-"+str(self.serial),
                             self.serial,self.generation,self.now+idle_remaining)
        return self.current
    def capture(self,token):
        c=self.current
        if c is None or c.token!=token or c.generation!=self.generation or self.now>=c.deadline:
            return None
        return Proof(c,self.now,min(c.deadline,self.now+TTL))
    def alive(self,p):
        c=self.current;s=p.session
        return (c is not None and
                (c.account,c.operator,c.member,c.epoch,c.token,c.lease,c.generation)==
                (s.account,s.operator,s.member,s.epoch,s.token,s.lease,s.generation) and
                self.generation==s.generation and
                p.started<=self.now<p.expires and self.now<c.deadline)
    def select(self,token,handle):
        p=self.capture(token)
        if p is None or not callable(getattr(handle,"read",None)):return None
        # Test owner has opened this explicit file handle in a synthetic temp root.
        # This object is not a real OS picker or file capability.
        return Selection(p,handle,self._fixture_tag)
    def advance(self,seconds):
        self.now+=seconds
    def touch(self):
        if self.current is not None and self.capture(self.current.token) is not None:
            self.current=replace(self.current,deadline=self.now+900)
    def invalidate_os(self):
        # Analogous to generation invalidation independent of Accounts mutex.
        self.generation+=1
def fixture_parse(raw):
    # Deliberately no real FIT credits. The marker is synthetic, not a parser profile.
    if not 15<=len(raw)<=MAX_BYTES or not raw.startswith(b"FIT-fixture:"):return None
    file_hash=sha(raw)
    day="unknown" if raw==b"FIT-fixture:unknown-day" else "confirmed-utc"
    facts={"file_hash":file_hash,"locator":"synthetic:0","parser":"fixture-v1",
           "projection":"fixture-display-v1","day":day}
    facts["fact_hash"]=sha(canonical(facts))
    return facts
@dataclass(frozen=True)
class Preview:
    ticket:str
    file_hash:str
    approval_digest:str
    ready:bool
@dataclass
class Pending:
    proof:Proof
    raw:bytearray
    facts:dict
    approval_digest:str
class Stage:
    """Only positive output is an ephemeral synthetic review eligibility check."""
    def __init__(self,native):
        self.native=native;self.pending={}
    @property
    def count(self):return len(self.pending)
    @property
    def bytes_held(self):return sum(len(p.raw) for p in self.pending.values())
    def _remove(self,ticket):
        p=self.pending.pop(ticket,None)
        if p is not None:wipe(p.raw)
    def clear(self):
        for t in list(self.pending):self._remove(t)
    def sweep(self):
        # Fixture invocation represents a lifecycle/watchdog call, not a real timer.
        for t,p in list(self.pending.items()):
            if not self.native.alive(p.proof):self._remove(t)
    def _approval(self,ticket,proof,facts):
        # This is a short-lived review binding, NOT durable source identity/receipt.
        return sha(canonical({"ticket":ticket,"authority":asdict(proof),"facts":facts}))
    def _capacity(self,size):
        return self.count<TICKET_MAX and self.bytes_held+size<=STAGED_MAX
    def preview(self,token,selection,hook=None):
        if (type(selection) is not Selection or selection.fixture_tag is not self.native._fixture_tag or
            selection.proof.session.token!=token or not self.native.alive(selection.proof)):
            return None # no file read or ticket lookup for an unverified selection
        self.sweep()
        if self.count>=TICKET_MAX or self.bytes_held>=STAGED_MAX:return None
        hook=hook or (lambda phase:None)
        raw=None;owned=False;ticket=None
        try:
            raw=selection.read_once()
            hook("after_read")
            if not self.native.alive(selection.proof) or not self._capacity(len(raw)):return None
            facts=fixture_parse(raw)
            if facts is None:return None
            hook("after_parse")
            self.sweep()
            # Must be checked after parsing again: a different completion may
            # fill the budget or invalidate the old member while work is outside the lock.
            if not self.native.alive(selection.proof) or not self._capacity(len(raw)):return None
            ticket=uuid.uuid4().hex
            approval=self._approval(ticket,selection.proof,facts)
            self.pending[ticket]=Pending(selection.proof,raw,facts,approval);owned=True
            hook("after_stage")
            if ticket not in self.pending or not self.native.alive(selection.proof):
                self._remove(ticket);return None
            return Preview(ticket,facts["file_hash"],approval,facts["day"]=="confirmed-utc")
        except Exception: # fixture-only worker/error boundary, no raw error returned
            if ticket is not None:self._remove(ticket)
            return None
        finally:
            if raw is not None and not owned:wipe(raw)
    def _lookup(self,token,ticket):
        if self.native.capture(token) is None:return None # deny before local lookup
        p=self.pending.get(ticket)
        if p is None or p.proof.session.token!=token or not self.native.alive(p.proof):
            self.sweep();return None
        return p
    def cancel(self,token,ticket):
        if self._lookup(token,ticket) is None:return False
        self._remove(ticket);return True
    def review(self,token,ticket,approval,day,hook=None):
        p=self._lookup(token,ticket)
        if p is None:return False
        # This is only an explicit test eligibility check; no transaction/operation.
        # An exact local attempt consumes the ephemeral preview, even on mismatch.
        self.pending.pop(ticket)
        try:
            fresh=fixture_parse(p.raw)
            if fresh is None or fresh!=p.facts:return False
            if day!="confirmed-utc" or p.facts["day"]!=day:return False
            if approval!=p.approval_digest or self._approval(ticket,p.proof,fresh)!=approval:return False
            if hook:hook("before_review_delivery")
            return self.native.alive(p.proof)
        except Exception: # fixture-only failure maps to no review, never to success
            return False
        finally:wipe(p.raw)
    # The following test-only fault probes never appear in a view or public entry.
    def _test_raw(self,t):return bytes(self.pending[t].raw)
    def _test_buffer(self,t):return self.pending[t].raw
    def _test_corrupt(self,t,field):
        p=self.pending[t]
        if field=="bytes":p.raw[0]^=1
        else:p.facts[field]="mismatched"

