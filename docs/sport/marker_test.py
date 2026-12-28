"""Run the real pure marker predicates and profile_schema guard outside Tauri."""
from inventory import ROOT
import subprocess, tempfile, re, json
from pathlib import Path

src = ROOT/'p1/core/src'
def predicate(file, name):
    body = (src/file).read_text()
    return re.search(r'fn '+name+r'\(raw: i64\) -> bool \{.*?\n\}',body,re.S)[0]

profile = (src/'lib.rs').read_text().split('fn profile_schema(',1)[1]
guard = profile.split('} else if ',1)[1].split(' {',1)[0]
member = (src/'member_records.rs').read_text()
base = member.split('Ok(if ',1)[1].split('{',1)[0]
present = member.split('if present != ',1)[1].split(' {',1)[0]
raw = json.loads(Path(__file__).with_name('legacy-contract.json').read_text())['raw']
with tempfile.TemporaryDirectory() as d:
    test = Path(d)/'markers.rs'
    test.write_text('mod ingest_ledger { use super::*; }\n'.replace('use super::*;', '\n'.join(
        'pub '+predicate('ingest_ledger.rs',n) for n in ('marked','device_marked','manual_marked'))) +
        predicate('cabinet_links.rs','marked')+f'''
fn main() {{
  for v in (-1i64..=6400).chain([i64::MIN,i64::MAX]) {{
    let valid = {raw}.contains(&v);
    assert_eq!(!({guard}),valid,"raw {{v}}");
    let flagged = valid && v >= 11;
    assert_eq!({base},flagged);
    assert_eq!({present},flagged && v/100 & 1 != 0);
    assert_eq!(marked(v),flagged && v/100 & 2 != 0);
    assert_eq!(ingest_ledger::marked(v),flagged && v/100 & 4 != 0);
    assert_eq!(ingest_ledger::device_marked(v),flagged && v/100 & 8 != 0);
    assert_eq!(ingest_ledger::manual_marked(v),flagged && v/100 & 16 != 0);
  }}
}}
''')
    exe = Path(d)/'markers'
    subprocess.run(['rustc','--edition=2021',test,'-o',exe],check=True)
    subprocess.run([exe],check=True)
    print('6404 raw values checked against extracted guards')
