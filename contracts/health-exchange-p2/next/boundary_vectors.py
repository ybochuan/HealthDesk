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
