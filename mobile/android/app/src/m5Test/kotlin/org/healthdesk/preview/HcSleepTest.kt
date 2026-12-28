package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import org.healthdesk.contract.SleepMoment
import org.healthdesk.contract.SleepStage
import java.time.Instant
import java.security.SecureRandom
import org.junit.Assert.*
import org.junit.Test

class HcSleepTest {
    private val context=InstrumentationRegistry.getInstrumentation().targetContext
    private val space=newId()
    private val owner=HcOwner(space,Slot.A,1)
    private val path=context.noBackupFilesDir.resolve("sleep-"+space)
    private val key=ByteArray(32).also(SecureRandom()::nextBytes)
    private val now=Instant.parse("2026-12-27T03:00:00Z")
    private val provider=SyntheticHcProvider(HcDevice(36,0,HcAvailability.AVAILABLE,HcKind.entries.toSet()))
    private var active=true
    private val lease=object:MemberGate.ExperimentLease(){
        override fun live()=active
        override fun <T> commit(work:()->T):T { check(active);return work() }
    }
    private val auth=HcAuthority(owner,provider,{100},{now}) { active }
    private fun grant(kind:HcKind=HcKind.SLEEP)=auth.resolve(owner,auth.begin(owner,kind),true)!!
    private val permit=grant()
    private val a=SleepMoment(now.minusSeconds(7200),480,"Asia/Shanghai")
    private val b=SleepMoment(now.minusSeconds(3600),480,"Asia/Shanghai")
    private val row=HcSleep("synthetic.watch","session",1,a,b,listOf(SleepStage("rem",a.instant,b.instant)))
    private fun open(create:Boolean=true):OpenMember {
        System.loadLibrary("sqlcipher")
        return MemberStore.attach(context,path.path,Slot.A,space,key.copyOf(),create)
    }
    private fun feed(baseline:List<List<HcSleep>>,changes:List<List<HcSleep>> = emptyList())=SleepFeed(baseline,changes)
    private fun OpenMember.read(f:SleepFeed,reset:Boolean=false,p:HcAuthority.Permit=permit,who:HcOwner=owner,hook:()->Unit={})=
        collectSleep(this,lease,who,auth,p,f,now.minusSeconds(45*86400L),now,reset,hook)
    private fun fails(f:()->Unit)=assertTrue(runCatching(f).isFailure)

    @Test fun pagesIdempotenceRevisionTombstoneAndScope() {
        val later=row.copy(origin="synthetic.phone",start=b,end=b.copy(instant=now),stages=null)
        val f=feed(listOf(listOf(row,row),listOf(later)),listOf(listOf(row.copy(version=2,stages=null)),listOf(later.copy(version=2,deleted=true))))
        open().use { m ->
            val r=m.read(f)
            assertEquals(1,r.active);assertEquals(1,r.deleted);assertEquals(0,r.review)
            assertEquals(listOf("token","read","read","changes","changes"),f.calls)
            assertEquals(0,m.readWeight { history("session").size })
        }
        open(false).use { m ->
            f.calls.clear();val again=m.read(f)
            assertEquals(1,again.active);assertEquals(listOf("changes"),f.calls)
            f.expire();assertTrue(m.read(f).rebuilt);assertEquals(1,m.read(f,true).deleted)
        }
    }

    @Test fun nonlosslessAndCollidingSourcesAreNotAutoMerged() {
        val rows=listOf(row,row.copy(origin="synthetic.phone"),row.copy(id="bounds",stages=listOf(SleepStage("rem",a.instant,b.instant.plusSeconds(1)))),
            row.copy(id="wrong",end=b.copy(offsetMinutes=0)),row.copy(id="nostamp",end=b.copy(offsetMinutes=null,zoneId=null)),
            row.copy(id="badstage",stages=listOf(SleepStage("other",a.instant,b.instant))),row.copy(id="rev",version=null),
            row.copy(id="empty",stages=emptyList()),row.copy(id="raw",stages=listOf(SleepStage("light",a.instant,b.instant.plusNanos(1)))))
        val f=feed(listOf(rows,rows))
        open().use { m ->
            val r=m.read(f);assertEquals(1,r.active);assertEquals(8,r.review)
            assertEquals(8,m.read(f,true).review)
        }
    }

    @Test fun nullablePhasesAndRawSourceAreDurableAndNotSpanBased() {
        val segments=listOf(SleepStage("light",a.instant,a.instant.plusSeconds(60)),
            SleepStage("awake",a.instant.plusSeconds(60),a.instant.plusSeconds(120)),
            SleepStage("unknown",a.instant.plusSeconds(120),a.instant.plusSeconds(180)))
        val staged=row.copy(stages=segments)
        val other=row.copy(id="second",start=b,end=b.copy(instant=now),stages=null)
        open().use { m -> assertEquals(2,m.read(feed(listOf(listOf(staged,other)))).active) }
        val range=linkedMapOf<String,List<String?>>()
        net.zetetic.database.sqlcipher.SQLiteDatabase.openDatabase(path.path,key.copyOf(),null,
            net.zetetic.database.sqlcipher.SQLiteDatabase.OPEN_READONLY,null).use { db ->
            db.rawQuery("SELECT record,wake_day,elapsed_ms,staged_ms,known_asleep_ms,net_asleep_ms FROM hc_sleep_range",null).use { c ->
                while(c.moveToNext()) range[c.getString(0)]=(1..5).map { if(c.isNull(it)) null else c.getString(it) }
            }
            db.rawQuery("SELECT raw FROM hc_head WHERE record=?",arrayOf(row.id)).use { c ->
                assertTrue(c.moveToFirst());assertEquals(staged.raw(),c.getString(0))
            }
        }
        assertEquals(listOf("2026-12-27","3600000","180000","60000",null),range.getValue(row.id))
        assertEquals(listOf("2026-12-27","3600000",null,null,null),range.getValue(other.id))
        assertNotEquals(staged.raw(),row.copy(stages=null).raw())
    }

    @Test fun requiresOriginalPerTypeLeaseAndAtomicCommit() {
        val f=feed(listOf(listOf(row)))
        open().use { m ->
            fails {m.read(f,p=grant(HcKind.WEIGHT))};fails {m.read(f,who=owner.copy(slot=Slot.B))}
            assertTrue(f.calls.isEmpty())
            fails {m.read(f){provider.revoke(HcKind.SLEEP)}}
            val newPermit=grant();f.calls.clear()
            fails {m.read(f)};assertTrue(f.calls.isEmpty())
            fails {m.read(f,p=newPermit){active=false}}
            active=true;f.calls.clear()
            assertEquals(1,m.read(f,p=newPermit).active);assertEquals("token",f.calls.first())
        }
    }

    @Test fun overlappingReviewNeverPromotesOnReplayAfterDeleteAndReopen() {
        val other=row.copy(origin="different-app",id="conflict")
        val original=feed(listOf(listOf(row),listOf(other)),listOf(listOf(row.copy(version=2,deleted=true))))
        open().use { m ->
            val r=m.read(original);assertEquals(0,r.active);assertEquals(1,r.deleted);assertEquals(1,r.review)
        }
        open(false).use { m ->
            val replay=feed(listOf(listOf(other),listOf(other)),listOf(listOf(other)))
            repeat(2) {
                val r=m.read(replay,true)
                assertEquals(0,r.active);assertEquals(1,r.review)
            }
        }
    }

    @Test fun sameRevisionCannotWithdrawAnActiveSession() {
        val f=feed(listOf(listOf(row)),listOf(listOf(row.copy(deleted=true))))
        open().use { m ->
            val r=m.read(f)
            assertEquals(1,r.active);assertEquals(0,r.deleted);assertEquals(1,r.review)
        }
    }

    @Test fun narrowingWindowDoesNotRevealAnOldBoundaryCrossingSession() {
        // Old window legitimately held A. It starts one millisecond before the new window.
        val floor=a.instant.plusMillis(1)
        val within=row.copy(origin="new-window",id="subset",start=a.copy(instant=floor),stages=null)
        open().use { m ->
            assertEquals(1,m.read(feed(listOf(listOf(row)))).active)
            val r=collectSleep(m,lease,owner,auth,permit,feed(listOf(listOf(within))),floor,now)
            assertEquals(1,r.active);assertEquals(0,r.review)
        }
    }

    @Test fun reexpandedWindowDoesNotDoubleCountPreviouslyAdmittedOverlaps() {
        val floor=a.instant.plusMillis(1)
        val within=row.copy(origin="new-window",id="subset",start=a.copy(instant=floor),stages=null)
        open().use { m ->
            assertEquals(1,m.read(feed(listOf(listOf(row)))).active)
            val restricted=collectSleep(m,lease,owner,auth,permit,feed(listOf(listOf(within))),floor,now)
            assertEquals(1,restricted.active);assertEquals(0,restricted.review)
        }
        open(false).use { m ->
            val expanded=m.read(feed(listOf(listOf(row,within))),true)
            assertEquals(0,expanded.active);assertEquals(2,expanded.review)
            val repeated=m.read(feed(listOf(listOf(row,within,row,within))),true)
            assertEquals(0,repeated.active);assertEquals(2,repeated.review)
        }
    }

    @Test fun incompleteWindowRedactsEntireRecordAndStagesBeforeReturningThePage() {
        val floor=now.minusSeconds(10000)
        val outside=row.copy(id="out-of-window-secret",start=a.copy(instant=floor.minusMillis(1)))
        val invalidStage=row.copy(id="outside-stage-secret",stages=listOf(SleepStage("rem",floor.minusMillis(1),b.instant)))
        val f=feed(listOf(listOf(outside,invalidStage,row)))
        val safe=f.next(f.start("window",false),floor,now)!!.first
        assertEquals(3,safe.size)
        for((i,forbidden) in listOf(outside,invalidStage).withIndex()) {
            assertNotEquals(forbidden.id,safe[i].id);assertFalse(safe[i].raw().contains(forbidden.origin));assertNull(safe[i].stages)
        }
        assertEquals(row,safe.last())
    }
}
