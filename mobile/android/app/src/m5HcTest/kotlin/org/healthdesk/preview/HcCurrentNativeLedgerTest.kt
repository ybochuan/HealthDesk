package org.healthdesk.preview

import android.os.Build
import android.os.ParcelFileDescriptor
import android.system.Os
import android.system.OsConstants
import androidx.test.platform.app.InstrumentationRegistry
import org.healthdesk.contract.LeaseArbiter
import org.healthdesk.contract.SleepMoment
import org.json.JSONArray
import org.junit.Assert.*
import org.junit.Test
import java.security.SecureRandom
import java.time.Instant

/** Real candidate Room + SQLCipher; strictly synthetic rows in unique isolated members.
 * No provider, permission mutation, production data or arbitrary device path. */
class HcCurrentNativeLedgerTest {
    private class GrantDenied: RuntimeException()
    private class ForcedRollback: RuntimeException()

    private val app=InstrumentationRegistry.getInstrumentation().targetContext
    private val space=newId()
    private val bytes=ByteArray(32).also(SecureRandom()::nextBytes)
    private val path=app.noBackupFilesDir.resolve("selected-$space")
    private val authority=LeaseArbiter<String>{0L}
    private val ticket=authority.begin(space,false).also { check(authority.approve(it) && authority.deliver(it)) }
    private val lease=object:MemberGate.ExperimentLease() {
        override fun live()=authority.active(ticket)
        override fun <T> commit(work:()->T)=authority.commit(ticket,{true},work)
    }
    private val at=Instant.parse("2026-11-01T07:00:00Z")
    private val from=at.minusSeconds(3600);private val end=at.plusSeconds(3600)
    private val kind=HcKind.WEIGHT
    private val row=HcWeight("writer","sdk",2,"61000.0","g",1,at,480,null)
    private val first=HcCursor("scope","first",null,0)
    private fun source(k:HcKind=kind)=JSONArray(listOf(space,"android.hc.v1",k.name)).toString()
    private fun open(create:Boolean=true,slot:Slot=Slot.A):OpenMember {
        check(Build.VERSION.SDK_INT==36 && Build.HARDWARE=="ranchu" &&
            Build.SUPPORTED_ABIS.first()=="x86_64" && app.packageName=="org.healthdesk.preview.m5hc")
        // The official 16 KiB system image has a different model identifier.
        // Bind the model/page-size pair and isolated AVD name, not an arbitrary emulator.
        val avdName=when {
            Build.MODEL=="sdk_gphone16k_x86_64" && Os.sysconf(OsConstants._SC_PAGESIZE)==16384L -> "HDM5Current16K"
            Build.MODEL=="sdk_gphone64_x86_64" && Os.sysconf(OsConstants._SC_PAGESIZE)==4096L -> "HDM5Current4K"
            else -> error("wrong synthetic image")
        }
        val shell=InstrumentationRegistry.getInstrumentation().uiAutomation
            .executeShellCommand("getprop ro.boot.qemu.avd_name")
        val actual=ParcelFileDescriptor.AutoCloseInputStream(shell).bufferedReader().use { it.readText().trim() }
        check(actual==avdName) { "wrong synthetic AVD" }
        System.loadLibrary("sqlcipher")
        return MemberStore.attach(app,path.path,slot,space,bytes.copyOf(),create)
    }
    private fun item(r:HcWeight=row,client:String="client"):HcPrepared =
        r.prepare(from,end).copy(raw=JSONArray(listOf(r.raw(),
            listOf(r.id,r.origin,client,r.version,at.toString(),0,null),
            listOf(r.value.toDouble().toRawBits().toString(),28800))).toString(),sdkIdentity=HcSdkIdentity(client))
    private fun lookup(store:HcLedger,serial:String,k:HcLocalKey.Record=HcLocalKey.Record(kind,row.origin,row.id),
                       grant:()->Unit={}):HcLocalFact =
        decodeSdkHead(k,store.currentSdkHead(k.kind,k.origin,k.id,serial,lease,grant),from,end)
    private fun value(store:HcLedger,serial:String)=(lookup(store,serial) as HcLocalFact.Weight).grams
    private fun write(store:HcLedger,expected:HcCursor?,next:HcCursor,rows:List<HcPrepared> = emptyList(),
                      baseline:Boolean=false,deleted:List<String> = emptyList(),excluded:Set<String> = emptySet(),
                      sourceKey:String=source(),validate:()->Unit={}) =
        store.write(sourceKey,expected,next,baseline,rows,from.toEpochMilli(),end.toEpochMilli(),
            deletions=deleted,excluded=excluded,validate=validate)

    private inline fun <reified E:Exception> expectFailure(block:()->Unit):E {
        // Do not accept assertion, linkage, SQLCipher boot, schema or unrelated runtime failures.
        try { block(); fail("expected " + E::class.java.simpleName) }
        catch(e:Exception) { if(e.javaClass==E::class.java) return e as E else throw e }
        throw AssertionError("expected failure")
    }

    @Test fun currentIdentityAndRevisionDoNotCrossSourcesOrReviews() {
        open().use {
            val store=it.sourceStore
            write(store,null,first,listOf(item()),baseline=true)
            assertEquals("61000.0",value(store,first.serial))
            assertSame(HcLocalFact.NotCurrent,lookup(store,"old-serial"))
            assertSame(HcLocalFact.NotCurrent,lookup(store,first.serial,HcLocalKey.Record(kind,"other",row.id)))
            assertSame(HcLocalFact.NotCurrent,lookup(store,first.serial,HcLocalKey.Record(kind,row.origin,"other")))
            val other=first.copy(token="other-source",serial=newId())
            write(store,null,other,listOf(item(row.copy(value="62000.0"))),true,sourceKey="not-sdk-scope")
            assertSame(HcLocalFact.NotCurrent,lookup(store,other.serial))
            val next=first.copy(token="v3",serial=newId())
            write(store,first,next,listOf(item(row.copy(version=3,value="63000.0"))))
            val fact=lookup(store,next.serial) as HcLocalFact.Weight
            assertEquals("63000.0",fact.grams);assertEquals(3L,fact.identity.revision)
            assertEquals("writer",fact.identity.origin);assertEquals("sdk",fact.identity.recordId)
            assertEquals("client",fact.identity.clientId);assertNull(fact.time.zoneId)
            val conflicted=next.copy(token="conflict",serial=newId())
            write(store,next,conflicted,listOf(item(row.copy(version=4,value="64000.0"),"wrong-client")))
            assertEquals("63000.0",value(store,conflicted.serial))
            assertEquals(1,store.progress(source(),1,false,false,kind).review)
        }
    }

    @Test fun failedPublishRestoresCursorAndHeadAcrossReopen() {
        val next=first.copy(token="v3",serial=newId())
        open().use {
            val store=it.sourceStore
            write(store,null,first,listOf(item()),baseline=true)
            val sentinel=ForcedRollback()
            assertSame(sentinel,expectFailure<ForcedRollback> {
                write(store,first,next,listOf(item(row.copy(version=3,value="63000.0")))) { throw sentinel }
            })
            assertEquals(first,store.cursor(source()))
            assertSame(HcLocalFact.NotCurrent,lookup(store,next.serial))
            assertEquals("61000.0",value(store,first.serial))
        }
        open(false).use {
            val store=it.sourceStore
            assertEquals(first,store.cursor(source()))
            assertEquals("61000.0",value(store,first.serial))
            write(store,first,next,listOf(item(row.copy(version=3,value="63000.0"))))
            assertSame(HcLocalFact.NotCurrent,lookup(store,first.serial))
            assertEquals("63000.0",value(store,next.serial))
        }
    }

    @Test fun retainedHistoryDoesNotReappearAfterWindowOrSdkDelete() {
        open().use {
            val store=it.sourceStore
            write(store,null,first,listOf(item()),baseline=true)
            assertEquals("61000.0",value(store,first.serial))
            val excluded=first.copy(token="out",serial=newId())
            write(store,first,excluded,excluded=setOf(row.id))
            assertSame(HcLocalFact.NotCurrent,lookup(store,excluded.serial))
            val again=excluded.copy(token="again",serial=newId())
            write(store,excluded,again,listOf(item()),baseline=true)
            assertEquals("61000.0",value(store,again.serial))
            val deleted=again.copy(token="deleted",serial=newId())
            write(store,again,deleted,deleted=listOf(row.id,"unknown"))
            assertSame(HcLocalFact.NotCurrent,lookup(store,deleted.serial))
            val replay=deleted.copy(token="late",serial=newId())
            write(store,deleted,replay,listOf(item(row.copy(version=9)),item(row.copy(id="unknown",version=9))))
            assertSame(HcLocalFact.NotCurrent,lookup(store,replay.serial))
            assertSame(HcLocalFact.NotCurrent,lookup(store,replay.serial,HcLocalKey.Record(kind,row.origin,"unknown")))
            assertEquals(0,store.progress(source(),1,false,false,kind).active)
        }
    }

    @Test fun grantAndLeaseAreRecheckedAndNeverReleaseOldHeadAfterRevoke() {
        open().use {
            val store=it.sourceStore
            write(store,null,first,listOf(item()),baseline=true)
            assertEquals("61000.0",value(store,first.serial))
            var calls=0
            val denied=GrantDenied()
            assertSame(denied,expectFailure<GrantDenied> {
                lookup(store,first.serial) { calls++;throw denied }
            })
            assertEquals(1,calls)
            calls=0
            assertSame(denied,expectFailure<GrantDenied> {
                lookup(store,first.serial) { if(++calls==2) throw denied }
            })
            assertEquals(2,calls) // before SELECT and after successful SELECT
            assertEquals("61000.0",value(store,first.serial))
            authority.revoke(ticket)
            assertFalse(lease.live())
            expectFailure<IllegalStateException> { lookup(store,first.serial) { calls++ } }
            assertEquals(2,calls) // invalid lease fails before the grant probe
        }
        open(false).use {
            assertEquals(first,it.sourceStore.cursor(source()))
            expectFailure<IllegalStateException> { lookup(it.sourceStore,first.serial) }
        }
    }

    @Test fun nativeSleepOnlyReleasesAdmittedEndpointsAndItsOwnScope() {
        val sleep=HcSleep("writer","night",2,SleepMoment(at.minusSeconds(1800),null,null),
            SleepMoment(at.plusSeconds(1800),480,null),null)
        val item=sleep.prepare(from,end).copy(raw=JSONArray(listOf(sleep.raw(),
            listOf(sleep.id,sleep.origin,"client",2,at.toString(),0,null),
            listOf(null,28800,emptyList<Int>()))).toString(),sdkIdentity=HcSdkIdentity("client"))
        val key=HcLocalKey.Record(HcKind.SLEEP,sleep.origin,sleep.id)
        open().use {
            val store=it.sourceStore
            write(store,null,first,listOf(item),true,sourceKey=source(HcKind.SLEEP))
            val fact=lookup(store,first.serial,key) as HcLocalFact.Sleep
            assertEquals(sleep.start,fact.start);assertEquals(sleep.end,fact.end)
            assertNull(fact.start.offsetMinutes);assertNull(fact.end.zoneId)
            assertEquals(2L,fact.identity.revision)
            assertSame(HcLocalFact.NotCurrent,lookup(store,first.serial,HcLocalKey.Record(kind,sleep.origin,sleep.id)))
        }
        // Opened same fixture as a caregiver does not confer SourceStore rights.
        open(false,Slot.B).use { member ->
            expectFailure<IllegalStateException> { lookup(member.sourceStore,first.serial,key) }
        }
    }
}
