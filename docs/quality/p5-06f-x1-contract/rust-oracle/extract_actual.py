"""Extract exact frozen pure B2 decoder spans, never compile Vault/IPC/crypto."""
from pathlib import Path
import argparse, hashlib, shutil
p=argparse.ArgumentParser()
p.add_argument("--repo",type=Path,required=True)
p.add_argument("--crate",type=Path,required=True)
a=p.parse_args()
source=a.repo/"p1/core/src/private_space/sexual_health.rs"
schema=a.repo/"p1/web/src/b2-schema.json"
lock=a.repo/"p1/core/Cargo.lock"
expected={
 source:"9cc35e646d90afe59043b5ced346cfa20f88881aa51f2e2ca75b685bc88839cd",
 schema:"5c1ef379e670d1272b1c4b92b14a7a97295179e4a850ec2a16b3b423c92ceac7",
 lock:"98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79",
}
for f,h in expected.items():
    assert hashlib.sha256(f.read_bytes()).hexdigest()==h,(f,"frozen source hash changed")
s=source.read_text(encoding="utf-8")
cut="impl Event {\n    fn seal_record("
start="    // The caller supplies the native local day, never a client-provided cutoff."
end="#[cfg(test)]"
assert s.count(cut)==s.count(start)==s.count(end)==1
a1=s.index(cut); a2=s.index(start); a3=s.index(end)
assert a1<a2<a3
head=s[:a1]                  # imports, struct, enums, schema, valid_details, summary_fields, date
body=s[a2:a3]                # decode method including impl-closing brace
assert body.strip().endswith("}")
pure=head+"impl Event {\n"+body
assert "fn seal_record" not in pure and "fn read_record" not in pure and "super::unseal(" not in pure
out=a.crate/"p1/core/src/private_space/sexual_health.rs"
out.parent.mkdir(parents=True,exist_ok=True);out.write_text(pure,encoding="utf-8")
schema_out=a.crate/"p1/web/src/b2-schema.json"
schema_out.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(schema,schema_out)
print("source spans",f"1..{s[:a1].count(chr(10))}",f"{s[:a2].count(chr(10))+1}..{s[:a3].count(chr(10))}")
print("exact spans plus impl wrapper SHA256",hashlib.sha256(pure.encode()).hexdigest())
