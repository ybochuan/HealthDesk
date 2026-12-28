"""Exact native pure episode validator and ordinary projection, plus Moment; no SQLite/Vault."""
from pathlib import Path
import hashlib,sys
src=Path(sys.argv[1])/"p1/core/src";dst=Path(sys.argv[2]);dst.mkdir(parents=True,exist_ok=True)
def locked(name,sha):
 b=(src/name).read_bytes();assert hashlib.sha1(b"blob "+str(len(b)).encode()+b"\0"+b).hexdigest()==sha,name
 return b.decode().splitlines(keepends=True)
def cut(x,a,b):return "".join(x[a-1:b])
e=locked("episode.rs","2eabae5a3bff9fac5f0bbd6a53642a207678aee5")
s=locked("sleep.rs","a8c74313a18da79295b99c644f31aa005da5ede9")
l=locked("lib.rs","d8ac3b8dd06542d61a5595350cf2402e427cb7d6")
locked("error_codes.rs","038197f73672e71e8eb88962a2181987099b89b4")
(dst/"episode_slice.rs").write_text(cut(e,2,253))
(dst/"sleep_slice.rs").write_text(cut(s,9,35))
(dst/"base_slice.rs").write_text(cut(l,132,132)+cut(l,216,218))
(dst/"error_codes.rs").write_bytes((src/"error_codes.rs").read_bytes())
print("Exact episode 2..253 (check/validate/ordinary_export_records), sleep Moment 9..35, result/is_id, error codes; no database")
