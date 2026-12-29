"""Linux-only verification harness. No changes to production dependencies or source."""
import hashlib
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
    if sys.argv[1:] in (['--library'],['--slice'],['--legacy'],['--continuity']):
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
        if '--continuity' in sys.argv:
            # Several cases spawn current_exe(). Keep a private executable for
            # the whole run, independent of later cargo builds in the same target.
            from legacy_probe import executable
            built = executable(['cargo', 'test', '--manifest-path', manifest,
                                '--lib', *flags, '--no-run'], 'healthdesk')
            runner = d / 'continuity'
            shutil.copy2(built, runner)
            digest = hashlib.sha256(runner.read_bytes()).hexdigest()
            print('continuity SHA256', digest, flush=True)
            run(runner, '--test-threads=2', 'activity::sport_slice::account::weather::',
                env={**os.environ, 'SPORT_FIXTURES': work})
            run(runner, '--test-threads=2', 'activity::', 'sport_tests::', 'sleep::',
                'accounts::family_backup::family_budget_tests', 'accounts::family_backup_tests::',
                's3c_family_mixed_scope_no_silent_fallback_and_isolated_members',
                'w12_s3b3_ordinary_both_explicit_scopes_rebuild_real_core',
                'w12_s3b3_wrong_scope_stale_source_and_member_revocation_never_publish',
                's3c_member_explicit_health_only_restore_keeps_original_and_rejects_full',
                's3c_durable_receipt_full_archive_can_explicitly_restore_health_after_relogin',
                env={**os.environ, 'SPORT_FIXTURES': work})
            run(runner, '--test-threads=2', 'w12_',
                env={**os.environ, 'SPORT_FIXTURES': work})
            if hashlib.sha256(runner.read_bytes()).hexdigest() != digest:
                raise ValueError('continuity executable changed')
            print('continuity unchanged', digest, flush=True)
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
        raise SystemExit('expected no arguments, --library, --slice, --legacy or --continuity')
