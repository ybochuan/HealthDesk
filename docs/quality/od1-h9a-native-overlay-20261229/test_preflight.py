#!/usr/bin/env python3
"""Actual host tests for preflight/isolated staging only, not Android tests."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import preflight

class Tests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root=Path(self.tmp.name)/'fixture'
        shutil.copytree(SNAPSHOT,self.root)

    def git(self,*args):
        return subprocess.check_output(['git','-C',str(self.root),*args],text=True,stderr=subprocess.DEVNULL).strip()

    def synthetic_checkout(self, detach=True):
        self.git('init','--quiet')
        self.git('config','user.name','Synthetic Test')
        self.git('config','user.email','synthetic@example.invalid')
        self.git('add','.')
        self.git('commit','-m','synthetic fixture')
        sha=self.git('rev-parse','HEAD')
        if detach: self.git('checkout','--detach',sha)
        return sha

    def test_actual_frozen_source_hashes(self):
        self.assertEqual(preflight.verify_sources(self.root),25)

    def test_tampered_source_rejected(self):
        p=self.root/'mobile/android/app/build.gradle'
        p.write_bytes(p.read_bytes()+b'// drift')
        with self.assertRaisesRegex(ValueError,'source mismatch'):
            preflight.verify_sources(self.root)

    def test_missing_source_rejected(self):
        (self.root/'mobile/android/app/build.gradle').unlink()
        with self.assertRaisesRegex(ValueError,'source mismatch'):
            preflight.verify_sources(self.root)

    def test_link_rejected_even_if_same_bytes(self):
        p=self.root/'mobile/android/app/build.gradle'
        saved=p.with_suffix('.original')
        p.rename(saved)
        p.symlink_to(saved)
        with self.assertRaisesRegex(ValueError,'symlink'):
            preflight.verify_sources(self.root)

    def test_method_inventory(self):
        self.assertEqual(preflight.verify_test(),9)

    def test_missing_guest_guard_refused(self):
        fake=self.root/'test.kt'
        fake.write_text(preflight.TEST.read_text().replace('users.isSystemUser && !users.isManagedProfile','true'))
        with patch.object(preflight,'TEST',fake):
            with self.assertRaisesRegex(ValueError,'guest/zone guard'):
                preflight.verify_test()

    def test_arbitrary_process_refused(self):
        fake=self.root/'test.kt'
        fake.write_text(preflight.TEST.read_text().replace('ProcessBuilder("/system/bin/getprop","ro.boot.qemu.avd_name")',
                                                           'ProcessBuilder("/system/bin/getprop","ro.product.model")'))
        with patch.object(preflight,'TEST',fake):
            with self.assertRaisesRegex(ValueError,'fixed read-only guest property guard'):
                preflight.verify_test()

    def test_removed_zone_alias_refusal_detected(self):
        fake=self.root/'test.kt'
        fake.write_text(preflight.TEST.read_text().replace('!zone.startsWith("right/") && !zone.startsWith("posix/")','true'))
        with patch.object(preflight,'TEST',fake):
            with self.assertRaisesRegex(ValueError,'guest/zone guard'): preflight.verify_test()

    def test_wrong_checkout_baseline(self):
        self.synthetic_checkout()
        with self.assertRaisesRegex(ValueError,'wrong checkout base'):
            preflight.stage(self.root)
        self.assertFalse((self.root/preflight.DEST).exists())

    def test_branch_not_detached(self):
        sha=self.synthetic_checkout(False)
        with patch.object(preflight,'BASE',sha):
            with self.assertRaisesRegex(ValueError,'not detached'): preflight.stage(self.root)
        self.assertFalse((self.root/preflight.DEST).exists())

    def test_dirty_checkout_rejected(self):
        sha=self.synthetic_checkout()
        (self.root/'extra.txt').write_text('synthetic dirt')
        with patch.object(preflight,'BASE',sha):
            with self.assertRaisesRegex(ValueError,'not clean'): preflight.stage(self.root)
        self.assertFalse((self.root/preflight.DEST).exists())

    def test_isolated_stage_one_test_only(self):
        # Stage mechanics are exercised on a synthetic checkout; production
        # BASE constant and 25 real source hash checks remain independent.
        sha=self.synthetic_checkout()
        with patch.object(preflight,'BASE',sha):
            count,methods,digest=preflight.stage(self.root)
            self.assertEqual((count,methods),(25,9))
            self.assertEqual(digest,preflight.blob(preflight.TEST))
        self.assertEqual(self.git('status','--porcelain=v1','--untracked-files=all'),
                         '?? '+preflight.DEST.as_posix())
        self.assertEqual(preflight.verify_sources(self.root),25)

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--snapshot',required=True,type=Path)
    SNAPSHOT=parser.parse_args().snapshot
    unittest.main(argv=[__file__],verbosity=2)
