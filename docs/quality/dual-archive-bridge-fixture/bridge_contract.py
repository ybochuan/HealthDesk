"""Pure synthetic ordinary-archive + restore-bridge design exercise.
No Vault/Room, crypto, real identities, device grants, external data, DDL, IPC,
network, medical logic, actual wire protocol or production receipt. The fixture
ordinary field allowlist is not a business implementation. Native proofs below
are simulated inputs only; they must never be trusted in a real product."""
from copy import deepcopy

class Reject(Exception):pass

def need(ok):
    if not ok:raise Reject("unsupported")

def ordinary_archive(scope,source):
    # This tiny test namespace is explicitly new; neither existing scope is redefined.
    need(scope=="ordinary-vNext" and isinstance(source,dict))
    ordinary=("measurements","activities")
    need(set(source)<=set(ordinary)|{"private_excluded"})
    domains={}
    for key in ordinary:
        rows=source.get(key,[])
        need(isinstance(rows,list))
        # Positive fixture allowlist; never traverse excluded content or expose its presence.
        for row in rows:
            need(isinstance(row,dict) and set(row)=={"id","value"} and
                 all(isinstance(x,str) for x in row.values()))
        domains[key]=deepcopy(rows)
    return {"format":"ordinary-vNext","domains":domains}

KEYS=("partition","generation","namespace","instance","batch","digest","record")
def key_of(row):
    return tuple(row[k] for k in KEYS)
def restore_bridge(proof):
    need(isinstance(proof,dict))
    need(set(proof)=={"origin","target","manifest","mapping","verified","confirmed","receipts"})
    need(proof["verified"] is True and proof["confirmed"] is True)
    o=proof["origin"];target=proof["target"];mapping=proof["mapping"];manifest=proof["manifest"]
    need(isinstance(o,dict) and set(o)=={"space","subject","scope","source"} and o["scope"]=="ordinary-vNext")
    need(isinstance(target,str) and target and target!=o["space"] and isinstance(manifest,str) and manifest)
    need(isinstance(mapping,dict) and all(isinstance(x,str) and x for x in (*mapping.keys(),*mapping.values())))
    need(len(set(mapping.values()))==len(mapping))
    seen=set()
    for r in proof["receipts"]:
        need(set(r)==set(KEYS)|{"state"} and r["record"] in mapping.values() and r["state"] in ("committed","unknown"))
        # One receipt per synthetic batch; real groups keep separate fact links.
        key=(r['partition'],r['generation'],r['namespace'],r['instance'],r['batch'])
        need(key not in seen)
        seen.add(key)
    # This represents a native-owned verified mapping, not a callable public DTO.
    return {"origin":deepcopy(o),"target":target,"manifest":manifest,"mapping":deepcopy(mapping),
            "receipts":deepcopy(proof["receipts"]),"active_grants":(),"active_cursor":None}

def historical_receipt(bridge,owner,local_record,query,authorized):
    if authorized is not True or owner!=bridge.get("target"):return "unknown"
    try:
        old=bridge["mapping"][local_record]
        needle=key_of(query)
    except (KeyError,TypeError):return "unknown"
    if query["record"]!=old:return "unknown"
    for r in bridge["receipts"]:
        if key_of(r)==needle and r["state"]=="committed":
            return "historical-committed"  # NOT live/current ACK or a permission to send
    return "unknown"

class CursorModel:
    def __init__(self,**scope):
        self.identity=deepcopy(scope)
        self.cursor=None
        self.facts={}
        self.live=True
        self.terminal=False
    def stamp(self):
        return deepcopy(self.identity)
    def commit(self,stamp,expected,next_cursor,facts,fail=False):
        if self.live is not True or stamp!=self.identity or self.terminal or expected!=self.cursor:
            return "denied"
        if next_cursor is not None and (not isinstance(next_cursor,str) or not next_cursor or next_cursor==expected):
            return "denied"
        # Clone first: real endpoint must make all facts/receipt/cursor durable in
        # the same transaction. Here the model only checks visible state.
        staged=dict(self.facts)
        seen=set()
        for fact,rev,raw in facts:
            if not isinstance(fact,str) or not fact or type(rev) is not int or rev<=0 or not isinstance(raw,str):
                return "review-required"
            key=(fact,rev)
            if key in seen:return "review-required"
            seen.add(key)
            if key in staged:
                if staged[key]!=raw:return "review-required"
                continue
            prior=[r for f,r in staged if f==fact]
            if prior and rev<=max(prior):return "review-required"
            staged[key]=raw
        if fail:return "unknown"
        if not self.live or stamp!=self.identity:return "denied"
        self.facts,self.cursor,self.terminal=staged,next_cursor,next_cursor is None
        return "committed"

