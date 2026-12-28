"""Linux-only verification harness. No changes to production dependencies or source."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
CORE = ROOT/'p1/core'
V = ROOT/'fixtures/sport-contract/v1'

def run(*cmd, **kw):
    return subprocess.run(cmd, check=True, **kw)

with tempfile.TemporaryDirectory(prefix='sd01-') as work:
    d = Path(work)
    generated = run(sys.executable,'-B',V/'encode.py',d,capture_output=True)
    if generated.stdout != (V/'fixtures.sha256').read_bytes():
        raise ValueError('unexpected synthetic fixture manifest')
    manifest = d/'Cargo.toml'
    shutil.copy(CORE/'Cargo.lock',d)
    if sys.argv[1:] in (['--library'],['--slice'],['--legacy']):
        # For native regression only. Keep the actual library, SQLCipher and tests.
        # Do not use this build to certify shell, OCR, packaging or release behavior.
        text = (CORE/'Cargo.toml').read_text()
        text = '\n'.join(line for line in text.splitlines() if not line.startswith('tauri'))
        text = text.replace('[lib]',f'[lib]\npath="{CORE}/src/lib.rs"')
        manifest.write_text(text.replace('download-binaries','load-dynamic')+'\n')
        flags = ['--features','sport-workbench-candidate'] if '--library' not in sys.argv else []
        if '--legacy' in sys.argv:
            from legacy_probe import check
            check(ROOT, d, manifest, flags)
            sys.exit(0)
        for name in ('activity::','sport_tests::'):
            run('cargo','test','--manifest-path',manifest,'--lib',*flags,name,
                env={**os.environ,'SPORT_FIXTURES':work})
    elif not sys.argv[1:]:
        manifest.write_text(f'''[package]
name="sport-contract-test"
version="0.1.0"
edition="2021"
[features]
sport-workbench-candidate=[]
[dependencies]
sha2="=0.11.3"
[[test]]
name="sport_contract"
path="{CORE}/tests/sport_contract.rs"
''')
        run('cargo','test','--manifest-path',manifest,'--features','sport-workbench-candidate',
            env={**os.environ,'SPORT_FIXTURES':work})
    else:
        raise SystemExit('expected no arguments, --library, --slice or --legacy')
