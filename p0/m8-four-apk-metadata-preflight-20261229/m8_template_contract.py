"""Static, fail-closed draft checks only; not Kotlin compiler/security/attestation.

Consumes exact locked pure snapshots; never invokes Git, Gradle, a device, signing
or credential APIs. Sentinel checks catch audited guard drift, not arbitrary Kotlin.
"""
import hashlib
import re
from m8_pair_contract import TRACKS,Rejected
from m8_dry_run import SOURCE_PATHS,standalone_root,exact_snapshot

EXTRAS={
    "mobile/android/app/src/main/kotlin/org/healthdesk/preview/DailyWeight.kt":
        ("3497dceb57d8c8b9ad3730fd0508360055e14047","f781f504d0ef10bfe433ad00c5cb1b3a182679f5"),
    "mobile/android/app/src/main/kotlin/org/healthdesk/preview/HomeCards.kt":
        ("11d8c90c1604e16deb0edf973bbee151da1006aa","25d0a8d44e77634156cea2c81d23386ef05ad60f"),
    "mobile/android/app/src/main/kotlin/org/healthdesk/preview/WeightAnchor.kt":
        ("a8c85da8e27e3dfd850a2ef862ac49ea549fc720",)*2,
    "mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Weight.kt":
        ("3f971719746dde1ac565666ffec98e896cea3e65",)*2,
    "mobile/android/app/src/main/java/org/healthdesk/preview/OutboxTables.java":
        ("f745d44e19f538e6985377bc90eb3495ee89243d",)*2,
    "mobile/android/app/src/main/java/org/healthdesk/preview/WeightTables.java":
        ("9be84035674a28efc5df8301eb678bfe752f006d",)*2,
    "mobile/android/app/src/main/java/org/healthdesk/preview/HomeTables.java":
        ("37cf6ae9fe69571078d296fa7b72c1ea49577861",)*2,
}
def need(ok,code):
    if not ok:raise Rejected(code)

def literal(text,items,code):
    need(all(item in text for item in items),code)

def section(text,start,end=None):
    need(text.count(start)==1,"DRAFT_SECTION_IDENTITY")
    rest=text.split(start,1)[1]
    if end is None:return rest
    need(rest.count(end)==1,"DRAFT_SECTION_END")
    return rest.split(end,1)[0]

def verify_sources(old,new):
    roots=(standalone_root(old),standalone_root(new))
    need(roots[0]!=roots[1] and not roots[0].is_relative_to(roots[1]) and
         not roots[1].is_relative_to(roots[0]),"SOURCE_ROOTS_DISJOINT")
    summary={}
    for i,(role,root) in enumerate(zip(("old","new"),roots)):
        track=TRACKS[role]
        expected={path:track[key] for key,path in SOURCE_PATHS.items()}
        expected.update({path:pair[i] for path,pair in EXTRAS.items()})
        need(len(expected)==19,"EXACT_SOURCE_COUNT")
        exact_snapshot(root,expected,git_blobs=True)
        summary[role]={"base_commit":track["base_commit"],"locked_blob_count":len(expected)}
    return {"status":"SOURCE_SUBSET_HASH_MATCH","source_blob_count":38,"compiled":False,
            "whole_git_tree_verified":False,"tracks":summary}

def assess_draft(text):
    need(type(text) is str and 0<len(text.encode("utf-8"))<=128*1024,"DRAFT_SIZE")
    literal(text,("DRAFT TEST-ONLY; NOT REVIEWED/COMPILED/NATIVE-EXECUTED",
                  "class M8PositiveUpgradeFixtureTest {","package org.healthdesk.preview",
                  'private val expectedPackage = "org.healthdesk.preview"',
                  "raw saved revision operation/digest, home receipt,",
                  "or unresolved body bytes through public OpenMember APIs"),"DRAFT_IDENTITY_AND_LIMIT")
    methods=re.findall(r"(?m)^\s*@Test\s+fun\s+(\w+)\s*\(",text)
    need(methods==["seedOld","observeNew"],"EXACT_SEED_OBSERVE_METHODS")
    need(not re.search(r"\b(?:Socket|URL|HttpURLConnection|HttpsURLConnection|URLConnection|BluetoothAdapter|"
                       r"UiAutomation|Runtime\.getRuntime|KeyStore|SecretKey|locksettings|setPin|"
                       r"getDeclaredField|getDeclaredMethod|(?:java\.lang\.)?reflect|listFiles|walkTopDown|"
                       r"walkBottomUp|deleteRecursively|MemberStore\.attach)\b",text),
         "FORBIDDEN_DRAFT_SURFACE")
    need(text.count("ProcessBuilder(")==1 and
         'ProcessBuilder("/system/bin/getprop", "ro.boot.qemu.avd_name")' in text,
         "FIXED_GUEST_PROPERTY_ONLY")
    gate=section(text,"private fun gate(version: Long): Identity {","private class Fixture")
    literal(gate,("run.matches(Regex(\"[0-9a-f]{32}\"))","run != \"0\".repeat(32)",
        "signerExpected.matches(Regex(\"[0-9a-f]{64}\"))",
        "val app = instrumentation.targetContext","app.packageName == expectedPackage",
        'instrumentation.context.packageName == "org.healthdesk.preview.test"',
        "app.applicationInfo.uid == Process.myUid()","ApplicationInfo.FLAG_DEBUGGABLE",
        'Build.VERSION.SDK_INT == 36 && Build.HARDWARE == "ranchu"',
        'Build.SUPPORTED_ABIS.firstOrNull() == "x86_64"',
        "users.isSystemUser && !users.isManagedProfile",'listOf("WEIGHT","SLEEP","STEPS")',
        "PackageManager.PERMISSION_DENIED","Os.sysconf(OsConstants._SC_PAGESIZE)",
        'check(Build.MODEL == "sdk_gphone64_x86_64"); "HDM8Upgrade4K\\n"',
        'check(Build.MODEL == "sdk_gphone16k_x86_64"); "HDM8Upgrade16K\\n"',
        "check(raw.contentEquals(expectedGuest.toByteArray(Charsets.US_ASCII)))",
        "check(secure(app))","PackageManager.GET_SIGNING_CERTIFICATES",
        "info.signingInfo?.apkContentsSigners?.singleOrNull()",
        "info.longVersionCode == version && signer == signerExpected","info.firstInstallTime > 0L"),
        "IDENTITY_GUEST_PERMISSION_OR_SIGNER_GUARD")
    need(gate.count("noHealthRead()")==3,"HEALTH_GUARD_PRE_AND_POST_PROPERTY")
    literal(text,("kg != null && kg.isDeviceSecure && !kg.isDeviceLocked",),"REAL_SECURE_STATE_REQUIRED")
    context=section(text,"private class Fixture","private fun prepare")
    literal(context,("override fun getApplicationContext(): Context = this",
        "override fun getNoBackupFilesDir(): File = root","override fun getDatabasePath(name: String): File",
        'if (name == "member-A.db" || name == "member-B.db") return exact(File(root,name))',
        "check(path.isAbsolute)",'rel.matches(Regex("attempt-[AB]-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/member\\\\.db"))',
        "path.toPath().startsWith(root.toPath())",
        "root.canonicalFile.toPath().resolve(rel) == path.canonicalFile.toPath()",
        "!Files.isSymbolicLink(path.toPath())","val base = id.app.noBackupFilesDir",
        'File(base, "m8-positive-" + id.run)',"root.canonicalFile == File(base.canonicalFile, root.name)",
        "if (create) check(!root.exists() && root.mkdir()) else check(root.isDirectory)"),
        "SYNTHETIC_CONTEXT_PATH_GUARDS")
    need("super.getDatabasePath" not in context and "super.getNoBackupFilesDir" not in context and
         "super.getApplicationContext" not in context,"DEFAULT_CONTEXT_FALLBACK")
    seed=section(text,"@Test fun seedOld() {","@Test fun observeNew() {")
    observe=section(text,"@Test fun observeNew() {")
    seed_data=section(text,"private fun seedSlot(","private fun snapshot(")
    snapshot=section(text,"private fun snapshot(","private fun observeSlot(")
    reopen=section(text,"private fun observeSlot(","private fun witnessFile(")
    literal(seed,("val id=gate(3L);val ctx=fixture(id,true)",
        "MemberStore.open(ctx,slot,true,{}, { publish -> check(live());publish();check(live()) })",
        "seedSlot(id,it,live);snapshot(id,it,live)","check(observeSlot(id,ctx,slot)==captured)",
        "val a=seed(Slot.A);val b=seed(Slot.B)","check(a.space!=b.space && a.digest!=b.digest)",
        "UUID.randomUUID().toString()","file.createNewFile()","it.fd.sync()",
        'Log.i("M8_UPGRADE_SYNTHETIC","seed_witness_sha256="+sha(raw))'),"SEED_NATIVE_OPEN_DURABLE_WITNESS")
    literal(seed_data,("WeightAction.VOID","WeightAction.RESTORE",
        "member.outbox(grant(id,member),live)","box.freeze(restored.record,restored.revision)",
        "box.claim(key); task.bytes.fill(0)",'box.finish(task,key,200,"committed") == DeliveryState.COMMITTED',
        "box.freeze(second.record,second.revision)","box.claim(other); pending.bytes.fill(0)",
        'box.finish(pending,null,503,"") == DeliveryState.UNKNOWN',"member.writeHome(live)",
        "check(save(edited)==1L)"),"NONEMPTY_SYNTHETIC_ROLE_RECEIPTS")
    literal(snapshot,("member.readWeight { rows(day,day,true) }","member.readWeight { history(head.record) }",
        "check(rows.size==2", "histories.single { it.size==4 }",
        "WeightAction.RESTORE,WeightAction.VOID,WeightAction.CORRECT,WeightAction.ADD",
        "WeightSource.SELF_MANUAL else WeightSource.CAREGIVER_MANUAL","member.readWeight { draft() }",
        "member.readHome { read() }","layout.layout.revision==1L","homeDraft.expectedRevision==1L",
        "member.originalTransfers(expectedGrant.scopeDigest,live)","DeliveryState.COMMITTED,DeliveryState.UNKNOWN",
        "it.grant==expectedGrant && !it.paused","row.state.name,row.paused.toString()",
        "k.batch,k.digest,row.state.name","v.reading.precision.toString()","draft.operation",
        "homeDraft.operation","Witness(member.spaceId,sha(bytes.toByteArray()))"),"LOGICAL_WITNESS_RECEIPT_GUARDS")
    literal(reopen,("MemberStore.open(ctx,slot,false,{}, { error(\"unexpected publish on observe\") })",
        "snapshot(id,it,live)"),"REOPEN_NO_CREATE")
    literal(observe,("val id=gate(4L);val ctx=fixture(id,false)",
        'getString("m8WitnessSha256")','expected.matches(Regex("[0-9a-f]{64}"))',
        "sha(raw)==expected","lines[3]==id.uid.toString() && lines[4]==id.firstInstall.toString() && lines[5]==id.signer",
        "val a=observeSlot(id,ctx,Slot.A);val b=observeSlot(id,ctx,Slot.B)",
        "a.space==lines[6] && b.space==lines[7]","a.digest==lines[8] && b.digest==lines[9]",
        'Log.i("M8_UPGRADE_SYNTHETIC","observed_witness_sha256="+expected)'),"OBSERVE_EXACT_WITNESS_ROLE_INSTALL_ID")
    need(observe.index("sha(raw)==expected") < observe.index("val a=observeSlot(id,ctx,Slot.A)") <
         observe.index("a.digest==lines[8] && b.digest==lines[9]") <
         observe.index('Log.i("M8_UPGRADE_SYNTHETIC","observed_witness_sha256="+expected)'),
         "OBSERVE_WITNESS_ORDER")
    need(not re.search(r"\b(?:writeWeight|writeHome|freeze|claim|finish|seedSlot|createNewFile|FileOutputStream)\b",
                       snapshot+reopen+observe),"OBSERVE_BUSINESS_MUTATION")
    return {"status":"DRAFT_STATIC_CONSISTENT_ONLY","reviewed":False,"compiled":False,
            "native_methods":0,"methods":methods,"approved":False,
            "draft_text_sha256":hashlib.sha256(text.encode("utf-8")).hexdigest(),
            "not_verified":["Kotlin compilation","real system credential","actual signing/install",
                            "actual nonempty persistence","raw saved revision operation/digest",
                            "original committed home receipt","unresolved body bytes",
                            "user authorization/real MemberGate","portable restore","M8 release"]}

