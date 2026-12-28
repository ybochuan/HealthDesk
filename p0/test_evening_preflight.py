import hashlib
import pathlib
import subprocess
import tempfile
import unittest

from evening_preflight import inspect_repo, inspect_sdk

class RepoTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = pathlib.Path(self.temp.name)
        self.git("init", "-q")
        self.git("config", "user.email", "fixture@example.invalid")
        self.git("config", "user.name", "fixture")
        (self.root / "candidate.lock").write_bytes(b"synthetic lock")
        self.git("add", ".")
        self.git("commit", "-qm", "fixture")
        self.sha = self.git("rev-parse", "HEAD").strip()
        self.digest = hashlib.sha256(b"synthetic lock").hexdigest()

    def git(self, *args):
        return subprocess.check_output(["git", "-C", str(self.root), *args], text=True)

    def inspect(self, sha=None, required=None, minimum=0):
        return inspect_repo(self.root, sha or self.sha, required or {"candidate.lock": self.digest}, minimum)

    def test_exact_clean_root_and_lock(self):
        result = self.inspect()
        self.assertEqual(result["status"], "PREFLIGHT_OK")
        self.assertEqual(result["head"], self.sha)
        self.assertEqual(result["files"]["candidate.lock"]["sha256"], self.digest)

    def test_mismatch_dirty_or_low_disk_blocks(self):
        self.assertEqual(self.inspect("0"*40)["status"], "BLOCKED")
        self.assertEqual(self.inspect(required={"candidate.lock":"0"*64})["status"], "BLOCKED")
        self.assertEqual(self.inspect(minimum=2**100)["status"], "BLOCKED")
        (self.root / "unexpected").write_text("synthetic")
        self.assertEqual(self.inspect()["status"], "BLOCKED")

    def test_skip_worktree_and_subdirectory_rejected(self):
        self.git("update-index", "--skip-worktree", "candidate.lock")
        self.assertEqual(self.inspect()["status"], "BLOCKED")
        p = self.root / "sub"; p.mkdir()
        self.assertEqual(inspect_repo(p,self.sha,{},0)["status"],"BLOCKED")

    def test_required_symlink_is_not_hashable(self):
        p=self.root/"link"
        p.symlink_to(self.root/"candidate.lock")
        self.git("add","link");self.git("commit","-qm","symlink")
        result=inspect_repo(self.root,self.git("rev-parse","HEAD").strip(),{"link":None},0)
        self.assertEqual(result["status"],"BLOCKED")

    def test_sdk_api36_files(self):
        sdk=self.root/"sdk";sdk.mkdir()
        self.assertEqual(inspect_sdk(sdk)["status"],"BLOCKED")
        for f in ["platforms/android-36/android.jar","platform-tools/adb.exe","emulator/emulator.exe","system-images/android-36/google_apis/x86_64/system.img"]:
            p=sdk/f;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(b"fixture")
        self.assertEqual(inspect_sdk(sdk)["status"],"PREFLIGHT_OK")

if __name__=="__main__":
    unittest.main()
