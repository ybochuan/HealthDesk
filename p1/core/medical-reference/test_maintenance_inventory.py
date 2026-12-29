import copy, json, unittest, pathlib, hashlib
from maintenance_inventory import inventory
CAT=pathlib.Path(__file__).with_name('catalog.json')
RAW=CAT.read_bytes().replace(b"\r\n", b"\n")  # Frozen Git blob uses LF
BASE=json.loads(RAW)
class InventoryTests(unittest.TestCase):
    def test_exact_frozen_counts(self):
        self.assertEqual(hashlib.sha1(b'blob '+str(len(RAW)).encode()+b'\0'+RAW).hexdigest(),'f83bbc197c23899e39a7b74947315265439273b7')
        result=inventory(RAW)
        self.assertEqual(result['counts'],{'sources':34,'indicators':33,'sections':93,'rules':10,'webEditionSources':26,'explicitRuleSources':3})
        self.assertTrue(all(x['review']['checkedAtUtc'] is None for x in result['sources']))
    def test_sections_not_misattributed(self):
        result=inventory(RAW)
        self.assertEqual({x['review']['confirmedSourceIds'] for x in result['sections']},{None})
        self.assertEqual(len({x['key'] for x in result['sections']}),93)
        self.assertEqual(all(r['status']=='informational' for r in result['rules']),True)
    def test_reproducible_and_fingerprint_changes(self):
        self.assertEqual(inventory(RAW),inventory(RAW))
        changed=copy.deepcopy(BASE)
        changed['indicators'][0]['sections'][0]['bodyZh']+='改变'
        changed['indicators'][0]['sections'].append(copy.deepcopy(changed['indicators'][0]['sections'][1]))
        out=inventory(json.dumps(changed,ensure_ascii=False).encode())
        self.assertNotEqual(out['sections'][0]['contentSha256'],inventory(RAW)['sections'][0]['contentSha256'])
        self.assertEqual(out['sections'][1]['contentSha256'],inventory(RAW)['sections'][1]['contentSha256'])
        self.assertEqual(out['counts']['sections'],94)
    def test_reject_bad_references_and_rows(self):
        mutations=[
            lambda d:d['sources'].append(copy.deepcopy(d['sources'][0])),
            lambda d:d['indicators'][0]['sourceIds'].append('nonexistent'),
            lambda d:d['indicators'][0]['sourceIds'].append(d['indicators'][0]['sourceIds'][0]),
            lambda d:d['indicators'][0]['sections'][0].pop('bodyEn'),
            lambda d:d['indicators'][0]['rules'][0].update(sourceId='nlm-lipid'),
            lambda d:d['indicators'][0]['rules'][0].update(indicatorId='other'),
            lambda d:d['indicators'][0]['rules'].append(copy.deepcopy(d['indicators'][0]['rules'][0])),
        ]
        for i,mut in enumerate(mutations):
            with self.subTest(i=i):
                changed=copy.deepcopy(BASE);mut(changed)
                with self.assertRaises(ValueError): inventory(json.dumps(changed).encode())
    def test_duplicate_json_key_rejected(self):
        with self.assertRaises(ValueError): inventory(b'{"schemaVersion":1,"schemaVersion":1}')
if __name__=='__main__': unittest.main(verbosity=2)
