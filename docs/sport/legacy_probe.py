"""Independent Linux baseline executable, using the original Vault::unlock."""
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile

BASE = '60c81e0c5292b1539a0c7206244ca6dab2437584'


def executable(cmd, name):
    output = subprocess.check_output([*cmd, '--message-format=json-render-diagnostics'])
    paths = [row['executable'] for row in map(json.loads, output.splitlines())
             if row.get('executable') and row['target']['name'] == name]
    path, = paths
    return Path(path).resolve()


def check(root, work, manifest, flags):
    old = work / 'baseline'
    old.mkdir()
    files = subprocess.check_output([
        'git', 'archive', BASE, 'p1/core/src', 'p1/core/medical-reference',
        'p1/core/Cargo.toml', 'p1/core/Cargo.lock'], cwd=root)
    with tarfile.open(fileobj=io.BytesIO(files)) as archive:
        archive.extractall(old, filter='data')
    core = old / 'p1/core'
    shutil.copytree(root / 'p1/core/models', core / 'models')
    shutil.copy(core / 'Cargo.lock', old)
    shutil.copy(root / 'docs/sport/legacy_probe.rs', old)
    text = (core / 'Cargo.toml').read_text()
    text = '\n'.join(line for line in text.splitlines() if not line.startswith('tauri'))
    text = text.replace('[lib]', '[lib]\npath="p1/core/src/lib.rs"')
    frozen = old / 'Cargo.toml'
    frozen.write_text(text.replace('download-binaries', 'load-dynamic') +
                      '\n[[bin]]\nname="legacy_probe"\npath="legacy_probe.rs"\n')
    reader = executable(['cargo', 'build', '--manifest-path', frozen,
                         '--bin', 'legacy_probe'], 'legacy_probe')
    writer = executable(['cargo', 'test', '--manifest-path', manifest, '--lib',
                         *flags, '--no-run'], 'healthdesk')
    for phase, code in [('before', 81), ('after', 82)]:
        folder = work / phase
        folder.mkdir()
        child = subprocess.run([
            writer, '--exact', 'activity::sport_slice::tests::xml_process_exit_at_commit_boundary',
            '--nocapture'], stdout=subprocess.PIPE, env={
                **os.environ, 'TMPDIR': str(folder), 'SPORT_FIXTURES': str(work),
                'HEALTHDESK_SD02_TEST_EXIT': phase})
        if child.returncode != code:
            raise RuntimeError('writer missed requested exit boundary')
        line, = [line for line in child.stdout.splitlines() if line.startswith(b'SD02 ')]
        _, profile, password, _ = line.split()
        vault, = folder.glob('sd02-synthetic-*')
        db = vault / 'profiles' / (profile.decode('ascii') + '.db')
        before = db.read_bytes()
        subprocess.run([reader], cwd=vault, check=True,
                       input=b' '.join([profile, password, phase.encode()]))
        if phase == 'after' and db.read_bytes() != before:
            raise RuntimeError('old reader changed committed database')
        print(BASE, phase, 'OK')

    for case in ('mixed_family_roundtrip', 'weather::w12_scoped_mixed_family'):
        parent = work / case.split('::')[-1]
        parent.mkdir()
        family_probe(parent, work, writer, reader, case)


def family_probe(parent, work, writer, reader, case):
    folder = parent / 'sd02-legacy-family'
    folder.mkdir()
    child = subprocess.run([
        writer, '--exact', 'activity::sport_slice::account::' + case],
        env={**os.environ, 'TMPDIR': str(folder), 'SPORT_FIXTURES': str(work),
             'HEALTHDESK_SD02_FAMILY_PROBE': 'frozen-reader'})
    if child.returncode != 83:
        raise RuntimeError('writer did not leave a verified family archive')
    archive, = folder.glob('sd02-accounts-*/accounts/*/family-backups/*.hdfamily')
    shutil.copyfile(archive, folder / 'input.hdfamily')
    single, = folder.glob('sd02-accounts-*/accounts/*/backups/*.hdb')
    shutil.copyfile(single, folder / 'input.hdb')
    (folder / 'family-id').write_text(archive.stem)
    subprocess.run([reader], cwd=folder, check=True, env={
        **os.environ, 'HEALTHDESK_SD02_READER_CASE': case})
    print(BASE, case, 'single member rejection OK')
    print(BASE, case, 'family rejection OK')
