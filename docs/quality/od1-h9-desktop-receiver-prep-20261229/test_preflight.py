#!/usr/bin/env python3
"""Preflight and mechanical one-shot SQL read sentinels only; not full Rust or receipt verification."""
import argparse
import sqlite3
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import preflight

BASE_NS='android.manual.weight'
P='a'*64
OTHER='a'*63+'b'
INSTANCE='demo-01'
BID='h9-single-gram-fixture'

class Freeze(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root=Path(self.tmp.name)/'checkout'
        shutil.copytree(SNAPSHOT,self.root)
    def git(self,*args):
        return subprocess.check_output(['git','-C',str(self.root),*args],text=True,stderr=subprocess.DEVNULL).strip()
    def checkout(self,detach=True):
        self.git('init','--quiet')
        self.git('config','user.name','synthetic')
        self.git('config','user.email','synthetic@example.invalid')
        self.git('add','.')
        self.git('commit','-m','synthetic locked snapshot')
        sha=self.git('rev-parse','HEAD')
        if detach:self.git('checkout','--detach',sha)
        return sha
    def test_sources_and_native_method(self):
        self.assertEqual(len(preflight.verify_sources(self.root)),17)
        self.assertIn(preflight.METHOD.encode(),preflight.verify_test())
    def test_tampered_source_refused(self):
        file=self.root/'p1/core/src/ingest_ledger.rs'
        file.write_bytes(file.read_bytes()+b'// drift')
        with self.assertRaisesRegex(ValueError,'source mismatch'):preflight.verify_sources(self.root)
    def test_missing_source_refused(self):
        (self.root/'p1/core/src/r3_delivery.rs').unlink()
        with self.assertRaisesRegex(ValueError,'source mismatch'):preflight.verify_sources(self.root)
    def test_symlink_source_refused(self):
        file=self.root/'p1/core/src/r3_delivery.rs'; copy=file.with_suffix('.old')
        file.rename(copy);file.symlink_to(copy)
        with self.assertRaisesRegex(ValueError,'symlink'):preflight.verify_sources(self.root)
    def test_wrong_base_refused(self):
        self.checkout()
        with self.assertRaisesRegex(ValueError,'wrong source HEAD'):preflight.stage(self.root)
    def test_named_branch_refused(self):
        sha=self.checkout(False)
        with patch.object(preflight,'BASE',sha):
            with self.assertRaisesRegex(ValueError,'not detached'):preflight.stage(self.root)
    def test_dirty_refused(self):
        sha=self.checkout();(self.root/'dirty').write_bytes(b'x')
        with patch.object(preflight,'BASE',sha):
            with self.assertRaisesRegex(ValueError,'not clean'):preflight.stage(self.root)
    def test_exact_one_test_only_in_synthetic_checkout(self):
        sha=self.checkout()
        old=(self.root/preflight.DEST).read_bytes()
        with patch.object(preflight,'BASE',sha):
            mounted=preflight.stage(self.root)
        actual=(self.root/preflight.DEST).read_bytes()
        self.assertEqual(actual,old+b'\n'+preflight.verify_test())
        self.assertEqual(mounted,preflight.blob(actual))
        self.assertEqual(self.git('status','--porcelain=v1','--untracked-files=all').strip(),'M '+preflight.DEST.as_posix())
        with patch.object(preflight,'BASE',sha):
            with self.assertRaisesRegex(ValueError,'not clean'):preflight.stage(self.root)

class OriginalReadSQL(unittest.TestCase):
    def setUp(self):
        self.db=sqlite3.connect(':memory:')
        self.addCleanup(self.db.close)
        self.db.execute('PRAGMA foreign_keys=ON')
        ddl,self.consume,self.lookup=preflight.consume_sql(preflight.verify_sources(SNAPSHOT))
        for statement in ddl:self.db.execute(statement)
        self.db.commit()
    def insert(self,ns,instance=INSTANCE,bid=BID):
        # Shape sentinel only. This payload is not a verified original Rust
        # receipt, lacks head chain, and is never passed to device_counts.
        self.db.execute('INSERT INTO r2_receipt(ns,instance,bid,payload,digest,previous) VALUES(?,?,?,?,?,?)',
            (ns,instance,bid,'{}',bytes(32),bytes(32)))
    def yes(self,partition):
        return self.db.execute(self.consume,(':R3:'+partition+':*',)).fetchone()[0]
    def row_exists(self,partition,generation,ns=BASE_NS,instance=INSTANCE,bid=BID):
        return self.db.execute(self.lookup,(f':R3:{partition}:{generation}:{ns}',instance,bid)).fetchone() is not None
    def test_fresh_fixture_not_consumed(self):self.assertEqual(self.yes(P),0)
    def test_file_channel_row_not_partition_consumption(self):
        self.insert('fixture.scale')
        self.assertEqual(self.yes(P),0)
        self.assertFalse(self.row_exists(P,1))
    def test_one_shot_scope_is_generation_independent_while_exact_locator_is_not(self):
        self.insert(f':R3:{P}:1:{BASE_NS}')
        self.assertEqual(self.yes(P),1)
        self.assertTrue(self.row_exists(P,1))
        self.assertFalse(self.row_exists(P,2))
    def test_same_partition_different_namespace_does_not_create_receipt(self):
        self.insert(f':R3:{P}:1:fixture.scale')
        self.assertEqual(self.yes(P),1)
        self.assertFalse(self.row_exists(P,1))
        self.assertTrue(self.row_exists(P,1,ns='fixture.scale'))
    def test_wrong_partition_with_shared_prefix_stays_separate(self):
        self.insert(f':R3:{OTHER}:1:{BASE_NS}')
        self.assertEqual(self.yes(P),0)
        self.assertEqual(self.yes(OTHER),1)
        self.assertFalse(self.row_exists(P,1))
    def test_wrong_instance_and_batch_do_not_create_lookup(self):
        self.insert(f':R3:{P}:1:{BASE_NS}')
        self.assertEqual(self.yes(P),1)
        self.assertFalse(self.row_exists(P,1,instance='other'))
        self.assertFalse(self.row_exists(P,1,bid='other'))
    def test_consumption_not_persisted_when_transaction_rolls_back(self):
        self.db.execute('BEGIN')
        self.insert(f':R3:{P}:1:{BASE_NS}')
        self.assertEqual(self.yes(P),1)
        self.db.rollback()
        self.assertEqual(self.yes(P),0)
        self.assertFalse(self.row_exists(P,1))
    def test_read_queries_do_not_modify_shape_sentinels(self):
        self.insert(f':R3:{P}:1:{BASE_NS}')
        self.db.commit()
        before=self.db.serialize()
        self.db.execute('PRAGMA query_only=ON')
        self.assertEqual(self.yes(P),1);self.assertTrue(self.row_exists(P,1))
        self.assertEqual(self.db.serialize(),before)

if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('--snapshot',required=True,type=Path);SNAPSHOT=p.parse_args().snapshot
    print('Host sqlite '+sqlite3.sqlite_version+'; SQL row presence != valid receipt, no Rust/native result',flush=True)
    unittest.main(argv=[__file__],verbosity=2)
