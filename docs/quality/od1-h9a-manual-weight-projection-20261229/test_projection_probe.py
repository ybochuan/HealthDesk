"""Manual-weight projection intersection: independent synthetic tests, no wire or live authorization."""
import argparse
from datetime import datetime, timezone
import hashlib
import importlib.util
from pathlib import Path
import unittest
from projection_probe import compare

BASE = 'f50aacf25121cc007ac95fa923b6a50aa2444809'
PREP = '6f4a0a2306521e2f672ab6f0882a88e61808dc32'
PREFIX = 'docs/quality/od1-h9a-native-read-proof-20261229/'
def git_blob(data):
    return hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()
def setup_sources(snapshot):
    for line in Path(__file__).with_name('source-lock.tsv').read_text().splitlines():
        ref,path,expected=line.split('\t')
        if git_blob((snapshot/ref/path).read_bytes()) != expected:
            raise ValueError('Frozen source mismatch: '+path)
    def module(name, path):
        spec=importlib.util.spec_from_file_location(name,path)
        obj=importlib.util.module_from_spec(spec);spec.loader.exec_module(obj)
        return obj
    proof=module('frozen_proof',snapshot/PREP/PREFIX/'read_proof.py')
    oracle=module('frozen_r0',snapshot/BASE/'p0/verify_mobile_contract.py')
    oracle.packaged_zones()
    proof.SOURCES=proof.verify_sources(snapshot)
    proof.QUERIES={n:proof.query_for(proof.SOURCES[proof.JAVA+'WeightTables.java'],n) for n in ['record','revision','operation','history']}
    proof.QUERIES['blocked']=proof.query_for(proof.SOURCES[proof.JAVA+'OutboxTables.java'],'blocked')
    proof.QUERIES['member_read']=proof.query_for(proof.SOURCES[proof.JAVA+'MemberDatabase.java'],'read')
    proof.QUERIES['member_count']=proof.query_for(proof.SOURCES[proof.JAVA+'MemberDatabase.java'],'count')
    return proof,oracle

class TestIntersect(unittest.TestCase):
    def setUp(self):
        self.fixture=PROOF.Tests('test_full_original_fields')
        self.fixture.setUp()
        self.addCleanup(self.fixture.doCleanups)
    def evaluate(self,**fields):
        if fields:self.fixture.change(**fields)
        state, raw=self.fixture.inspect()
        captured=dict(raw) if raw is not None else None
        outcome=compare(state,raw,ORACLE)
        self.assertEqual(raw,captured, 'Native row witness was modified')
        return state,raw,outcome
    def time_fields(self, local_day, local_minute, zone, offset):
        from datetime import datetime,timedelta
        local=datetime.fromisoformat(local_day+'T'+local_minute)
        utc=(local-timedelta(minutes=offset)).replace(tzinfo=timezone.utc)
        return dict(day=local_day,time=local_minute,zone=zone,offsetMinutes=offset,instantMinute=int(utc.timestamp()//60))
    def test_gram_exact_raw(self):
        s,r,o=self.evaluate()
        self.assertEqual(s,'ROW_SHAPE_ONLY')
        self.assertEqual((r['value'],r['scale']),('61000.0',1))
        self.assertEqual(o,('PROJECTION_ONLY',{'date':'2026-12-29','kilograms':'61'}))
    def test_kg_trailing_zero_and_no_source_identifiers_in_view(self):
        _,r,o=self.evaluate(value='61.0000',unit='kg',scale=4)
        self.assertEqual((r['value'],r['scale']),('61.0000',4))
        self.assertEqual(o,('PROJECTION_ONLY',{'date':'2026-12-29','kilograms':'61'}))
        self.assertEqual(set(o[1]),{'date','kilograms'})
    def test_minimum_positive_fraction(self):
        self.assertEqual(self.evaluate(value='0.1',unit='g',scale=1)[2],('PROJECTION_ONLY',{'date':'2026-12-29','kilograms':'0.0001'}))
    def test_native_leading_zero_is_not_normalized_for_shared_subset(self):
        self.assertEqual(self.evaluate(value='061.0',unit='kg',scale=1)[2],('REVIEW_COMMON',None))
    def test_zero_not_measured_weight_subset(self):
        self.assertEqual(self.evaluate(value='0',unit='kg',scale=0)[2],('REVIEW_COMMON',None))
    def test_exact_upper_limit(self):
        self.assertEqual(self.evaluate(value='1000000.0',unit='g',scale=1)[2],('PROJECTION_ONLY',{'date':'2026-12-29','kilograms':'1000'}))
    def test_above_upper_limit(self):
        self.assertEqual(self.evaluate(value='1000000.1',unit='g',scale=1)[2],('REVIEW_COMMON',None))
    def test_kg_precision_native_limit(self):
        self.assertEqual(self.evaluate(value='61.00001',unit='kg',scale=5)[2],('REVIEW_NATIVE_VALUE',None))
    def test_gram_precision_native_limit(self):
        self.assertEqual(self.evaluate(value='61000.01',unit='g',scale=2)[2],('REVIEW_NATIVE_VALUE',None))
    def test_scale_disagreement(self):
        self.assertEqual(self.evaluate(scale=0)[2],('REVIEW_NATIVE_VALUE',None))
    def test_time_mismatch(self):
        self.assertEqual(self.evaluate(instantMinute=29975054)[2],('REVIEW_TIME',None))
    def test_zone_offset_mismatch(self):
        self.assertEqual(self.evaluate(**self.time_fields('2026-12-29','08:15','Asia/Shanghai',420))[2],('REVIEW_TIME',None))
    def test_dst_fold_earlier(self):
        self.assertEqual(self.evaluate(**self.time_fields('2026-11-01','01:30','America/New_York',-240))[2],('PROJECTION_ONLY',{'date':'2026-11-01','kilograms':'61'}))
    def test_dst_fold_later(self):
        self.assertEqual(self.evaluate(**self.time_fields('2026-11-01','01:30','America/New_York',-300))[2],('PROJECTION_ONLY',{'date':'2026-11-01','kilograms':'61'}))
    def test_dst_gap(self):
        self.assertEqual(self.evaluate(**self.time_fields('2026-03-08','02:30','America/New_York',-300))[2],('REVIEW_TIME',None))
    def test_unknown_zone(self):
        self.assertEqual(self.evaluate(zone='UNSUPPORTED_ZONE')[2],('REVIEW_TIME',None))
    def test_missing_or_forbidden_zone_no_fallback(self):
        _,r,_=self.evaluate()
        for zone in (None,'','localtime','right/UTC','posix/UTC'):
            with self.subTest(zone=zone):
                self.assertEqual(compare('ROW_SHAPE_ONLY',dict(r,zone=zone),ORACLE),('REVIEW_TIME',None))
    def test_original_save_time_not_used_for_projection(self):
        self.assertEqual(self.evaluate(savedAt=1798509999999)[2],('PROJECTION_ONLY',{'date':'2026-12-29','kilograms':'61'}))
    def test_same_display_different_raw_are_not_equated(self):
        _,a,va=self.evaluate(value='61000.0',unit='g',scale=1)
        second=dict(a,value='61.0000',unit='kg',scale=4,recordId='synthetic-other-record')
        self.assertEqual(va[0],'PROJECTION_ONLY')
        self.assertEqual(va,compare('ROW_SHAPE_ONLY',second,ORACLE))
        self.assertNotEqual((a['recordId'],a['value'],a['unit']), (second['recordId'],second['value'],second['unit']))
        # No dedup or fact ID emitted by projection comparison.
        self.assertEqual(set(va[1]),{'date','kilograms'})
    def test_legacy_outbox_never_reaches_view(self):
        self.fixture.old('CANCELLED')
        self.assertEqual(self.evaluate()[2],('REVIEW_SOURCE_ROW',None))
    def test_transient_native_reason_never_reaches_view(self):
        self.assertEqual(self.evaluate(reason='synthetic reason')[2],('REVIEW_SOURCE_ROW',None))
    def test_shape_without_raw_denied(self):
        self.assertEqual(compare('ROW_SHAPE_ONLY',None,ORACLE),('REVIEW_SOURCE_ROW',None))
if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--snapshot',type=Path,required=True)
    args=parser.parse_args()
    PROOF,ORACLE=setup_sources(args.snapshot)
    unittest.main(argv=[__file__],verbosity=2)
