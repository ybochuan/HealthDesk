"""Exact report pure validators/metadata projection + digest-envelope; no actual report files or DB."""
from pathlib import Path
import hashlib,sys
src=Path(sys.argv[1])/"p1/core/src";out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
def locked(name,sha):
 b=(src/name).read_bytes();assert hashlib.sha1(b"blob "+str(len(b)).encode()+b"\0"+b).hexdigest()==sha,name
 return b.decode().splitlines(keepends=True)
def cut(x,a,b):return "".join(x[a-1:b])
r=locked("reports.rs","54664a30a950fea68c48ca49d57b60936f403abd")
l=locked("lib.rs","d8ac3b8dd06542d61a5595350cf2402e427cb7d6")
locked("error_codes.rs","038197f73672e71e8eb88962a2181987099b89b4")
(out/"reports_slice.rs").write_text(cut(r,2,3)+cut(r,7,62)+cut(r,69,215))
(out/"base_slice.rs").write_text(cut(l,132,132)+cut(l,216,218)+cut(l,222,230))
(out/"error_codes.rs").write_bytes((src/"error_codes.rs").read_bytes())
print("Exact reports.rs 2..3,7..62,69..215; lib decimal/is_id/result and error_codes; no DB/actual media")
