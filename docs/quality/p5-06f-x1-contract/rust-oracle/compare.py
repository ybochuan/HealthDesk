"""Compare actual Rust payload parser output and the independently compiled candidate.
The older 469 expectations were all actually verified by Kotlin X1; this run
does not count that earlier test again. New edge cases use both live outputs.
"""
import argparse,json,pathlib
p=argparse.ArgumentParser()
p.add_argument("--old-vectors",type=pathlib.Path,required=True)
p.add_argument("--old-rust",type=pathlib.Path,required=True)
p.add_argument("--edge-vectors",type=pathlib.Path,required=True)
p.add_argument("--edge-rust",type=pathlib.Path,required=True)
p.add_argument("--edge-kotlin",type=pathlib.Path,required=True)
p.add_argument("--divergences",type=pathlib.Path)
a=p.parse_args()
def read_times(path):
    out={}
    for line in path.read_text().splitlines():
        id,state,projection=line.split("\t")
        assert id not in out and state in ("0","1","SKIP") and projection in ("1","0","-")
        out[id]=(state,projection)
    return out
older=json.loads(a.old_vectors.read_text())["validation"]
edges=json.loads(a.edge_vectors.read_text())["validation"]
old_rust=read_times(a.old_rust);edge_rust=read_times(a.edge_rust);edge_kt=read_times(a.edge_kotlin)
assert set(old_rust)=={v["id"] for v in older}
assert set(edge_rust)==set(edge_kt)=={v["id"] for v in edges}
diffs={}
projection_errors=[];unexpected_kt=[];skips=[]
for kind,rows,rust,kotlin in [("old",older,old_rust,None),("edge",edges,edge_rust,edge_kt)]:
    for v in rows:
        i=v["id"];r,rp=rust[i]
        k,kp=(str(int(v["expected"])), "1" if v["expected"] else "-") if kotlin is None else kotlin[i]
        if k!=str(int(v["expected"])):unexpected_kt.append((kind,i,k,v["expected"]))
        if rp=="0" or kp=="0":projection_errors.append((kind,i,rp,kp))
        if r=="SKIP":
            assert v["contract"]!="b2-desktop-event-v15/1" or v["mode"] not in ("new","legacy-fixture-read")
            assert k=="0"
            skips.append((kind,i));continue
        assert r in ("1","0") and k in ("1","0")
        if r!=k:diffs[(kind,i)]=(r,k)
print("actual Rust comparable older",len(older)-sum(k=="old" for k,_ in skips),"of",len(older))
print("actual both-edge comparable",len(edges)-sum(k=="edge" for k,_ in skips),"of",len(edges))
print("wrapper-only SKIP",len(skips),skips)
print("unexpected Kotlin edge expectations",unexpected_kt)
print("projection errors",projection_errors)
print("differential disagreements",len(diffs))
for (kind,i),(r,k) in sorted(diffs.items()):
    print(kind,i,"Rust",r,"Kotlin",k)
assert not unexpected_kt and not projection_errors
if a.divergences is None:
    assert not diffs,"strict equivalence hypothesis rejected; investigate source behavior"
else:
    declared={}
    for line in a.divergences.read_text().splitlines():
        if not line or line.startswith("#"):continue
        kind,id,r,k,why=line.split("\t")
        assert why and (r,k)==("1","0"),"only explicit legacy-wider differences qualify; never widen candidate"
        assert (kind,id) not in declared
        declared[(kind,id)]=(r,k)
    assert diffs==declared,("unexpected parser change; review",diffs,declared)
    print("explicit legacy-wider differences",len(declared),"; all other comparable judgments agree")
