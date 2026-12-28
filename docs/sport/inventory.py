"""Freeze source evidence from a specific Git tree. No profile access."""
import hashlib, json, re, subprocess, sys, tomllib
from pathlib import Path

BASE = '60c81e0c5292b1539a0c7206244ca6dab2437584'
ROOT = Path(__file__).resolve().parents[2]
def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT).decode()

def commands(src):
    assert src.count('tauri::generate_handler![') == 1
    body = src.split('tauri::generate_handler![')[1].split('])')[0]
    result = {}
    while body.strip():
        m = re.match(r'\s*(?:#\[cfg\(([^\]]+)\)\]\s*)?([\w:]+)\s*(?:,|$)', body)
        assert m, body[:100]
        cfg, name = m.groups()
        assert name not in result
        result[name] = cfg
        body = body[m.end():]
    return result

def inventory():
    paths = git('ls-tree','-r','--name-only',BASE,'p1/core/src').splitlines()
    evidence = {}
    for path in paths:
        if not path.endswith(('.rs','.sql')):
            continue
        src = git('show',BASE+':'+path)
        hits = [i for i,line in enumerate(src.splitlines(),1) if re.search(
            r'user_version|set_base\(|base_version\(|CREATE\s+(?:UNIQUE\s+)?(?:TABLE|INDEX|VIEW|TRIGGER)|ALTER TABLE|DROP TABLE|include_str!.*sql',line,re.I)]
        if hits:
            evidence[path] = dict(sha256=hashlib.sha256(src.encode()).hexdigest(), lines=hits,
                objects=sorted(set(re.findall(r'CREATE\s+(?:UNIQUE\s+)?(?:TABLE|INDEX|VIEW|TRIGGER)\s+(?:IF NOT EXISTS\s+)?(\w+)',src,re.I))))
    raw = list(range(1,11))+[m+c+i+b for i in (0,400,1200,2800)
        for c in (0,200) for m in (0,100) for b in range(11,16)]
    return dict(base=BASE, raw=raw, evidence=evidence,
        handlers=commands(git('show',BASE+':p1/core/src/main.rs')))

if __name__ == '__main__':
    path = Path(__file__).with_name('legacy-contract.json')
    data = inventory()
    if sys.argv[1:] == ['--freeze']:
        path.write_text(json.dumps(data,indent=2)+'\n')
    assert data == json.loads(path.read_text())
    core = ROOT/'p1/core'
    main = (core/'src/main.rs').read_text()
    live = commands(main)
    features = tomllib.loads((core/'Cargo.toml').read_text())['features']
    candidate = 'sport-workbench-candidate'
    assert features[candidate] == []
    assert all(candidate not in values for values in features.values())
    body = main.split('fn sport_workbench_available(',1)[1].split('{',1)[1].split('}',1)[0]
    assert ''.join(body.split()) == 'window.label()==MAIN_WINDOW&&cfg!(feature="sport-workbench-candidate")'
    assert not git('diff', BASE, '--', 'p1/core/capabilities','p1/core/Cargo.lock',
                   'p1/core/src/activity','p1/web/src')
    # Preserve every original byte. Only the exact, doubly gated test hook may follow.
    hook = ('\n#[cfg(all(test, feature = "sport-workbench-candidate"))]\n'
            '#[path = "../tests/sport/slice.rs"]\nmod sport_slice;\n')
    activity = 'p1/core/src/activity.rs'
    assert (ROOT/activity).read_text() == git('show',BASE+':'+activity) + hook
    for filename, record in data['evidence'].items():
        current = (ROOT/filename).read_bytes().replace(b'\r\n',b'\n')
        if filename == 'p1/core/src/lib.rs':
            current = current.replace(b'#[cfg(test)]\nmod sport_tests;\n',b'')
        if filename == activity:
            current = current.removesuffix(hook.encode())
        assert hashlib.sha256(current).hexdigest() == record['sha256'], filename
    assert live == data['handlers'] | {'sport_workbench_available':None}
    print(len(data['raw']), len(data['evidence']), len(live), sum(v is None for v in live.values()))
