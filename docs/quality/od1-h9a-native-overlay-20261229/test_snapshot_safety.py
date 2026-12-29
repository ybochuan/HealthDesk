from pathlib import Path
import argparse,os,re,stat,subprocess,sys,tempfile,unittest
from unittest.mock import patch
parser=argparse.ArgumentParser()
parser.add_argument("--suite",required=True,type=Path)
parser.add_argument("--snapshot",required=True,type=Path)
args=parser.parse_args()
sys.path.insert(0,str(args.suite))
import test_preflight as subject
source=args.snapshot
def safe_seed(src,dst):
 # This regression driver is safe even when pointed at the old unsafe suite:
 # never pass any copied Git pointer to a fixture runner.
 src=Path(src).absolute()
 def ordinary(p):
  m=p.lstat()
  if p.is_symlink() or getattr(m,"st_file_attributes",0)&getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0):
   raise ValueError("seed symlink/reparse")
  return m
 for p in (src,*src.parents):
  if not stat.S_ISDIR(ordinary(p).st_mode) or (p/".git").exists() or (p/".git").is_symlink():
   raise ValueError("seed inside Git worktree or unsafe directory")
 env={k:v for k,v in os.environ.items() if not k.upper().startswith("GIT_")}
 env.update(GIT_CONFIG_NOSYSTEM="1",GIT_CONFIG_GLOBAL=os.devnull,LC_ALL="C",LANG="C")
 status=subprocess.run(["git","-C",str(src),"rev-parse","--show-toplevel"],env=env,capture_output=True,text=True)
 if status.returncode!=128 or "not a git repository" not in status.stderr.lower():raise ValueError("seed repo status unknown")
 entries=[]
 for row in subject.preflight.LOCK.read_text().splitlines():
  rel,h=row.split("\t");p=Path(rel)
  if p.is_absolute() or not rel.startswith("mobile/android/") or any(k.casefold() in (".git",".","..") for k in p.parts) or not re.fullmatch("[0-9a-f]{40}",h):
   raise ValueError("seed whitelist invalid")
  entries.append(p.as_posix())
 if len(entries)!=25 or len(set(entries))!=25:raise ValueError("seed whitelist count")
 allowed=set(entries)
 dirs={p.as_posix() for rel in allowed for p in Path(rel).parents if p!=Path(".")}
 found=set();found_dirs=set()
 for here,children,files in os.walk(src,followlinks=False):
  for name in children+files:
   p=Path(here)/name;rel=p.relative_to(src).as_posix();m=ordinary(p)
   if name.casefold()==".git":raise ValueError("seed Git metadata")
   if stat.S_ISDIR(m.st_mode) and rel in dirs:found_dirs.add(rel)
   elif stat.S_ISREG(m.st_mode) and rel in allowed:found.add(rel)
   else:raise ValueError("seed extra/unsafe path")
 if found!=allowed or found_dirs!=dirs:raise ValueError("seed incomplete")
 subject.preflight.verify_sources(src)
 dst.mkdir(exist_ok=False)
 for rel in entries:
  p=src/rel
  for ancestor in (p.parent,*p.parent.parents):ordinary(ancestor)
  if not stat.S_ISREG(ordinary(p).st_mode):raise ValueError("seed nonordinary file")
  target=dst/rel;target.parent.mkdir(parents=True,exist_ok=True)
  with target.open("xb") as f:f.write(p.read_bytes())
 subject.preflight.verify_sources(dst)

class SafetyCases(unittest.TestCase):
 def setUp(self):
  self.tmp=tempfile.TemporaryDirectory()
  self.addCleanup(self.tmp.cleanup)
  self.root=Path(self.tmp.name)
  self.snap=self.root/"snapshot"
  safe_seed(source,self.snap)
 def reject(self):
  subject.SNAPSHOT=self.snap
  harness=subject.Tests("test_actual_frozen_source_hashes")
  try:
   with self.assertRaises(ValueError):harness.setUp()
  finally:harness.doCleanups()
 def test_worktree_pointer_never_copied(self):
  (self.snap/".git").write_text("gitdir: "+str(self.root/"nonexistent-synthetic-git-dir"))
  self.reject()
 def test_nested_git_never_copied(self):
  d=self.snap/"mobile/android/.git";d.mkdir();(d/"HEAD").write_text("synthetic sentinel")
  self.reject()
 def test_unlocked_extra_file_rejected(self):
  (self.snap/"extra").write_text("unlocked")
  self.reject()
 def test_inside_another_synthetic_repo_rejected(self):
  env={k:v for k,v in os.environ.items() if not k.startswith("GIT_")}
  env.update(GIT_CONFIG_NOSYSTEM="1",GIT_CONFIG_GLOBAL=os.devnull)
  subprocess.run(["git","-C",str(self.root),"init","--quiet"],env=env,check=True)
  self.reject()
 def test_seed_rejects_pointer_before_any_copy(self):
  (self.snap/".git").write_text("gitdir: "+str(self.root/"never-exists"))
  dst=self.root/"must-not-be-created"
  with self.assertRaises(ValueError):safe_seed(self.snap,dst)
  self.assertFalse(dst.exists())
 def test_seed_rejects_nested_git_before_any_copy(self):
  (self.snap/"mobile/android/.git").mkdir()
  dst=self.root/"must-not-be-created"
  with self.assertRaises(ValueError):safe_seed(self.snap,dst)
  self.assertFalse(dst.exists())
 def test_git_environment_is_sanitized(self):
  fake={"GIT_DIR":str(self.root/"synthetic-git-dir"),"GIT_WORK_TREE":str(self.root/"synthetic-worktree"),"GIT_CONFIG_COUNT":"1","GIT_CONFIG_KEY_0":"synthetic","GIT_CONFIG_VALUE_0":"synthetic"}
  with patch.dict(os.environ,fake):
   actual=subject.clean_git_env()
   self.assertTrue(set(fake).isdisjoint(actual))
   self.assertEqual(actual["GIT_CONFIG_GLOBAL"],os.devnull)
 def test_plain_snapshot_fixture_init_is_local(self):
  subject.SNAPSHOT=self.snap
  harness=subject.Tests("test_actual_frozen_source_hashes")
  try:
   harness.setUp()
   # RED/legacy runs must NOT initialize or configure any repo.
   self.assertTrue(hasattr(harness,"assert_fixture_repo"))
   harness.synthetic_checkout()
   harness.assert_fixture_repo()
   self.assertEqual(harness.git("config","--local","--get","user.name"),"Synthetic Test")
  finally:harness.doCleanups()
 def test_post_copy_pointer_is_rejected_before_config(self):
  subject.SNAPSHOT=self.snap
  harness=subject.Tests("test_actual_frozen_source_hashes")
  try:
   harness.setUp()
   (harness.root/".git").write_text("gitdir: "+str(self.root/"nonexistent-synthetic-git-dir"))
   self.assertTrue(hasattr(harness,"assert_fixture_repo"))
   with self.assertRaises(ValueError):harness.assert_fixture_repo()
  finally:harness.doCleanups()
if __name__=="__main__":unittest.main(argv=[__file__],verbosity=2)
