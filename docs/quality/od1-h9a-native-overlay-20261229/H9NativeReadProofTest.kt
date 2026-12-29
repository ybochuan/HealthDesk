package org.healthdesk.preview

import android.app.Instrumentation
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.UserManager
import android.system.Os
import android.system.OsConstants
import androidx.room.Room
import androidx.room.RoomDatabase
import androidx.sqlite.db.SimpleSQLiteQuery
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.math.BigDecimal
import java.security.SecureRandom
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.ZoneOffset
import java.util.concurrent.Callable
import java.util.concurrent.TimeUnit
import org.healthdesk.contract.LeaseArbiter
import org.junit.Assert.*
import org.junit.Test

/**
 * Test APK only. A random synthetic DB is written through the existing native
 * MemberStore, closed, and observed through its exact Room DAO in a transaction.
 * A separate synthetic LeaseArbiter exercises ordering; this does NOT test the
 * actual MemberGate, system credentials, user authorization, transport or F2.
 */
class H9NativeReadProofTest {
    private val app = requireDedicatedGuest(InstrumentationRegistry.getInstrumentation())

    // In-test, ordinary UID only. Exact model, runtime page size, target/test
    // package, primary non-managed profile and designated new AVD are required.
    // AVD provisioning, serial, signed APK and 16K compat-off remain external gates.
    private fun requireDedicatedGuest(instr: Instrumentation): Context {
        val app=instr.targetContext
        check(Build.VERSION.SDK_INT==36 && Build.HARDWARE=="ranchu" &&
            Build.SUPPORTED_ABIS.firstOrNull()=="x86_64" &&
            app.packageName=="org.healthdesk.preview" && instr.context.packageName=="org.healthdesk.preview.test")
        val users=app.getSystemService(UserManager::class.java)
        check(users!=null && users.isSystemUser && !users.isManagedProfile) {"not the dedicated guest profile"}
        fun noHealthRead() {
            for (kind in listOf("WEIGHT","SLEEP","STEPS")) {
                check(app.checkSelfPermission("android.permission.health.READ_"+kind)==PackageManager.PERMISSION_DENIED)
            }
        }
        noHealthRead()
        // Exact fixed read-only command, no shell, elevation, arbitrary
        // parameters, fallback or retry; fail closed even if property absent.
        val process=ProcessBuilder("/system/bin/getprop","ro.boot.qemu.avd_name")
            .redirectErrorStream(true).start()
        val raw=try {
            process.outputStream.close()
            check(process.waitFor(2,TimeUnit.SECONDS) && process.exitValue()==0)
            process.inputStream.use { it.readNBytes(65) }
        } finally {
            if (process.isAlive) process.destroyForcibly()
            process.inputStream.close()
        }
        check(h9FixtureMatches(Build.VERSION.SDK_INT,Build.HARDWARE,
            Build.SUPPORTED_ABIS.first(),Build.MODEL,Os.sysconf(OsConstants._SC_PAGESIZE),raw,
            app.packageName,instr.context.packageName,users.isSystemUser,!users.isManagedProfile)) {"wrong dedicated H9 guest"}
        noHealthRead()
        return app
    }

    private fun h9FixtureMatches(sdk:Int,hardware:String,abi:String,model:String,page:Long,
        rawName:ByteArray,pkg:String,testPkg:String,systemUser:Boolean,unmanaged:Boolean):Boolean {
        if(sdk!=36 || hardware!="ranchu" || abi!="x86_64" || pkg!="org.healthdesk.preview" ||
            testPkg!="org.healthdesk.preview.test" || !systemUser || !unmanaged) return false
        return when(page) {
            4096L -> model=="sdk_gphone64_x86_64" &&
                rawName.contentEquals("HDH8Current4K\n".toByteArray(Charsets.US_ASCII))
            16384L -> model=="sdk_gphone16k_x86_64" &&
                rawName.contentEquals("HDH8Current16K\n".toByteArray(Charsets.US_ASCII))
            else -> false
        }
    }

    private fun h9ZoneAllowed(zone:String):Boolean =
        zone.isNotBlank() && zone !in setOf("localtime","right","posix") &&
            !zone.startsWith("right/") && !zone.startsWith("posix/") && zone in ZoneId.getAvailableZoneIds()

    private class SyntheticScope(val slot: Slot = Slot.A) {
        private var tick = 10L
        private var foreground = true
        private val authority = LeaseArbiter<Slot> { tick }
        private val request = authority.begin(slot, false)
        init {
            check(authority.approve(request))
            check(authority.deliver(request))
        }
        fun live() = foreground && authority.active(request)
        fun lock() { authority.revoke(request) }
        fun leave() { foreground = false }
        fun expire() { tick += 900_000L }
    }

    private inner class Fixture(val slot: Slot = Slot.A) : java.io.Closeable {
        // Check again before making any new fixture directory.
        private val guardedApp = requireDedicatedGuest(InstrumentationRegistry.getInstrumentation())
        private val root = File(guardedApp.noBackupFilesDir, "h9-proof-${newId()}").apply { check(mkdir()) }
        private val file = File(root,"member.db")
        val space = newId()
        private val key = ByteArray(32).also(SecureRandom()::nextBytes)
        val fields = WeightFields("61000.0", WeightUnit.g, "2026-12-29", "08:15", "Asia/Shanghai", 480)
        init { System.loadLibrary("sqlcipher") }

        fun <T> write(block: (OpenMember) -> T): T =
            MemberStore.attach(app, file.absolutePath, slot, space, key.copyOf(), !file.exists()).use(block)

        /**
         * Open the *same* fixture through the unchanged native Room database
         * and PreservingHelper only after the writer has closed. Never use a
         * production root or any MemberGate instance. In tests this is the only
         * raw row observation point. No source/target DTO or IPC is introduced.
         */
        fun <T> observe(block: (MemberDatabase) -> T): T {
            check(file.isFile)
            val pass = key.copyOf()
            try {
                val db=Room.databaseBuilder(app, MemberDatabase::class.java,file.absolutePath)
                    .openHelperFactory { cfg -> PreservingHelper(cfg, pass, false) }
                    .setJournalMode(RoomDatabase.JournalMode.TRUNCATE)
                    .build()
                try {
                    db.openHelper.readableDatabase.query("PRAGMA cipher_version").use { c ->
                        check(c.moveToFirst() && c.getString(0).isNotBlank())
                    }
                    db.members().verify(space,false)
                    return block(db)
                } finally { db.close() }
            } finally { pass.fill(0) }
        }

        fun save(member: OpenMember, fields: WeightFields = this.fields, parent: WeightVersion? = null): Pair<WeightDraft,WeightVersion> =
            member.writeWeight({ true }) {
                val draft = beginDraft(parent?.record, fields.unit, LocalDate.parse(fields.day))
                val current = saveDraft(draft.copy(version=draft.version+1,operation=newId(),fields=fields))
                val result = change(WeightChange(current.operation,current.record,current.parent,
                    if(parent==null) WeightAction.ADD else WeightAction.CORRECT,current))
                Pair(current,result)
            }

        fun grant() = WeightGrant(space,slot,"a".repeat(32),"b".repeat(32),1L,
            Instant.parse("2026-01-01T00:00:00Z"),Instant.parse("2027-01-01T00:00:00Z"),false)

        override fun close() {
            key.fill(0)
            check(root.name.startsWith("h9-proof-") && root.parentFile == app.noBackupFilesDir)
            // Each fixture owns only its randomly created root.
            check(root.deleteRecursively())
        }
    }

    private data class Witness(
        val record:String,val revision:String,val operation:String,val digest:String,val schema:Int,val source:String,
        val nativeInstance:String,val original:String,val unit:String,val scale:Int,val day:String,val minute:String,
        val zone:String,val offset:Int,val instantMinute:Long,val savedAt:Long
    )

    private fun exists(db: MemberDatabase, sql: String, space: String, record:String):Boolean =
        db.openHelper.readableDatabase.query(SimpleSQLiteQuery(sql,arrayOf<Any>(space,record))).use {
            check(it.moveToFirst())
            it.getInt(0)!=0
        }

    /**
     * Test fixture observation: returns a raw shape witness, not OD1 admission,
     * not origin identity allocation, authorization or a raw digest.
     */
    private fun witness(
        db: MemberDatabase, fixture: Fixture, scope: SyntheticScope, requestedSpace:String, record:String,
        afterRead: () -> Unit = {}
    ): Witness? {
        if (scope.slot!=Slot.A || fixture.slot!=Slot.A || requestedSpace!=fixture.space || !scope.live()) return null
        val selected = db.runInTransaction(Callable<Witness?> {
            if (!scope.live() || db.members().read()?.spaceId!=requestedSpace) return@Callable null
            val dao=db.weight()
            val head=dao.record(requestedSpace,record) ?: return@Callable null
            val rev=dao.revision(requestedSpace,head.currentRevision) ?: return@Callable null
            val history=dao.history(requestedSpace,record)
            if(history.size!=1 || history[0].revisionId!=rev.revisionId ||
                rev.recordId!=record || rev.spaceId!=requestedSpace || rev.action!="ADD" ||
                rev.parentRevision!=null || rev.schemaVersion!=1 || rev.source!="SELF_MANUAL" ||
                rev.sourceInstance!=requestedSpace || rev.operationId.isEmpty() ||
                !rev.digest.matches(Regex("[0-9a-f]{64}")) || rev.reason.isNotEmpty()) return@Callable null
            val operation=dao.operation(requestedSpace,rev.operationId) ?: return@Callable null
            if(operation.revisionId!=rev.revisionId || operation.digest!=rev.digest ||
                operation.recordId!=record || operation.spaceId!=requestedSpace) return@Callable null
            if(exists(db,"SELECT EXISTS(SELECT 1 FROM weight_draft WHERE spaceId=? AND recordId=?)",requestedSpace,record) ||
                db.outbox().blocked(record,rev.revisionId) ||
                exists(db,"SELECT EXISTS(SELECT 1 FROM weight_outbox WHERE spaceId=? AND recordId=?)",requestedSpace,record))
                return@Callable null
            // Keep exact original amount and clock evidence; do not serialize a
            // time/amount or assume a stable origin. Restrict to prepared common
            // positive manual-weight scope, no guessed offset or truncation.
            if(!rev.value.matches(Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")) ||
                rev.unit !in setOf("kg","g") || !h9ZoneAllowed(rev.zone) ||
                rev.offsetMinutes !in -840..840 || rev.savedAt<=0) return@Callable null
            val reading=runCatching {
                WeightFields(rev.value,WeightUnit.valueOf(rev.unit),rev.day,rev.time,rev.zone,rev.offsetMinutes).reading()
            }.getOrNull() ?: return@Callable null
            if(reading.precision!=rev.scale || reading.instantMinute!=rev.instantMinute ||
                reading.kilograms<=BigDecimal.ZERO || reading.kilograms>BigDecimal("1000") ||
                Instant.ofEpochSecond(Math.multiplyExact(reading.instantMinute,60L)).atOffset(ZoneOffset.UTC).year !in 1..9999)
                return@Callable null
            Witness(rev.recordId,rev.revisionId,rev.operationId,rev.digest,rev.schemaVersion,rev.source,
                rev.sourceInstance,rev.value,rev.unit,rev.scale,rev.day,rev.time,rev.zone,rev.offsetMinutes,
                rev.instantMinute,rev.savedAt)
        })
        afterRead()
        return if(scope.live()) selected else null
    }

    @Test fun guardRejectsWrongGuestProfilePackageAndZoneAliases() {
        fun matches(sdk:Int=36,hardware:String="ranchu",abi:String="x86_64",model:String="sdk_gphone64_x86_64",
            page:Long=4096L,raw:String="HDH8Current4K\n",pkg:String="org.healthdesk.preview",
            testPkg:String="org.healthdesk.preview.test",system:Boolean=true,unmanaged:Boolean=true)=
            h9FixtureMatches(sdk,hardware,abi,model,page,raw.toByteArray(Charsets.US_ASCII),pkg,testPkg,system,unmanaged)
        assertTrue(matches())
        assertTrue(matches(model="sdk_gphone16k_x86_64",page=16384L,raw="HDH8Current16K\n"))
        assertFalse(matches(sdk=35)); assertFalse(matches(hardware="qcom")); assertFalse(matches(abi="arm64-v8a"))
        assertFalse(matches(model="sdk_gphone16k_x86_64")); assertFalse(matches(page=16384L))
        assertFalse(matches(raw="HDH9Read4K\n")); assertFalse(matches(raw="HDH8Current4K"))
        assertFalse(matches(raw="HDH8Current4K\r\n")); assertFalse(matches(raw="")); assertFalse(matches(raw="x".repeat(65)))
        assertFalse(matches(pkg="org.healthdesk.preview.m5hc")); assertFalse(matches(testPkg="org.healthdesk.preview.m5hc.test"))
        assertFalse(matches(system=false)); assertFalse(matches(unmanaged=false))
        assertTrue(h9ZoneAllowed("Asia/Shanghai")); assertTrue(h9ZoneAllowed("America/New_York"))
        for(zone in listOf(""," ","localtime","right","posix","right/UTC","posix/Asia/Shanghai","+14:00","unknown/zone"))
            assertFalse(zone,h9ZoneAllowed(zone))
    }

    @Test fun fullSingleAddOriginalRowAndDistinctIdentity() {
        Fixture().use { f ->
            val (draft,fact)=f.write { f.save(it) }
            f.observe { db ->
                val observed=checkNotNull(witness(db,f,SyntheticScope(),f.space,fact.record))
                val row=db.weight().revision(f.space,fact.revision)!!
                assertEquals(draft.operation,observed.operation)
                assertEquals(row.digest,observed.digest) // native command digest, not OD1 raw hash
                assertEquals(fact.record,observed.record)
                assertEquals(fact.revision,observed.revision)
                assertEquals(f.space,observed.nativeInstance)
                assertEquals("SELF_MANUAL",observed.source)
                assertEquals(1,observed.schema)
                assertEquals("61000.0",observed.original)
                assertEquals("g",observed.unit)
                assertEquals(1,observed.scale)
                assertEquals(f.fields.day,observed.day)
                assertEquals(f.fields.time,observed.minute)
                assertEquals(f.fields.zone,observed.zone)
                assertEquals(480,observed.offset)
                assertEquals(fact.reading.instantMinute,observed.instantMinute)
                assertEquals(fact.savedAt,observed.savedAt)
                assertEquals(1,db.weight().history(f.space,fact.record).size)
                assertEquals(0,db.outbox().count())
                assertEquals(observed,witness(db,f,SyntheticScope(),f.space,fact.record))
            }
        }
    }

    @Test fun localValidButOutsideCommonDomainNeverBecomesWitness() {
        for(value in listOf("000.0","0.0","1000000.1")) Fixture().use { f ->
            val (_,fact)=f.write { f.save(it,f.fields.copy(value=value)) }
            f.observe { db ->
                assertEquals(value,db.weight().revision(f.space,fact.revision)!!.value)
                assertNull(witness(db,f,SyntheticScope(),f.space,fact.record))
            }
        }
    }

    @Test fun wrongMemberDelegateAndStaleLeaseNoWitness() {
        Fixture().use { f ->
            val (_,fact)=f.write { f.save(it) }
            f.observe { db ->
                assertNull(witness(db,f,SyntheticScope(),newId(),fact.record))
                assertNull(witness(db,f,SyntheticScope(Slot.B),f.space,fact.record))
                val stale=SyntheticScope().also { it.expire() }
                assertNull(witness(db,f,stale,f.space,fact.record))
                val lost=SyntheticScope()
                assertNull(witness(db,f,lost,f.space,fact.record) { lost.leave() })
                val revoked=SyntheticScope()
                assertNull(witness(db,f,revoked,f.space,fact.record) { revoked.lock() })
                assertNotNull(witness(db,f,SyntheticScope(),f.space,fact.record))
            }
        }
        Fixture(Slot.B).use { f ->
            val (_,fact)=f.write { f.save(it) }
            f.observe { db ->
                assertEquals("CAREGIVER_MANUAL",db.weight().revision(f.space,fact.revision)!!.source)
                assertNull(witness(db,f,SyntheticScope(),f.space,fact.record))
            }
        }
    }

    @Test fun minutePrecisionAndExplicitDstFoldRemainDistinct() {
        Fixture().use { f ->
            val fold=f.fields.copy(day="2026-11-01",time="01:30",zone="America/New_York",offsetMinutes=-240)
            val rows=f.write { member ->
                assertTrue(runCatching { fold.copy(offsetMinutes=null).reading() }.isFailure)
                assertTrue(runCatching { fold.copy(day="2026-03-08",time="02:30").reading() }.isFailure)
                listOf(f.save(member,fold).second,f.save(member,fold.copy(offsetMinutes=-300)).second)
            }
            f.observe { db ->
                val a=checkNotNull(witness(db,f,SyntheticScope(),f.space,rows[0].record))
                val b=checkNotNull(witness(db,f,SyntheticScope(),f.space,rows[1].record))
                assertEquals("01:30",a.minute)
                assertEquals("01:30",b.minute)
                assertEquals(-240,a.offset)
                assertEquals(-300,b.offset)
                assertEquals(60L,b.instantMinute-a.instantMinute)
                assertNotEquals(a.record,b.record)
            }
        }
    }

    @Test fun unprovedZoneAndOverflowingUtcYearStayLocal() {
        Fixture().use { f ->
            val local=f.fields.copy(day="0001-01-01",time="00:00",zone="+14:00",offsetMinutes=840)
            val (_,fact)=f.write { f.save(it,local) }
            assertEquals(0,Instant.ofEpochSecond(fact.reading.instantMinute*60L).atOffset(ZoneOffset.UTC).year)
            f.observe { db ->
                assertEquals(local.day,db.weight().revision(f.space,fact.revision)!!.day)
                assertNull(witness(db,f,SyntheticScope(),f.space,fact.record))
            }
        }
    }

    @Test fun correctionAndPendingDraftNeverFlatten() {
        Fixture().use { f ->
            val rows=f.write { member ->
                val first=f.save(member).second
                val changed=f.save(member,f.fields.copy(value="61000.1",reason="synthetic correction"),first).second
                val voidBase=f.save(member,f.fields.copy(value="61000.3")).second
                val voided=member.writeWeight({true}) {
                    change(WeightChange(newId(),voidBase.record,voidBase.revision,WeightAction.VOID,reason="synthetic void"))
                }
                val restored=member.writeWeight({true}) {
                    change(WeightChange(newId(),voided.record,voided.revision,WeightAction.RESTORE,reason="synthetic restore"))
                }
                val other=f.save(member,f.fields.copy(value="61000.2")).second
                member.writeWeight({true}) { beginDraft(other.record,WeightUnit.g,LocalDate.parse(f.fields.day)) }
                listOf(changed,other,restored)
            }
            f.observe { db ->
                assertEquals(2,db.weight().history(f.space,rows[0].record).size)
                assertNull(witness(db,f,SyntheticScope(),f.space,rows[0].record))
                assertNotNull(db.weight().draft(f.space))
                assertNull(witness(db,f,SyntheticScope(),f.space,rows[1].record))
                assertEquals(3,db.weight().history(f.space,rows[2].record).size)
                assertNull(witness(db,f,SyntheticScope(),f.space,rows[2].record))
            }
        }
    }

    @Test fun cancelledLegacyRowIsNotNewSyncPermission() {
        Fixture().use { f ->
            val (_,fact)=f.write { member ->
                f.save(member).also { (_,row) ->
                    val box=member.outbox(f.grant()) { true }
                    val batch=box.freeze(row.record,row.revision)
                    box.cancel(batch)
                    assertEquals(DeliveryState.CANCELLED,box.state(batch))
                }
            }
            f.observe { db ->
                assertFalse(db.outbox().blocked(fact.record,fact.revision))
                assertEquals(1,db.outbox().count())
                assertNull(witness(db,f,SyntheticScope(),f.space,fact.record))
            }
        }
    }

    @Test fun unknownAndPendingLegacyRowsRequireOriginalReview() {
        for(pending in listOf(true,false)) Fixture().use { f ->
            val (_,fact)=f.write { member ->
                f.save(member).also { (_,row) ->
                    val box=member.outbox(f.grant()) { true }
                    val batch=box.freeze(row.record,row.revision)
                    val task=box.claim(batch)
                    // No socket or network. Only invoke existing local fixture
                    // receipt-state transition; never get task bytes.
                    val result=if(pending) box.finish(task,batch,202,"pending")
                    else box.finish(task,null,503,"")
                    assertEquals(if(pending) DeliveryState.PENDING else DeliveryState.UNKNOWN,result)
                }
            }
            f.observe { db ->
                assertTrue(db.outbox().blocked(fact.record,fact.revision))
                assertEquals(1,db.outbox().count())
                assertNull(witness(db,f,SyntheticScope(),f.space,fact.record))
            }
        }
    }
}
