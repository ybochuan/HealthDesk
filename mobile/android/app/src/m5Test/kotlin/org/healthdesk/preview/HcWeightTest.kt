package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.time.Instant
import java.security.SecureRandom
import org.junit.Assert.*
import org.junit.Test

class HcWeightTest {
    private val context=InstrumentationRegistry.getInstrumentation().targetContext
    private val space=newId()
    private val path=context.noBackupFilesDir.resolve("source-$space")
    private val key=ByteArray(32).also(SecureRandom()::nextBytes)
    private val owner=HcOwner(space,Slot.A,7)
    private val now=Instant.parse("2026-12-27T00:00:00Z")
    private val provider=SyntheticHcProvider(HcDevice(36,0,HcAvailability.AVAILABLE,HcKind.entries.toSet()))
    private var active=true
    private val lease=object:MemberGate.ExperimentLease(){
        override fun live()=active
        override fun <T> commit(work:()->T):T { check(active);return work() }
    }
    private val auth=HcAuthority(owner,provider,{1},{now}) { active }
    private fun grant()=auth.resolve(owner,auth.begin(owner,HcKind.WEIGHT),true)!!
    private val permit=grant()
    private val row=HcWeight("app.one","a",1,"61.200","kg",3,now.minusSeconds(99),480,"Asia/Shanghai")
    private val feed=WeightFeed(listOf(listOf(row,row),listOf(row.copy(origin="app.two"))),
        listOf(listOf(row.copy(version=2,value="62.000")),listOf(row.copy(origin="app.two",deleted=true))))
    private fun open(create:Boolean=true):OpenMember {
        System.loadLibrary("sqlcipher")
        return MemberStore.attach(context,path.path,Slot.A,space,key.copyOf(),create)
    }
    private fun OpenMember.sync(f:WeightFeed=feed,reset:Boolean=false,actor:HcOwner=owner,
        p:HcAuthority.Permit=permit,hook:()->Unit={}) =
        collectWeight(this,lease,actor,auth,p,f,now.minusSeconds(45*86400L),now,reset,hook)
    private fun rejected(block:()->Unit)=assertTrue(runCatching(block).isFailure)

    @Test fun baselineCatchupReplayDeletionAndReopen() {
        open().use {
            val result=it.sync()
            assertEquals(listOf("token","read","read","changes","changes"),feed.calls)
            assertEquals(1,result.active)
            assertEquals(1,result.deleted)
            assertEquals(0,result.review)
            assertTrue(result.gap)
            assertEquals(0,it.readWeight { history("a").size })
        }
        assertFalse(path.readBytes().toString(Charsets.ISO_8859_1).contains("61.200"))
        open(false).use {
            feed.calls.clear()
            assertEquals(1,it.sync().active)
            assertEquals(listOf("changes"),feed.calls)
            feed.expire()
            assertTrue(it.sync().rebuilt)
            assertEquals(1,it.sync(reset=true).deleted)
        }
    }

    @Test fun uncertainChangesAndNonLosslessFieldsAreQuarantined() {
        val unknown=row.copy(id="u",version=null)
        val rows=listOf(row,row.copy(value="62.000"),unknown,unknown.copy(value="60.000"),
            row.copy(id="x",precision=null),row.copy(id="y",offset=0),
            row.copy(id="z",at=now),row.copy(id="n",at=now.minusNanos(1)),
            row.copy(id="g",unit="g"),row.copy(id="m",at=now.minusSeconds(31*86400L)))
        open().use {
            val f=WeightFeed(listOf(rows,rows),emptyList())
            val result=it.sync(f)
            assertEquals(2,result.active)
            assertEquals(8,result.review)
            assertEquals(8,it.sync(f,true).review)
        }
    }

    @Test fun rollbackBeforeCommitAndResume() {
        open().use { m ->
            rejected { m.sync { error("rollback") } }
            feed.calls.clear()
            assertEquals(1,m.sync().active)
            assertEquals("token",feed.calls.first())
        }
    }

    @Test fun wrongOwnerAndLateRevocationDoNotAdvance() {
        open().use { m ->
            for(bad in listOf(owner.copy(slot=Slot.B),owner.copy(epoch=9),owner.copy(space=newId())))
                rejected { m.sync(actor=bad) }
            assertTrue(feed.calls.isEmpty())
            feed.afterRead={ provider.revoke(HcKind.WEIGHT) }
            rejected { m.sync() }
            feed.afterRead={}
            feed.calls.clear()
            assertEquals(1,m.sync(p=grant()).active)
            assertEquals("token",feed.calls.first())
        }
    }

    @Test fun expiredDuringFinalPageRollsBack() {
        open().use { m ->
            val f=WeightFeed(listOf(listOf(row)),listOf(listOf(row.copy(id="late"))))
            f.afterRead={ if(f.calls.last()=="changes") f.expire() }
            rejected { m.sync(f) }
        }
    }

    @Test fun emptyBaseline() {
        open().use { m ->
            m.sync()
            val result=m.sync(WeightFeed(emptyList(),emptyList()),true)
            assertEquals(0,result.active)
            assertEquals(0,result.deleted)
        }
    }

    @Test fun staleDeletion() {
        open().use { m ->
            val f=WeightFeed(listOf(listOf(row.copy(version=2))),listOf(listOf(row.copy(deleted=true))))
            assertEquals(1,m.sync(f).active)
        }
    }

    @Test fun lockDuringWriteAndLostSecondPageResume() {
        open().use { m ->
            rejected { m.sync { active=false } }
            active=true
            feed.calls.clear()
            feed.afterRead={ if(feed.calls.size==3) error("second page") }
            rejected { m.sync() }
            assertEquals(listOf("token","read","read"),feed.calls)
        }
        open(false).use { m ->
            feed.afterRead={}
            feed.calls.clear()
            assertEquals(1,m.sync().active)
            assertEquals(listOf("read","changes","changes"),feed.calls)
        }
    }

    @Test fun deletionFirstCannotResurrectOnReplay() {
        open().use { m ->
            val f=WeightFeed(emptyList(),listOf(listOf(row.copy(deleted=true)),listOf(row)))
            repeat(2) {
                val r=m.sync(f,true)
                assertEquals(0,r.active)
                assertEquals(1,r.deleted)
            }
        }
    }

    @Test fun expiryMarksLossOfContinuityEvenInsideThirtyDays() {
        open().use { m ->
            fun read()=collectWeight(m,lease,owner,auth,permit,feed,now.minusSeconds(500),now)
            assertFalse(read().gap)
            feed.expire()
            assertTrue(read().gap)
            assertTrue(read().gap)
        }
    }

    @Test fun providerWindowAndSourceInstances() {
        val floor=now.minusSeconds(30*86400L)
        val old=row.copy(id="forbidden",at=floor.minusMillis(1),value="72.400")
        val exact=row.copy(at=floor,offset=-300,zone="America/New_York")
        val f=WeightFeed(listOf(listOf(old,exact)),emptyList(),"other")
        val safe=f.next(f.start("window",false),floor,now)!!.first
        assertFalse(safe.any { it.id==old.id || it.value==old.value })
        open().use { m ->
            assertEquals(1,m.sync(f).active)
            assertEquals(1,m.sync(f).review)
            assertEquals(1,m.sync().deleted)
            assertEquals(0,m.sync(f).deleted)
        }
    }

    @Test fun revokeInsideTransactionAndWrongTypeNeverCommit() {
        open().use { m ->
            val wrong=auth.resolve(owner,auth.begin(owner,HcKind.SLEEP),true)!!
            rejected { m.sync(p=wrong) }
            assertTrue(feed.calls.isEmpty())
            rejected { m.sync { provider.revoke(HcKind.WEIGHT) } }
            feed.calls.clear()
            assertEquals(1,m.sync(p=grant()).active)
            assertEquals("token",feed.calls.first())
        }
    }

    @Test fun earlierConflictRemainsVisibleOnReplayAfterNewRevision() {
        val conflict=row.copy(value="62.000")
        val f=WeightFeed(listOf(listOf(row,conflict)),listOf(listOf(row.copy(version=2,value="63.000"))))
        open().use { m ->
            assertEquals(1,m.sync(f).review)
            assertEquals(1,m.sync(f,true).review)
        }
    }

    @Test fun changedWindowAndManualResetCannotEraseGap() {
        open().use { m ->
            fun read(seconds:Long,reset:Boolean=false)=
                collectWeight(m,lease,owner,auth,permit,feed,now.minusSeconds(seconds),now,reset)
            assertFalse(read(500).gap)
            assertTrue(read(400).gap)
            feed.expire()
            assertTrue(read(400).gap)
            assertTrue(read(400,true).gap)
        }
    }
}
