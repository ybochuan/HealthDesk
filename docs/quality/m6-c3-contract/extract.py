"""Exact production pure slices; no Vault/SQLCipher/session authority."""
from pathlib import Path
import hashlib,sys
root=Path(sys.argv[1])/"p1/core/src"; out=Path(sys.argv[2]);out.mkdir(parents=True,exist_ok=True)
def locked(name,sha):
 raw=(root/name).read_bytes();assert hashlib.sha1(b"blob "+str(len(raw)).encode()+b"\0"+raw).hexdigest()==sha,name
 return raw.decode().splitlines(keepends=True)
def cut(x,a,b):return "".join(x[a-1:b])
meals=locked("meals.rs","0506b70f4bc4fa459e1ec1dec121e4e3bc4f2c58")
life=locked("lifestyle.rs","b67b4699cd46fd9ffd39e15d83309cc874709aeb")
oral=locked("oral.rs","7a30f97144db4677fb5f4b2751e560499fa3e707")
lib=locked("lib.rs","d8ac3b8dd06542d61a5595350cf2402e427cb7d6")
locked("error_codes.rs","038197f73672e71e8eb88962a2181987099b89b4")
(out/"meal_slice.rs").write_text(cut(meals,3,248))
(out/"meal_calendar.rs").write_text("{\n"+cut(meals,253,267)+"    days\n}\n")
(out/"life_slice.rs").write_text(cut(life,3,254))
(out/"oral_slice.rs").write_text(cut(oral,6,21)+cut(oral,109,115))
(out/"base_slice.rs").write_text(cut(lib,132,132)+cut(lib,216,218))
(out/"error_codes.rs").write_bytes((root/"error_codes.rs").read_bytes())
print("Exact Rust meals 3..248 and calendar expression 253..267; life 3..254; actual OralDay, result/is_id; no storage")
