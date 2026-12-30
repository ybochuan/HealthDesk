"""Run at repository root. The frozen app, codec, old suites and workflows stay untouched."""
from pathlib import Path
from subprocess import check_output

parent = 'ea72aa33c07a81dbc1c488b6919adacf7e743496'
folder = 'docs/quality/06c4-batch-local/'
def git(*args):
    return check_output(['git', *args]).decode().splitlines()

files = git('diff', '--name-only', parent) + git('ls-files', '--others', '--exclude-standard')
assert files and all(f.startswith(folder) for f in files), files
src = Path('mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care')
assert 'IMPORT' not in (src/'LifeRules.kt').read_text()
assert 'out.writeInt(1)' in (src/'LifeCodec.kt').read_text()
assert 'MAX_BYTES=8192' in (src/'LifeCodec.kt').read_text()
assert '-o "$out/LifeRules.kt"' in Path(folder,'check.sh').read_text()
print('Only C4 test fixtures and evidence changed. Android and v1 remain frozen.')
