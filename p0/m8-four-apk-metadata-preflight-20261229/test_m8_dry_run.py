"""Test-only dry-run contract against exact, independently exported raw source blobs."""
from pathlib import Path
import contextlib,hashlib,io,json,os,re,stat,tempfile,unittest
from m8_pair_contract import TRACKS, TEST_PATH
from m8_dry_run import dry_run, main, Rejected

FIXTURES=Path(os.environ.get("M8_DRY_RUN_FIXTURES",Path(__file__).parent/"fixtures"))
B="mobile/android/"
PATHS={
"app_build_gradle":B+"app/build.gradle","verification_metadata":B+"gradle/verification-metadata.xml",
"app_gradle_lock":B+"app/gradle.lockfile","contract_gradle_lock":B+"contract/gradle.lockfile",
"main_manifest":B+"app/src/main/AndroidManifest.xml","member_database":B+"app/src/main/java/org/healthdesk/preview/MemberDatabase.java",
"member_store":B+"app/src/main/kotlin/org/healthdesk/preview/MemberStore.kt","member_gate":B+"app/src/main/kotlin/org/healthdesk/preview/MemberGate.kt",
"weight_outbox":B+"app/src/main/kotlin/org/healthdesk/preview/WeightOutbox.kt","weight_repository":B+"app/src/main/kotlin/org/healthdesk/preview/WeightRepository.kt",
"home_repository":B+"app/src/main/kotlin/org/healthdesk/preview/HomeRepository.kt","preserving_helper":B+"app/src/main/kotlin/org/healthdesk/preview/PreservingHelper.kt"}
SDK={
"platform-36.properties":"72291ff6611dbfc46fdfb6de2821c4a62c87befa5200713847eda426e3a501c2",
"build-tools-36.0.0.properties":"7dee6632e9ad6cb111da2bb99d747211e27927061b1276d040bb1d71fded5ebb"}

def copy_known_files(src,dst,expected,git_blobs):
    # Never copytree or pass the source into git. No real worktree allowed.
    src=src.absolute()
    for parent in (src,*src.parents):
        meta=parent.lstat()
        assert stat.S_ISDIR(meta.st_mode) and not parent.is_symlink()
        assert not getattr(meta,"st_file_attributes",0)&getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0)
        assert not (parent/".git").exists() and not (parent/".git").is_symlink()
    files=set();dirs=set()
    wanted_dirs={p.as_posix() for name in expected for p in Path(name).parents if p!=Path(".")}
    for here,children,items in os.walk(src,followlinks=False):
        for name in children+items:
            path=Path(here)/name
            meta=path.lstat()
            assert name.casefold()!=".git" and not path.is_symlink()
            assert not getattr(meta,"st_file_attributes",0)&getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0)
            rel=path.relative_to(src).as_posix()
            if stat.S_ISDIR(meta.st_mode):dirs.add(rel)
            else:assert stat.S_ISREG(meta.st_mode);files.add(rel)
    assert files==set(expected) and dirs==wanted_dirs
    dst.mkdir()
    for name,digest in expected.items():
        data=(src/name).read_bytes()
        actual=hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest() if git_blobs else hashlib.sha256(data).hexdigest()
        assert actual==digest
        target=dst/name;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(data)
class DryRunTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)
        self.old=self.root/"old";self.new=self.root/"new";self.sdk=self.root/"sdk"
        for role,dst in (("old",self.old),("new",self.new)):
            copy_known_files(FIXTURES/role,dst,{path:TRACKS[role][key] for key,path in PATHS.items()},True)
        copy_known_files(FIXTURES/"sdk-metadata",self.sdk,SDK,False)
    def run_plan(self,**kwargs):
        return dry_run(self.old,self.new,self.sdk,"1"*32,**kwargs)
    def template(self):
        t=self.root/"template";p=t/TEST_PATH;p.parent.mkdir(parents=True)
        # A test sentinel, deliberately not a reviewed or executable native Kotlin template.
        data=b"synthetic test sentinel only"
        p.write_bytes(data)
        return t,hashlib.sha256(data).hexdigest()
    def test_default_missing_template_is_explicitly_blocked(self):
        out=self.run_plan()
        self.assertEqual(out["status"],"UNAPPROVED_DRY_RUN_ONLY")
        self.assertEqual(out["native_template_status"],"MISSING_NOT_FROZEN")
        self.assertEqual(out["native_methods"],0);self.assertFalse(out["approved"])
        self.assertFalse(out["executable"]);self.assertEqual(out["actual_artifacts"],0)
    def test_four_roles_two_exact_tracks_and_tasks(self):
        out=self.run_plan()
        self.assertIn("artifacts",out);self.assertIn("tracks",out);self.assertIn("tasks",out)
        self.assertEqual([x["role"] for x in out["artifacts"]],["old-app","old-test","new-app","new-test"])
        self.assertEqual(out["tracks"]["old"]["version_code"],3)
        self.assertEqual(out["tracks"]["new"]["version_code"],4)
        self.assertEqual(out["tasks"],[":app:assembleDebug",":app:assembleDebugAndroidTest"])
        self.assertTrue(all(x["actual_apk_sha256"] is None for x in out["artifacts"]))
    def test_actual_source_and_sdk_metadata_are_reported_not_tool_verified(self):
        out=self.run_plan()
        self.assertIn("source_blob_count",out);self.assertIn("sdk_metadata",out)
        self.assertEqual(out["source_blob_count"],24)
        self.assertEqual(out["sdk_metadata"]["platform_revision"],2)
        self.assertEqual(out["sdk_metadata"]["api"],36)
        self.assertEqual(out["sdk_metadata"]["build_tools_revision"],"36.0.0")
        self.assertFalse(out["sdk_tools_executed"]);self.assertFalse(out["signing_executed"])
    def test_template_hash_match_remains_not_reviewed(self):
        t,h=self.template();out=self.run_plan(template_snapshot=t,template_sha256=h)
        self.assertIn("native_template_status",out)
        self.assertEqual(out["native_template_status"],"HASH_MATCH_NOT_REVIEWED")
        self.assertEqual(out["template_sha256"],h);self.assertFalse(out["approved"])
    def test_template_hash_drift(self):
        t,h=self.template()
        with self.assertRaises(Rejected):self.run_plan(template_snapshot=t,template_sha256="f"*64)
    def test_template_must_supply_hash(self):
        t,h=self.template()
        with self.assertRaises(Rejected):self.run_plan(template_snapshot=t)
    def test_template_hash_alone_rejected(self):
        with self.assertRaises(Rejected):self.run_plan(template_sha256="a"*64)
    def test_template_extra_production_path_rejected(self):
        t,h=self.template();p=t/"mobile/android/app/src/main/Forbidden.kt";p.parent.mkdir(parents=True);p.write_bytes(b"sentinel")
        with self.assertRaises(Rejected):self.run_plan(template_snapshot=t,template_sha256=h)
    def test_template_bytes_drift(self):
        t,h=self.template();(t/TEST_PATH).write_bytes(b"changed")
        with self.assertRaises(Rejected):self.run_plan(template_snapshot=t,template_sha256=h)
    def test_old_source_byte_drift(self):
        (self.old/PATHS["member_store"]).write_bytes(b"changed")
        with self.assertRaises(Rejected):self.run_plan()
    def test_new_source_lock_drift(self):
        (self.new/PATHS["verification_metadata"]).write_bytes(b"changed")
        with self.assertRaises(Rejected):self.run_plan()
    def test_omitted_locked_file_rejected(self):
        (self.new/PATHS["contract_gradle_lock"]).unlink()
        with self.assertRaises(Rejected):self.run_plan()
    def test_extra_file_rejected(self):
        (self.old/"unexpected").write_bytes(b"x")
        with self.assertRaises(Rejected):self.run_plan()
    def test_root_git_pointer_rejected(self):
        (self.old/".git").write_text("gitdir: "+str(self.root/"synthetic-never-exists"))
        with self.assertRaises(Rejected):self.run_plan()
    def test_nested_git_metadata_rejected(self):
        (self.new/"mobile/android/.git").mkdir()
        with self.assertRaises(Rejected):self.run_plan()
    def test_ancestor_git_metadata_rejected(self):
        (self.root/".git").write_text("gitdir: "+str(self.root/"synthetic-never-exists"))
        with self.assertRaises(Rejected):self.run_plan()
    def test_swapped_tracks_rejected(self):
        with self.assertRaises(Rejected):dry_run(self.new,self.old,self.sdk,"1"*32)
    def test_same_track_root_rejected(self):
        with self.assertRaises(Rejected):dry_run(self.old,self.old,self.sdk,"1"*32)
    def test_sdk_platform_metadata_drift(self):
        p=self.sdk/"platform-36.properties";p.write_bytes(p.read_bytes().replace(b"ApiLevel=36",b"ApiLevel=35"))
        with self.assertRaises(Rejected):self.run_plan()
    def test_sdk_build_tools_metadata_drift(self):
        p=self.sdk/"build-tools-36.0.0.properties";p.write_bytes(p.read_bytes()+b"unexpected")
        with self.assertRaises(Rejected):self.run_plan()
    def test_sdk_extra_binary_rejected(self):
        (self.sdk/"tool.exe").write_bytes(b"synthetic sentinel")
        with self.assertRaises(Rejected):self.run_plan()
    def test_invalid_run_id_rejected(self):
        with self.assertRaises(Rejected):dry_run(self.old,self.new,self.sdk,"../../real")
    def test_build_descriptor_is_not_build_overlay_sha(self):
        out=self.run_plan()
        self.assertIn("tracks",out)
        for row in out["tracks"].values():
            self.assertIsNone(row["actual_build_overlay_sha256"])
            self.assertRegex(row["overlay_descriptor_sha256"],r"^[0-9a-f]{64}$")
    def test_reject_cli_execute(self):
        with contextlib.redirect_stderr(io.StringIO()),self.assertRaises(SystemExit) as err:
            main(["--execute"])
        self.assertNotEqual(err.exception.code,0)
    def test_cli_dry_run_only_outputs_unapproved_json(self):
        with contextlib.redirect_stdout(io.StringIO()) as out:
            code=main(["--dry-run","--old-snapshot",str(self.old),"--new-snapshot",str(self.new),
                       "--sdk-metadata",str(self.sdk),"--run-id","1"*32])
        self.assertEqual(code,0);self.assertTrue(out.getvalue());self.assertFalse(json.loads(out.getvalue())["approved"])
    def test_dry_run_does_not_modify_inputs(self):
        def digests():return {p.relative_to(self.root).as_posix():hashlib.sha256(p.read_bytes()).hexdigest()
                             for p in self.root.rglob("*") if p.is_file()}
        before=digests();self.run_plan();self.assertEqual(digests(),before)
if __name__=="__main__":unittest.main(verbosity=2)
