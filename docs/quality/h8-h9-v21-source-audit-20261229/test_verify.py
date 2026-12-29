"""Negative controls for the saved static evidence verifier (not product tests)."""
import copy
import csv
import json
import unittest
from verify import ROOT, verify

class StaticEvidenceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.meta = json.loads((ROOT / "audit.json").read_text())
        with (ROOT / "source-recheck.tsv").open() as file:
            cls.rows = list(csv.DictReader(file, delimiter="\t"))
    def test_static_capture(self):
        verify(copy.deepcopy(self.meta), copy.deepcopy(self.rows))
    def check_reject(self, modify):
        meta, rows = copy.deepcopy(self.meta), copy.deepcopy(self.rows)
        modify(meta, rows)
        with self.assertRaises(ValueError):
            verify(meta, rows)
    def test_hash_mismatch(self):
        self.check_reject(lambda m,r:r[0].update(observed_blob="0"*40))
    def test_missing_row(self):
        self.check_reject(lambda m,r:r.pop())
    def test_duplicate_reference(self):
        self.check_reject(lambda m,r:r.__setitem__(1,r[0]))
    def test_product_drift(self):
        self.check_reject(lambda m,r:m["main_diff"]["files"][0].update(filename="mobile/android/app/build.gradle.kts"))
    def test_false_native_pass(self):
        self.check_reject(lambda m,r:m.update(runtime_tests_executed_in_this_recheck=1))
    def test_production_send_enabled(self):
        self.check_reject(lambda m,r:m["registry"].update(domain_send=1))
    def test_future_vector_miscount(self):
        self.check_reject(lambda m,r:m["registry"].update(vectors_not_run=39))

if __name__ == "__main__":
    unittest.main()
