"""Generate a synthetic, unverified R2 .hdi file for the three-slot acceptance case."""
import base64
import copy
import hashlib
import json
import sys
from pathlib import Path

FIXTURE = Path(__file__).resolve().parents[1] / 'fixtures/mobile-ingest-r0/golden.json'

def encode_batch(batch):
    raw = json.dumps(batch, ensure_ascii=False, separators=(',', ':')).encode('utf-8')
    return {'sha256': hashlib.sha256(raw).hexdigest(), 'r0_base64': base64.b64encode(raw).decode('ascii')}


def make_package():
    template = next(x['batch'] for x in json.loads(FIXTURE.read_text(encoding='utf-8')) if x['id'] == 'weight')
    groups = []
    for idx, (alias, mode, instance) in enumerate([
        ('Synthetic delegate A', 'delegate', 'synthetic-a'),
        ('Synthetic delegate B', 'delegate', 'synthetic-b'),
        ('Synthetic own A', 'self', 'synthetic-own-a'),
    ], 1):
        batch = copy.deepcopy(template)
        batch['batch_id'] = f'family-batch-{idx}'
        batch['source'].update(instance=instance, channel='file')
        batch['events'][0]['identity']['external_id'] = f'synthetic-observation-{idx}'
        groups.append({'local_slot_id': f'{idx:032x}', 'alias_hint': alias, 'claimed_mode': mode, 'batches': [encode_batch(batch)]})
    return {'envelope_version': 1, 'package_id': 'a35f1009fbcd44bd8953b092ace74230', 'groups': groups}


if __name__ == '__main__':
    if len(sys.argv) != 2 or not sys.argv[1].endswith('.hdi'):
        raise SystemExit('Usage: python generate.py <new-synthetic-file.hdi>')
    # Never overwrite an existing file, even at an explicitly provided path.
    with open(sys.argv[1], 'x', encoding='utf-8', newline='\n') as out:
        json.dump(make_package(), out, ensure_ascii=False, indent=2)
        out.write('\n')
