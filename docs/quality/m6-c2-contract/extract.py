"""Extract actual, frozen pure desktop types, validator, and history/calendar.
Do not instantiate Vault, rusqlite, accounts, shared cabinet or OS authority."""
from pathlib import Path
import hashlib,sys
root=Path(sys.argv[1])
out=Path(sys.argv[2])
out.mkdir(parents=True,exist_ok=True)
def lines(name,sha):
    p=root/"p1/core/src"/name
    raw=p.read_bytes()
    assert hashlib.sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()==sha,name
    return raw.decode().splitlines(keepends=True)
def cut(xs,a,b):return "".join(xs[a-1:b])
oral=lines("oral.rs","7a30f97144db4677fb5f4b2751e560499fa3e707")
lib=lines("lib.rs","d8ac3b8dd06542d61a5595350cf2402e427cb7d6")
lines("error_codes.rs","038197f73672e71e8eb88962a2181987099b89b4")
(out/"error_codes.rs").write_bytes((root/"p1/core/src/error_codes.rs").read_bytes())
(out/"oral_slice.rs").write_text(cut(oral,3,115)+cut(oral,125,208))
(out/"base_slice.rs").write_text(cut(lib,132,132)+cut(lib,216,218))
print("Exact Rust oral source 3..115,125..208 + lib 132,216..218 + full error codes; no DB/guard")
