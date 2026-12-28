"""Test-only mutation: remove exactly the three examined guards in a temp copy.
Never modify the committed test candidate or any product source."""
import argparse,pathlib
p=argparse.ArgumentParser()
p.add_argument("--source",type=pathlib.Path,required=True)
p.add_argument("--out",type=pathlib.Path,required=True)
a=p.parse_args()
assert a.source.resolve()!=a.out.resolve()
text=a.source.read_text(encoding="utf-8")
mutations=[
("ledger[key(owner.scope)]?.get(receipt.intent.operation)===receipt","true"),
("!plan.targetIsEmpty||rowVersion(owner)!=0L||","!plan.targetIsEmpty||"),
("||plan.manifestDigest!=intent.digest||","||"),
]
for before,after in mutations:
    assert text.count(before)==1,before
    text=text.replace(before,after)
a.out.write_text(text,encoding="utf-8")
