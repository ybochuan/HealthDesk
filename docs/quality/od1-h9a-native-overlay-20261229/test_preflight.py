#!/usr/bin/env python3
"""Actual host tests for preflight/isolated staging only, not Android tests."""
import argparse
import os, re, stat
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import preflight

def clean_git_env():
    # Never inherit a Git repository pointer, config injection or object/index path.
    # Discard names only; do not inspect or disclose their former values.
    env={key:val for key,val in os.environ.items() if not key.upper().startswith("GIT_")}
    env.update(GIT_CONFIG_NOSYSTEM="1",GIT_CONFIG_GLOBAL=os.devnull,LC_ALL="C",LANG="C")
    return env

def plain(path):
    meta=path.lstat()
    if path.is_symlink() or getattr(meta,"st_file_attributes",0)&getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0):
        raise ValueError("symlink/reparse path rejected")
    return meta

def plain_ancestors(path):
    for item in (path,*path.parents):
        if not stat.S_ISDIR(plain(item).st_mode):
            raise ValueError("not an ordinary directory")

def no_git_repo(path):
    plain_ancestors(path)
    if any((item/".git").exists() or (item/".git").is_symlink() for item in (path,*path.parents)):
        raise ValueError("snapshot/fixture belongs to Git repository")
    result=subprocess.run(["git","-C",str(path),"rev-parse","--show-toplevel"],env=clean_git_env(),
                          capture_output=True,text=True)
    if result.returncode!=128 or "not a git repository" not in result.stderr.lower():
        raise ValueError("cannot prove path is outside Git repository")

def validate_snapshot(snapshot):
    snapshot=Path(snapshot).absolute()
    no_git_repo(snapshot)
    expected=set()
    for line in preflight.LOCK.read_text().splitlines():
        rel,digest=line.split("\t")
        path=Path(rel)
        if path.is_absolute() or not rel.startswith("mobile/android/") or any(part.lower() in (".git",".","..") for part in path.parts) or not re.fullmatch("[0-9a-f]{40}",digest):
            raise ValueError("invalid snapshot whitelist")
        expected.add(path.as_posix())
    if len(expected)!=25:raise ValueError("snapshot whitelist count")
    dirs={p.as_posix() for name in expected for p in Path(name).parents if p!=Path(".")}
    found=set(); found_dirs=set()
    for here,children,files in os.walk(snapshot,followlinks=False):
        for name in children+files:
            path=Path(here)/name
            rel=path.relative_to(snapshot).as_posix()
            if name.casefold()==".git":raise ValueError("Git metadata rejected")
            mode=plain(path).st_mode
            if stat.S_ISDIR(mode):
                if rel not in dirs:raise ValueError("unlocked directory")
                found_dirs.add(rel)
            elif stat.S_ISREG(mode):
                if rel not in expected:raise ValueError("unlocked file")
                found.add(rel)
            else:raise ValueError("nonordinary snapshot entry")
    if found!=expected or found_dirs!=dirs:raise ValueError("incomplete snapshot")
    preflight.verify_sources(snapshot)
    return snapshot,sorted(expected)

class Tests(unittest.TestCase):
    def setUp(self):
        snapshot,paths=validate_snapshot(SNAPSHOT)
        # Both the synthetic Git invocations and preflight.stage subprocesses
        # inherit this clean process-only environment; cleanup restores it.
        env_guard=patch.dict(os.environ,clean_git_env(),clear=True)
        env_guard.start()
        self.addCleanup(env_guard.stop)
        self.tmp=tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        tmp=Path(self.tmp.name).absolute()
        no_git_repo(tmp)
        self.root=tmp/"fixture"
        self.root.mkdir()
        for rel in paths:
            source=snapshot/rel
            plain_ancestors(source.parent)
            if not stat.S_ISREG(plain(source).st_mode):raise ValueError("not ordinary source")
            target=self.root/rel
            target.parent.mkdir(parents=True,exist_ok=True)
            plain_ancestors(target.parent)
            with target.open("xb") as out:out.write(source.read_bytes())
        preflight.verify_sources(self.root)
        no_git_repo(self.root)

    def raw_git(self,*args):
        return subprocess.check_output(["git","-C",str(self.root),*args],env=clean_git_env(),
                                       text=True,stderr=subprocess.DEVNULL).strip()

    def assert_fixture_repo(self):
        expected=Path(self.tmp.name).absolute()/"fixture"
        if self.root.absolute()!=expected:raise ValueError("fixture path drift")
        plain_ancestors(expected)
        gd=expected/".git"
        if not gd.exists() or not stat.S_ISDIR(plain(gd).st_mode):raise ValueError("fixture Git directory not ordinary")
        # Check actual top-level, private Git-dir AND common-dir (no worktree link).
        for arg,path in (("--show-toplevel",expected),("--absolute-git-dir",gd),("--git-common-dir",gd)):
            raw=Path(self.raw_git("rev-parse",arg))
            actual=raw if raw.is_absolute() else expected/raw
            if actual.resolve()!=path.resolve():raise ValueError("fixture Git path escaped")
        if (gd/"objects/info/alternates").exists():raise ValueError("fixture alternate objects rejected")

    def git(self,*args):
        if args[0]=="init":
            if self.root.absolute()!=Path(self.tmp.name).absolute()/"fixture":raise ValueError("fixture path drift")
            no_git_repo(self.root)
            value=self.raw_git(*args)
            self.assert_fixture_repo()
            return value
        self.assert_fixture_repo()
        return self.raw_git(*args)

    def synthetic_checkout(self, detach=True):
        self.git("init","--quiet")
        self.git("config","--local","core.autocrlf","false")
        self.git("config","--local","user.name","Synthetic Test")
        self.git("config","--local","user.email","synthetic@example.invalid")
        self.git("add",".")
        self.git("commit","-m","synthetic fixture")
        sha=self.git("rev-parse","HEAD")
        if detach:self.git("checkout","--detach",sha)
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
