"""B1 synthetic test oracle only, NOT Rust/native, storage, schema or authorization.
All hashes are model-only domain labels; they cannot validate a real FIT or SportRef.
"""
import datetime
import hashlib
import json
import re

class ProofRejected(ValueError):
    pass

def require(condition):
    if not condition:
        raise ProofRejected("synthetic proof rejected")

def pairs(items):
    obj={}
    for key,value in items:
        require(key not in obj)
        obj[key]=value
    return obj

def shape(obj, keys):
    require(type(obj) is dict and set(obj)==set(keys.split()))

def integer(value, minimum, maximum):
    require(type(value) is int and minimum<=value<=maximum)

def hash_text(value):
    require(type(value) is str and re.fullmatch(r"[0-9a-f]{64}",value) is not None)

def digest(obj):
    return hashlib.sha256(json.dumps(obj,sort_keys=True,separators=(",",":"),ensure_ascii=True,allow_nan=False).encode("ascii")).hexdigest()

def prove(ref_text,index,expected_owner):
    """Read-only single-session fixture proof, no persistent result or commit variant."""
    try:
        require(type(ref_text) is str and len(ref_text)<=4096)
        ref=json.loads(ref_text,object_pairs_hook=pairs,parse_constant=lambda _:require(False))
        shape(ref,"version source_id revision file_hash fact_hash projection_digest")
        integer(ref["version"],1,1)
        integer(ref["revision"],1,1)
        for key in ["source_id","file_hash","fact_hash","projection_digest"]: hash_text(ref[key])
        shape(index,"source fact chunks projection raw")
        source=index["source"]
        shape(source,"kind locator revision parser owner file source_id")
        require(source["kind"]=="FIT" and source["locator"]=="session/0")
        integer(source["revision"],1,1); integer(source["parser"],1,1)
        require(type(expected_owner) is list and len(expected_owner)==2 and all(type(v) is str and v.startswith("synthetic-") for v in expected_owner))
        require(source["owner"]==expected_owner)
        require(type(index["raw"]) is bytes and len(index["raw"])<=4096)
        require(source["file"]==ref["file_hash"]==hashlib.sha256(index["raw"]).hexdigest())
        require(source["source_id"]==ref["source_id"]==digest(["B1-test-source",{k:v for k,v in source.items() if k!="source_id"}]))
        fact=index["fact"]
        shape(fact,"session chunks")
        session=fact["session"]
        shape(session,"kind start_ms end_ms precision")
        require(session["kind"]=="RUN" and session["precision"]=="ms")
        integer(session["start_ms"],0,2**31); integer(session["end_ms"],session["start_ms"]+1,session["start_ms"]+604800000)
        duration=session["end_ms"]-session["start_ms"]
        chunks=index["chunks"]
        # This single known-HR specimen has chunks. Not a universal missing-data policy.
        require(type(chunks) is list and 1<=len(chunks)<=16)
        manifest=[]; prior=-1
        for number,chunk in enumerate(chunks):
            shape(chunk,"metric index codec points")
            require(chunk["metric"]=="HEART_RATE")
            integer(chunk["index"],number,number); integer(chunk["codec"],1,1)
            points=chunk["points"]
            require(type(points) is list and 1<=len(points)<=256)
            for point in points:
                require(type(point) is list and len(point)==2)
                integer(point[0],0,duration); require(point[0]>prior)
                integer(point[1],0,255); prior=point[0]
            manifest.append(digest(chunk))
        require(fact["chunks"]==manifest)
        require(ref["fact_hash"]==digest(["B1-test-fact",fact]))
        projection=index["projection"]
        shape(projection,"offset day rule")
        integer(projection["rule"],1,1); integer(projection["offset"],-840,840)
        start=datetime.datetime(1970,1,1,tzinfo=datetime.UTC)+datetime.timedelta(milliseconds=session["start_ms"],minutes=projection["offset"])
        require(projection["day"]==start.date().isoformat())
        require(ref["projection_digest"]==digest(["B1-test-projection",ref["source_id"],ref["fact_hash"],projection]))
        return "READPROOF_ONLY_PERSISTED_UNKNOWN"
    except (KeyError,TypeError,ValueError,OverflowError,RecursionError) as error:
        if isinstance(error,ProofRejected): raise
        raise ProofRejected("invalid synthetic fixture") from None
