from pathlib import Path
import hashlib,tempfile,unittest,os
from m8_template_contract import assess_draft,verify_sources,Rejected
from m8_dry_run import exact_snapshot,SOURCE_PATHS
from m8_pair_contract import TRACKS
KIT=Path(__file__).parent
FIXTURES=Path(os.environ.get("M8_TEMPLATE_FIXTURES",KIT/"fixtures"))
TEMPLATE=(KIT/"M8PositiveUpgradeFixtureTest.kt.in").read_text(encoding="utf-8-sig")
EXTRAS={
"mobile/android/app/src/main/kotlin/org/healthdesk/preview/DailyWeight.kt":("3497dceb57d8c8b9ad3730fd0508360055e14047","f781f504d0ef10bfe433ad00c5cb1b3a182679f5"),
"mobile/android/app/src/main/kotlin/org/healthdesk/preview/HomeCards.kt":("11d8c90c1604e16deb0edf973bbee151da1006aa","25d0a8d44e77634156cea2c81d23386ef05ad60f"),
"mobile/android/app/src/main/kotlin/org/healthdesk/preview/WeightAnchor.kt":("a8c85da8e27e3dfd850a2ef862ac49ea549fc720",)*2,
"mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Weight.kt":("3f971719746dde1ac565666ffec98e896cea3e65",)*2,
"mobile/android/app/src/main/java/org/healthdesk/preview/OutboxTables.java":("f745d44e19f538e6985377bc90eb3495ee89243d",)*2,
"mobile/android/app/src/main/java/org/healthdesk/preview/WeightTables.java":("9be84035674a28efc5df8301eb678bfe752f006d",)*2,
"mobile/android/app/src/main/java/org/healthdesk/preview/HomeTables.java":("37cf6ae9fe69571078d296fa7b72c1ea49577861",)*2,
}
class TemplateTests(unittest.TestCase):
    def rejected_edit(self,needle,replacement):
        self.assertIn(needle,TEMPLATE)
        with self.assertRaises(Rejected):assess_draft(TEMPLATE.replace(needle,replacement,1))
    def test_actual_draft_is_not_reviewed_or_compiled(self):
        result=assess_draft(TEMPLATE)
        self.assertEqual(result["status"],"DRAFT_STATIC_CONSISTENT_ONLY")
        self.assertFalse(result["reviewed"]);self.assertFalse(result["compiled"])
        self.assertEqual(result["native_methods"],0)
        self.assertEqual(result["methods"],["seedOld","observeNew"])
    def test_raw_history_limit_is_not_hidden(self):
        result=assess_draft(TEMPLATE)
        self.assertIn("raw saved revision operation/digest",result["not_verified"])
        self.assertIn("original committed home receipt",result["not_verified"])
        self.assertIn("unresolved body bytes",result["not_verified"])
    def test_seed_old_version_gate(self):
        self.rejected_edit("val id=gate(3L)","val id=gate(4L)")
    def test_observe_new_version_gate(self):
        self.rejected_edit("val id=gate(4L)","val id=gate(3L)")
    def test_app_signer_gate(self):
        self.rejected_edit("signer == signerExpected","true")
    def test_actual_app_uid_gate(self):
        self.rejected_edit("app.applicationInfo.uid == Process.myUid()","true")
    def test_no_fake_secure_state(self):
        self.rejected_edit("kg.isDeviceSecure && !kg.isDeviceLocked","true")
    def test_three_health_deny_gate(self):
        self.rejected_edit("PackageManager.PERMISSION_DENIED","PackageManager.PERMISSION_GRANTED")
    def test_no_arbitrary_process(self):
        self.rejected_edit('"/system/bin/getprop", "ro.boot.qemu.avd_name"','"/system/bin/sh", "anything"')
    def test_guest_name_exact(self):
        self.rejected_edit("HDM8Upgrade16K","HDH8Current16K")
    def test_run_id_strict(self):
        self.rejected_edit('run.matches(Regex("[0-9a-f]{32}"))','true')
    def test_expected_package_constant_cannot_drift(self):
        self.rejected_edit('private val expectedPackage = "org.healthdesk.preview"',
                           'private val expectedPackage = "org.healthdesk.preview.m5hc"')
    def test_attempt_database_path_requires_canonical_uuid_shape(self):
        strict="[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}"
        self.assertIn(strict,TEMPLATE)
        self.rejected_edit(strict,"[0-9a-f-]{36}")
    def test_witness_comparison_precedes_observed_success_log(self):
        log='Log.i("M8_UPGRADE_SYNTHETIC","observed_witness_sha256="+expected)'
        self.assertIn(log,TEMPLATE)
        changed=TEMPLATE.replace(log,"",1).replace("val a=observeSlot(id,ctx,Slot.A);val b=observeSlot(id,ctx,Slot.B)",
                                                   log+"\n        val a=observeSlot(id,ctx,Slot.A);val b=observeSlot(id,ctx,Slot.B)",1)
        with self.assertRaises(Rejected):assess_draft(changed)
    def test_no_default_no_backup_root(self):
        self.rejected_edit("override fun getNoBackupFilesDir(): File = root","override fun getNoBackupFilesDir(): File = super.getNoBackupFilesDir()")
    def test_no_default_application_context(self):
        self.rejected_edit("override fun getApplicationContext(): Context = this","override fun getApplicationContext(): Context = super.getApplicationContext()")
    def test_no_default_legacy_database_fallback(self):
        self.rejected_edit('return exact(File(root,name))','return super.getDatabasePath(name)')
    def test_canonical_fixture_root_fence(self):
        self.rejected_edit('root.canonicalFile == File(base.canonicalFile, root.name)','true')
    def test_existing_root_refused_for_seed(self):
        self.rejected_edit('check(!root.exists() && root.mkdir())','check(root.exists())')
    def test_no_ordinary_root_scan(self):
        self.rejected_edit('val base = id.app.noBackupFilesDir','val base = id.app.noBackupFilesDir; base.listFiles()')
    def test_no_raw_key_attach(self):
        self.rejected_edit('MemberStore.open(ctx,slot,true','MemberStore.attach(ctx,slot,true')
    def test_no_reflection(self):
        self.rejected_edit('val live={secure(id.app)}','val live={secure(id.app)}; java.lang.reflect.Field')
    def test_inplace_observer_no_creation(self):
        self.rejected_edit('MemberStore.open(ctx,slot,false','MemberStore.open(ctx,slot,true')
    def test_observe_read_only_business_semantics(self):
        self.rejected_edit('val id=gate(4L);val ctx=fixture(id,false)','val id=gate(4L);val ctx=fixture(id,false); ctx.writeWeight()')
    def test_two_members_distinct(self):
        self.rejected_edit('check(a.space!=b.space && a.digest!=b.digest)','check(a.space==b.space)')
    def test_actual_logical_history_not_latest_value_only(self):
        self.rejected_edit('member.readWeight { history(head.record) }','listOf(head)')
    def test_receipt_digest_comparison_required(self):
        self.rejected_edit('k.batch,k.digest,row.state.name','k.batch,"placeholder",row.state.name')
    def test_no_fake_actual_ack(self):
        self.rejected_edit('box.finish(task,key,200,"committed")','DeliveryState.COMMITTED')
    def test_unknown_must_keep_unknown(self):
        self.rejected_edit('box.finish(pending,null,503,"")','box.finish(pending,key,200,"committed")')
    def test_witness_host_fingerprint_gate(self):
        self.rejected_edit('sha(raw)==expected','true')
    def test_first_install_uid_signer_gate(self):
        self.rejected_edit('lines[3]==id.uid.toString() && lines[4]==id.firstInstall.toString() && lines[5]==id.signer','true')
    def test_observe_matching_two_original_digests(self):
        self.rejected_edit('a.digest==lines[8] && b.digest==lines[9]','true')
    def test_no_explicit_pin_or_locksettings(self):
        self.rejected_edit('check(secure(app))','check(secure(app)); locksettings.setPin("synthetic")')
    def test_extra_method_rejected(self):
        self.rejected_edit('@Test fun seedOld()', '@Test fun extra() {}\n    @Test fun seedOld()')
class SourceLockTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.addCleanup(self.temp.cleanup)
        self.root=Path(self.temp.name)
        self.paths=[]
        for i,role in enumerate(("old","new")):
            expected={path:TRACKS[role][key] for key,path in SOURCE_PATHS.items()}|{path:pair[i] for path,pair in EXTRAS.items()}
            # The existing read-only validator proves the pure input before explicit bounded copying.
            files=exact_snapshot(FIXTURES/role,expected,git_blobs=True)
            dst=self.root/role;dst.mkdir()
            for name,data in files.items():
                p=dst/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
            self.paths.append(dst)
    def test_exact_38_source_blobs(self):
        out=verify_sources(*self.paths)
        self.assertEqual(out["source_blob_count"],38)
        self.assertFalse(out["compiled"])
    def test_old_dto_drift(self):
        p=self.paths[0]/"mobile/android/app/src/main/kotlin/org/healthdesk/preview/DailyWeight.kt"
        p.write_bytes(b"changed")
        with self.assertRaises(Rejected):verify_sources(*self.paths)
    def test_new_receipt_source_drift(self):
        p=self.paths[1]/"mobile/android/app/src/main/java/org/healthdesk/preview/OutboxTables.java"
        p.write_bytes(b"changed")
        with self.assertRaises(Rejected):verify_sources(*self.paths)
    def test_old_weight_dao_drift(self):
        p=self.paths[0]/"mobile/android/app/src/main/java/org/healthdesk/preview/WeightTables.java"
        p.write_bytes(b"changed")
        with self.assertRaisesRegex(Rejected,"^LOCKED_INPUT_SHA_MISMATCH$"):verify_sources(*self.paths)
    def test_new_home_dao_drift(self):
        p=self.paths[1]/"mobile/android/app/src/main/java/org/healthdesk/preview/HomeTables.java"
        p.write_bytes(b"changed")
        with self.assertRaisesRegex(Rejected,"^LOCKED_INPUT_SHA_MISMATCH$"):verify_sources(*self.paths)
    def test_new_weight_dao_missing(self):
        (self.paths[1]/"mobile/android/app/src/main/java/org/healthdesk/preview/WeightTables.java").unlink()
        with self.assertRaisesRegex(Rejected,"^SNAPSHOT_WHITELIST_MISMATCH$"):verify_sources(*self.paths)
    def test_old_home_dao_missing(self):
        (self.paths[0]/"mobile/android/app/src/main/java/org/healthdesk/preview/HomeTables.java").unlink()
        with self.assertRaisesRegex(Rejected,"^SNAPSHOT_WHITELIST_MISMATCH$"):verify_sources(*self.paths)
    def test_nested_git_pointer_rejected(self):
        (self.paths[0]/"mobile/.git").write_text("gitdir: "+str(self.root/"never-exists"))
        with self.assertRaises(Rejected):verify_sources(*self.paths)
    def test_unlocked_source_refused(self):
        (self.paths[1]/"extra").write_bytes(b"changed")
        with self.assertRaises(Rejected):verify_sources(*self.paths)
    def test_same_source_root_refused(self):
        with self.assertRaises(Rejected):verify_sources(self.paths[0],self.paths[0])
if __name__=="__main__":unittest.main(verbosity=2)

