#!/usr/bin/env python3
"""Mock packet fixtures only. Never runs Cargo, native exe, toolchain or device."""
from pathlib import Path
import json
import tempfile
import hashlib
import unittest
import struct
from copy import deepcopy
import host_plan as h

def write_json(path,obj):path.write_text(json.dumps(obj,sort_keys=True,indent=2)+'\n',encoding='utf-8')
def freeze(staged=False):
    b=h.source_lock()
    if staged:b[h.TEST_PATH]=h.STAGED_BLOB
    return {'head':h.BASE,'tree':h.TREE,'branch':'HEAD','status':(' M '+h.TEST_PATH if staged else ''),
        'blobs':b,'cargo_lock_sha256':h.LOCK_SHA,'cargo_manifest_sha256':h.CARGO_SHA,
        'test_sha256':h.STAGED_SHA if staged else '5f44c7ec8ef4e04cd83aafb8b1adb9f2e3901d5974d5aaeb77693be0578726b3'}

class Test(unittest.TestCase):
    def setUp(self):
        self.t=tempfile.TemporaryDirectory();self.addCleanup(self.t.cleanup)
        self.root=Path(self.t.name).resolve()
        self.plan=h.plan('fixture-0001','synthetic-fixture')
        self.r=h.template('fixture-0001','synthetic-fixture')
        p=self.plan;r=self.r
        self.path=p['target_dir']+'/'+h.TARGET+'/debug/deps/healthdesk-0123456789abcdef.exe'
        self.target={'name':'healthdesk','kind':['lib'],'crate_types':['rlib'],'src_path':p['checkout']+'/p1/core/src/lib.rs'}
        self.pkgid='path+file:///D:/mock#healthdesk@0.1.0'
        self.metadata={'target_directory':p['target_dir'],'packages':[{'name':'healthdesk','version':'0.1.0','id':self.pkgid,
            'manifest_path':p['checkout']+'/p1/core/Cargo.toml','targets':[self.target]}]}
        self.artifact={'reason':'compiler-artifact','package_id':self.pkgid,'target':self.target,'profile':{'test':True,'debug_assertions':True},
            'features':[],'fresh':False,'executable':self.path,'filenames':[self.path]}
        self.finish={'reason':'build-finished','success':True}
        self.test_lines=['running 1 test',f'test {h.TEST} ... ok','test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 123 filtered out; finished in 0.01s']
        r.update({'stage_exit':0,'metadata_exit':0,'test_exit':0,'stage_argv':p['stage_argv'],'metadata_argv':p['metadata_argv'],
            'test_argv':p['test_argv'],'environment':p['required_env'],'gates':{k:True for k in r['gates']},
            'tools':{'rustc_sha256':'1'*64,'cargo_sha256':'2'*64},'source_before':freeze(),'source_staged':freeze(True),
            'source_after':freeze(True),'pinned_ocr':h.MODELS,'bundle_sha256':h.bundle_lock(),'artifact_path':self.path})
        (self.root/'rustc.txt').write_text('rustc 1.101.0 (synthetic test)\nhost: '+h.TARGET+'\nrelease: 1.101.0\n')
        (self.root/'cargo.txt').write_text('cargo 1.101.0 (synthetic test)\nhost: '+h.TARGET+'\nrelease: 1.101.0\n')
        (self.root/'preflight.log').write_text('Appended one test to exact detached checkout; staged test Git blob '+h.STAGED_BLOB+'; native compiled/run 0/0\n')
        # Fabricated PE header explicitly SYNTHETIC. Never launch.
        pe=bytearray(512);pe[:2]=b'MZ';struct.pack_into('<I',pe,60,64);pe[64:68]=b'PE\0\0'
        struct.pack_into('<H',pe,68,0x8664);struct.pack_into('<H',pe,86,0x0002);struct.pack_into('<H',pe,88,0x20b)
        (self.root/'receiver-test.exe').write_bytes(pe)
        self.flush()
    def flush(self):
        write_json(self.root/'plan.json',self.plan)
        write_json(self.root/'metadata.json',self.metadata)
        (self.root/'cargo-stdout.log').write_text('\n'.join([json.dumps(self.artifact),json.dumps(self.finish),*self.test_lines])+'\n')
        (self.root/'cargo-stderr.log').write_text('    Running unittests src\\lib.rs ('+self.path+')\n')
        self.seal()
    def seal(self):
        self.r['files']=h.packet_hashes(self.root);self.r['plan_sha256']=h.sha_file(self.root/'plan.json')
        write_json(self.root/'receipt.json',self.r)
    def verify(self):return h.verify_packet(self.root,'synthetic-fixture')
    def blocked(self,reason):
        with self.assertRaisesRegex(ValueError,reason):self.verify()
    def test_complete_synthetic_report_never_native(self):
        r=self.verify(); self.assertEqual(r['result'],'SYNTHETIC_FIXTURE_ONLY')
        self.assertEqual(r['native_acceptance'],'NOT_ESTABLISHED_BY_CHECKER')
        self.assertEqual(r['lane_id'],'desktop-r3-receiver')
        self.assertEqual(r['packet_index_sha256'],h.sha_file(self.root/'receipt.json'))
        self.assertEqual(r['artifact_sha256'],h.sha_file(self.root/'receiver-test.exe'))
        with self.assertRaisesRegex(ValueError,'mode mismatch'):h.verify_packet(self.root,'windows-native-reported')
    def test_template_not_evidence(self):
        t=h.template('test-8901','windows-native-reported')
        self.assertIsNone(t['test_exit']);self.assertTrue(all(v is None for v in t['gates'].values()))
    def test_wrong_exit_refused(self):
        self.r['test_exit']=101;self.seal();self.blocked('nonzero')
    def test_wrong_method_even_zero_exit_refused(self):
        self.test_lines[1]='test r3_delivery::tests::unrelated ... ok';self.flush();self.blocked('test identity')
    def test_zero_tests_even_zero_exit_refused(self):
        self.test_lines[0]='running 0 tests';self.flush();self.blocked('test count')
    def test_failed_summary_refused(self):
        self.test_lines[2]=self.test_lines[2].replace('0 failed','1 failed');self.flush();self.blocked('test summary')
    def test_stale_artifact_refused(self):
        self.artifact['fresh']=True;self.flush();self.blocked('stale artifact')
    def test_unexpected_features_refused(self):
        self.artifact['features']=['mobile-r3-candidate'];self.flush();self.blocked('features')
    def test_wrong_artifact_path_refused(self):
        self.r['artifact_path']=self.path.replace('fixture-0001','fixture-9999');self.seal();self.blocked('path mismatch')
    def test_changed_source_after_refused(self):
        self.r['source_after']['blobs'][h.TEST_PATH]='0'*40;self.seal();self.blocked('source blobs drift')
    def test_wrong_branch_refused(self):
        self.r['source_before']['branch']='main';self.seal();self.blocked('attached branch')
    def test_unapproved_gate_refused(self):
        self.r['gates']['isolated_network']=False;self.seal();self.blocked('isolation gate')
    def test_wrong_arch_artifact_refused(self):
        pe=bytearray((self.root/'receiver-test.exe').read_bytes());struct.pack_into('<H',pe,68,0xAA64)
        (self.root/'receiver-test.exe').write_bytes(pe);self.seal();self.blocked('AMD64')
    def test_changed_log_hash_refused(self):
        p=self.root/'cargo-stdout.log';p.write_text(p.read_text()+'tamper\n');self.blocked('digest or size')
    def test_wrong_actual_run_path_refused(self):
        p=self.root/'cargo-stderr.log';p.write_text(' Running unittests src\\lib.rs ('+self.path.replace('fixture-0001','fixture-9999')+')\n')
        self.seal();self.blocked('actual run path')
    def test_ambiguous_build_finished_refused(self):
        self.test_lines.insert(0,json.dumps(self.finish));self.flush();self.blocked('Cargo build record after build-finished')
    def test_test_output_before_build_refused(self):
        p=self.root/'cargo-stdout.log';p.write_text('running 1 test\n'+p.read_text());self.seal();self.blocked('test output before build-finished')
    def test_duplicate_receipt_key_refused(self):
        p=self.root/'receipt.json';p.write_text(p.read_text().replace('"mode":','"mode":"synthetic-fixture","mode":'))
        self.blocked('duplicate JSON key')
    def test_invalid_plan_no_path_escape(self):
        with self.assertRaises(ValueError):h.plan('../other','windows-native-reported')
    def test_wrong_ocr_lock_refused(self):
        self.r['pinned_ocr']={};self.seal();self.blocked('pinned OCR')
    def test_symlink_packet_artifact_refused(self):
        p=self.root/'receiver-test.exe';q=self.root/'old-test.exe';p.rename(q);p.symlink_to(q)
        self.blocked('invalid packet file')

if __name__=='__main__':unittest.main(verbosity=2)
