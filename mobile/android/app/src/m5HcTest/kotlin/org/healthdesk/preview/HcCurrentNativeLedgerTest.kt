package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import org.healthdesk.contract.LeaseArbiter
import org.json.JSONArray
import org.junit.Assert.*
import org.junit.Test
import java.security.SecureRandom
import java.time.Instant

/** Synthetic SQLCipher rows only. No platform health permission or provider call. */
class HcCurrentNativeLedgerTest {
    @Test fun retainedJournalDoesNotReappearAfterWindowDeleteOrRevocation() {
        val app=InstrumentationRegistry.getInstrumentation().targetContext
        val space=newId()
        val authority=LeaseArbiter<String>{0L}
        val ticket=authority.begin(space,false).also { check(authority.approve(it) && authority.deliver(it)) }
        val lease=object:MemberGate.ExperimentLease() {
            override fun live()=authority.active(ticket)
            override fun <T> commit(work:()->T)=authority.commit(ticket,{true},work)
        }
        val kind=HcKind.WEIGHT
        val source=JSONArray(listOf(space,"android.hc.v1",kind.name)).toString()
        val at=Instant.parse("2026-11-01T07:00:00Z")
        val from=at.minusSeconds(60);val end=at.plusSeconds(60)
        val r=HcWeight("writer","sdk",2,"61000.0","g",1,at,480,null)
        val item=r.prepare(from,end).copy(raw=JSONArray(listOf(r.raw(),listOf("sdk","writer","client",2,at.toString(),0,null),
            listOf(61000.0.toRawBits().toString(),28800))).toString(),sdkIdentity=HcSdkIdentity("client"))
        val key=HcLocalKey.Record(kind,r.origin,r.id)
        val bytes=ByteArray(32).also(SecureRandom()::nextBytes)
        System.loadLibrary("sqlcipher")
        MemberStore.attach(app,app.noBackupFilesDir.resolve("selected-$space").path,Slot.A,space,bytes,true).use {
            val store=it.sourceStore
            val first=HcCursor("scope","first",null,0)
            var allow=true
            fun lookup(serial:String)=decodeSdkHead(key,store.currentSdkHead(kind,r.origin,r.id,serial,lease,{check(allow)}),from,end)
            store.write(source,null,first,true,listOf(item),from.toEpochMilli(),end.toEpochMilli()) {}
            assertEquals("61000.0",(lookup(first.serial) as HcLocalFact.Weight).grams)
            assertSame(HcLocalFact.NotCurrent,lookup("old-serial"))
            allow=false;assertTrue(runCatching { lookup(first.serial) }.isFailure);allow=true
            val excluded=first.copy(token="out",serial=newId())
            store.write(source,first,excluded,false,emptyList(),from.toEpochMilli(),end.toEpochMilli(),excluded=setOf(r.id)) {}
            assertSame(HcLocalFact.NotCurrent,lookup(excluded.serial))
            val again=excluded.copy(token="again",serial=newId())
            store.write(source,excluded,again,true,listOf(item),from.toEpochMilli(),end.toEpochMilli()) {}
            assertTrue(lookup(again.serial) is HcLocalFact.Weight)
            val deleted=again.copy(token="deleted",serial=newId())
            store.write(source,again,deleted,false,emptyList(),from.toEpochMilli(),end.toEpochMilli(),deletions=listOf(r.id)) {}
            assertSame(HcLocalFact.NotCurrent,lookup(deleted.serial))
            authority.revoke(ticket)
            assertTrue(runCatching { lookup(deleted.serial) }.isFailure)
        }
    }
}
