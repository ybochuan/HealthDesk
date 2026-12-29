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
    # Staging has no marker or DDL so was outside the original inventory.
    staging = 'p1/core/src/staging.rs'
    original = git('show', BASE+':'+staging).splitlines(keepends=True)
    original[72:72] = [
        '                    #[cfg(all(test, feature = "sport-workbench-candidate"))]\n',
        '                    if vault.sport_fixture_enabled() && accounts::sport_member::recover(vault,db,&path,&dest,&key,name,&gate)? {continue;}\n',
    ]
    assert (ROOT/staging).read_text() == ''.join(original)
    # Pin both the complete candidate overlay and the exact original file
    # after removing only its reviewed insertions (zero-based, end exclusive).
    # lib.rs ranges are after removal of the existing sport_tests include.
    overlays = {
        'p1/core/src/accounts.rs': (
            '16812cf47a02cb4406527fb9dc9a0148a47fc87b910b43edecf6348089b395c3',
            [(455, 457), (505, 507), (718, 720), (899, 901), (941, 945)]),
        'p1/core/src/lib.rs': (
            '8f41c63b41b3f01d61d0717df47e05accf2499abaceaef0b02a6b6e33e18dd54',
            [(703, 710)]),
        'p1/core/src/family_backup.rs': (
            '72179f357f21b769b1658b16563b18c93d85c8849e9f627d2664dcb6be9913a7',
            [(194, 208), (209, 211), (447, 449), (453, 468), (469, 471), (485, 487),
             (518, 524), (526, 528), (537, 540), (551, 557), (558, 560), (613, 625)]),
        'p1/core/src/p4_weather/history.rs': (
            '6046ed5dcac5cb0c7fc4ba51658a611e834258045679a15d8bc6ddd7bb091816',
            [(1528, 1550)]),
        'p1/core/src/p4_weather_history.rs': (
            '69564b3432cf5d9fdf8cdaa04144e4cd801cb837b1a48657261aece8dd160c3c',
            [(64, 68)]),
        'p1/core/src/p4_weather_history/scope_v2.rs': (
            '06f7356b16f1bf5b205411359129cd4af2a95b72ea3070fc2427987d58780135',
            [(566, 570)]),
    }
    assert overlays.keys() <= data['evidence'].keys()
    for filename, record in data['evidence'].items():
        current = (ROOT/filename).read_bytes().replace(b'\r\n',b'\n')
        if filename == 'p1/core/src/lib.rs':
            current = current.replace(b'#[cfg(test)]\nmod sport_tests;\n',b'')
        if filename in overlays:
            expected, additions = overlays[filename]
            assert hashlib.sha256(current).hexdigest() == expected, filename
            lines = current.splitlines(keepends=True)
            for start, end in reversed(additions):
                del lines[start:end]
            current = b''.join(lines)
        if filename == activity:
            current = current.removesuffix(hook.encode())
        assert hashlib.sha256(current).hexdigest() == record['sha256'], filename
    assert live == data['handlers'] | {'sport_workbench_available':None}
    print(len(data['raw']), len(data['evidence']), len(live), sum(v is None for v in live.values()))
