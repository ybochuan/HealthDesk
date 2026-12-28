"""Generate large synthetic rows from small checked-in vectors; never reads real data."""
import csv
import datetime as dt
from pathlib import Path
import sys

src, out = map(Path,sys.argv[1:])
for name in ("golden","negative"):
    with (src/(name+".tsv")).open(encoding="utf-8",newline="") as inp:
        r=csv.DictReader(inp,delimiter="\t")
        rows=list(r)
        header=r.fieldnames
    with (out/(name+".tsv")).open("w",encoding="utf-8",newline="") as dest:
        w=csv.DictWriter(dest,fieldnames=header,delimiter="\t",lineterminator="\n")
        w.writeheader();w.writerows(rows)
        with (src/"golden.tsv").open(encoding="utf-8",newline="") as inp:
            template=next(x for x in csv.DictReader(inp,delimiter="\t") if x["case"]=="cgm-series")
        a=dt.datetime(2026,12,1,8,0,0)
        def timestamp(v):return v.isoformat(timespec="milliseconds")+"Z"
        def sample(i):
            t=timestamp(a+dt.timedelta(milliseconds=i))
            return f"s{i},{t},28800,-,100.00,mg/dL,valid"
        prefix=";".join(sample(i) for i in range(4096))
        def emit(case,samples,expect):
            w.writerow(dict(template,case=case,samples=samples,expected=expect+("|false" if expect.startswith("DENIED|") else "|true")+"|false|false"))
        if name=="golden":
            emit("cgm-4096-points-accepted",prefix,"ACCEPT|CGM_SERIES")
        else:
            emit("cgm-4097-all-inside-denied",prefix+";"+sample(4096),"DENIED|REDACTED")
            outside="tail,"+template["end"]+",28800,-,100.00,mg/dL,valid"
            emit("cgm-4097-with-outside-tail-denied",prefix+";"+outside,"DENIED|REDACTED")
            emit("cgm-4096-with-outside-tail-denied",prefix.rsplit(";",1)[0]+";"+outside,"DENIED|REDACTED")
            # Same byte boundaries as repaired P2a. Unknown quality is preserved,
            # but only after the entire supplied series has proved inspectable.
            def padded(i, size, character="x"):
                stem=sample(i).rsplit(",",1)[0]+","
                remaining=size-len(stem.encode("utf-8"))
                width=len(character.encode("utf-8"))
                return stem + character*(remaining//width) + "x"*(remaining%width)
            emit("p2b-single-byte-limit", padded(0, 512), "REVIEW|-")
            emit("p2b-single-byte-limit-plus-one", padded(0, 513), "DENIED|REDACTED")
            emit("p2b-utf8-byte-limit", padded(0, 512, "测"), "REVIEW|-")
            emit("p2b-utf8-byte-limit-plus-one", padded(0, 513, "测"), "DENIED|REDACTED")
            # 4096 * 511 + 4095 separators is one byte below 2 MiB.
            near=";".join(padded(i, 511) for i in range(4096))
            emit("p2b-series-byte-limit", near+"x", "REVIEW|-")
            # Raise two distinct 511-byte samples to 512, without crossing any point window.
            over=";".join(padded(i,512 if i<2 else 511) for i in range(4096))
            emit("p2b-series-byte-limit-plus-one", over, "DENIED|REDACTED")
