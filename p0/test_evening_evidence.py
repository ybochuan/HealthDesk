import hashlib
from pathlib import Path
import tempfile
import unittest
from evening_evidence import capture

class EvidenceTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)
        self.apk=self.root/'app.apk'; self.apk.write_bytes(b'app fixture')
        self.test=self.root/'test.apk'; self.test.write_bytes(b'test fixture')
        self.log=self.root/'run.log'
        self.sha=hashlib.sha256(self.apk.read_bytes()).hexdigest()
        self.testsha=hashlib.sha256(self.test.read_bytes()).hexdigest()
    def run_capture(self,text,code=0,expected=3):
        self.log.write_text(text)
        return capture(self.log,self.apk,self.test,self.sha,self.testsha,code,expected)
    def test_matching_summary_and_digests(self):
        result=self.run_capture('...\nTime: 1.2\n\nOK (3 tests)\n')
        self.assertEqual(result['status'],'LOG_MATCHED')
        self.assertEqual(result['observed_count'],3)
        self.assertEqual(result['apk']['sha256'],self.sha)
        self.assertNotIn('Time:',str(result))
    def test_reject_zero_or_wrong_count_and_failure(self):
        for text in ['OK (0 tests)','OK (2 tests)','OK (3 tests)\nFAILURES!!!','INSTRUMENTATION_FAILED: fixture','OK (3 tests)\nOK (3 tests)']:
            self.assertEqual(self.run_capture(text)['status'],'BLOCKED')
        self.assertEqual(self.run_capture('OK (3 tests)',code=1)['status'],'BLOCKED')
    def test_changed_apk_is_not_same_run(self):
        self.apk.write_bytes(b'changed fixture')
        self.assertEqual(self.run_capture('OK (3 tests)')['status'],'BLOCKED')
    def test_one_test_and_no_log_contents(self):
        result=self.run_capture('synthetic secret placeholder\nOK (1 test)\n',expected=1)
        self.assertEqual(result['status'],'LOG_MATCHED')
        self.assertNotIn('secret placeholder',str(result))
    def test_app_and_test_must_be_distinct(self):
        self.log.write_text("OK (3 tests)")
        self.assertEqual(capture(self.log,self.apk,self.apk,self.sha,self.sha,0,3)["status"],"BLOCKED")

    def test_oversized_or_symlink_log_blocks(self):
        self.log.write_bytes(b'x'*(4*1024*1024+1))
        self.assertEqual(capture(self.log,self.apk,self.test,self.sha,self.testsha,0,3)['status'],'BLOCKED')
        self.log.unlink(); self.log.symlink_to(self.apk)
        self.assertEqual(capture(self.log,self.apk,self.test,self.sha,self.testsha,0,3)['status'],'BLOCKED')

if __name__=='__main__': unittest.main()
