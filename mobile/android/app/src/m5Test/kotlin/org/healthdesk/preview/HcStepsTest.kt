package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import org.healthdesk.contract.*
import java.time.Instant
import java.time.LocalDate
import java.security.SecureRandom
import net.zetetic.database.sqlcipher.SQLiteDatabase
import org.junit.Assert.*
import org.junit.Test

class HcStepsTest {
    private val context=InstrumentationRegistry.getInstrumentation().targetContext
    private val space=newId()
    private val owner=HcOwner(space,Slot.A,1)
    private val path=context.noBackupFilesDir.resolve("steps-"+space)
    private val key=ByteArray(32).also(SecureRandom()::nextBytes)
    private val now=Instant.parse("2026-12-27T03:00:00Z")
    private val zone="Asia/Shanghai"
    private val provider=SyntheticHcProvider(HcDevice(36,0,HcAvailability.AVAILABLE,HcKind.entries.toSet()))
    private var active=true
    private val lease=object:MemberGate.ExperimentLease(){
        override fun live()=active
        override fun <T> commit(work:()->T):T { check(active);return work() }
    }
    private val auth=HcAuthority(owner,provider,{100},{now}) { active }
    private fun grant(kind:HcKind=HcKind.STEPS)=auth.resolve(owner,auth.begin(owner,kind),true)!!
    private val permit=grant()
    private fun open(create:Boolean=true):OpenMember {
        System.loadLibrary("sqlcipher")
        return MemberStore.attach(context,path.path,Slot.A,space,key.copyOf(),create)
    }
    private fun data(day:String="2026-12-24",z:String=zone,count:Long?=1234L,
        presence:StepPresence=StepPresence.VALUE,version:Long?=1):HcSteps {
        val d=LocalDate.parse(day)
        val window=checkNotNull(DailyStepRules.window(d,z))
        val src=listOf(StepOrigin("fixture.android",null,StepOriginKind.NATIVE_PHONE,1,z),
            StepOrigin("fixture.vendor","fixture-spn",StepOriginKind.VENDOR_APP,2,z))
        val end=if(presence==StepPresence.PROVISIONAL) SleepMoment(now,480,z) else window.end
        return HcSteps(HcSteps.AGGREGATOR,window.id,version,StepSample(d,window.start,end,count,presence,
            "count",DailyStepRules.RULE,true,if(presence==StepPresence.NO_RECORD) emptyList() else src))
    }
    private fun feed(base:List<List<HcSteps>>,changes:List<List<HcSteps>> = emptyList())=StepsFeed(base,changes)
    private fun OpenMember.read(f:StepsFeed,reset:Boolean=false,p:HcAuthority.Permit=permit,who:HcOwner=owner,
        from:Instant=now.minusSeconds(45*86400L),hook:()->Unit={}) =
        collectSteps(this,lease,who,auth,p,f,from,now,reset,hook)
    private fun fails(f:()->Unit)=assertTrue(runCatching(f).isFailure)
    private fun <T> db(f:(SQLiteDatabase)->T)=SQLiteDatabase.openDatabase(path.path,key.copyOf(),null,
        SQLiteDatabase.OPEN_READONLY,null).use(f)
    private fun SQLiteDatabase.count(table:String)=rawQuery("SELECT count(*) FROM "+table,null).use {
        assertTrue(it.moveToFirst());it.getInt(0)
    }

    @Test fun zeroMissingNoRecordAndTodayAreNotInventedOrStoredTogether() {
        val zero=data(count=0)
        val missing=data("2026-12-25",count=null,presence=StepPresence.EXPLICIT_MISSING)
        val absent=data("2026-12-26",count=null,presence=StepPresence.NO_RECORD,version=null)
        val today=data("2026-12-27",count=237,presence=StepPresence.PROVISIONAL,version=null)
        val f=feed(listOf(listOf(zero,zero,missing),listOf(absent,today,today)))
        open().use { m ->
            val r=m.read(f)
            assertEquals(2,r.active);assertEquals(0,r.review)
            assertEquals(1,r.stepZero);assertEquals(1,r.stepMissing)
            assertEquals(1,r.stepNoRecord);assertEquals(237L,r.stepToday)
            assertFalse(r.stepTransientConflict)
            assertEquals(listOf("token","read","read","changes"),f.calls)
        }
        db { d ->
            assertEquals(2,d.count("hc_event"));assertEquals(2,d.count("hc_head"));assertEquals(2,d.count("hc_step_day"))
            d.rawQuery("SELECT record,count FROM hc_step_day ORDER BY date",null).use {
                assertTrue(it.moveToNext());assertEquals(zero.id,it.getString(0));assertEquals(0L,it.getLong(1));assertFalse(it.isNull(1))
                assertTrue(it.moveToNext());assertEquals(missing.id,it.getString(0));assertTrue(it.isNull(1));assertFalse(it.moveToNext())
            }
            d.rawQuery("SELECT raw FROM hc_head WHERE record=?",arrayOf(zero.id)).use {
                assertTrue(it.moveToFirst());assertEquals(zero.raw(),it.getString(0))
                assertTrue(it.getString(0).contains("fixture-spn"));assertTrue(it.getString(0).contains("NATIVE_PHONE"))
            }
        }
        open(false).use { m ->
            val delta=m.read(f)
            assertEquals(2,delta.active);assertEquals(0,delta.stepNoRecord);assertNull(delta.stepToday)
            assertEquals(1,m.read(f,true).stepNoRecord)
        }
    }

    @Test fun changedAggregateNeedsReviewAndNeitherAbsenceNorReplayDeletesIt() {
        val row=data()
        val changed=row.copy(version=2,sample=row.sample.copy(value=9000))
        val absent=row.copy(version=null,sample=row.sample.copy(value=null,presence=StepPresence.NO_RECORD,sources=emptyList()))
        val f=feed(listOf(listOf(row,row)),listOf(listOf(changed),listOf(absent)))
        open().use { m ->
            val r=m.read(f);assertEquals(1,r.active);assertEquals(1,r.review);assertEquals(1,r.stepNoRecord)
            val rr=m.read(f,true);assertEquals(1,rr.active);assertEquals(1,rr.review)
        }
        db { d ->
            d.rawQuery("SELECT count FROM hc_step_day",null).use { assertTrue(it.moveToFirst());assertEquals(1234L,it.getLong(0)) }
            assertEquals(2,d.count("hc_event"))
        }
        // Exact same rev deletion must not retire a day; only original identity and newer rev may.
        val d=feed(listOf(listOf(row)),listOf(listOf(row.copy(deleted=true))))
        open(false).use { m ->
            val r=m.read(d,true);assertEquals(1,r.active);assertEquals(0,r.deleted);assertEquals(1,r.review)
            val legitimate=feed(listOf(listOf(row)),listOf(listOf(changed,row.copy(version=3,deleted=true))))
            val good=m.read(legitimate,true);assertEquals(0,good.active);assertEquals(1,good.deleted);assertEquals(1,good.review)
            val replay=m.read(legitimate,true);assertEquals(1,replay.deleted);assertEquals(1,replay.review)
        }
        db { d -> assertEquals(0,d.count("hc_step_day")) }
    }

    @Test fun malformedIdentitySourceWindowAndCrossZoneAreReviewOnly() {
        val a=data()
        val rows=listOf(a,data(z="America/New_York"),a.copy(id="unstable"),
            a.copy(origin="other-aggregate"),a.copy(version=null),a.copy(sample=a.sample.copy(rule="sum")),
            a.copy(sample=a.sample.copy(sources=listOf(a.sample.sources[0],a.sample.sources[0]))),
            a.copy(sample=a.sample.copy(end=a.sample.end.copy(zoneId="UTC"))),
            a.copy(sample=a.sample.copy(end=a.sample.end.copy(instant=a.sample.end.instant.minusSeconds(1)))))
        open().use { m ->
            val r=m.read(feed(listOf(rows,rows)))
            assertEquals(1,r.active);assertEquals(8,r.review)
            assertEquals(8,m.read(feed(listOf(rows)),true).review)
        }
        db { d -> assertEquals(1,d.count("hc_step_day")) }
    }

    @Test fun reviewCollisionCannotPromoteAfterOtherDayIsDeleted() {
        val row=data()
        val collision=data(z="America/New_York")
        val f=feed(listOf(listOf(row),listOf(collision)),listOf(listOf(row.copy(version=2,deleted=true))))
        open().use { m ->
            val r=m.read(f);assertEquals(0,r.active);assertEquals(1,r.deleted);assertEquals(1,r.review)
        }
        open(false).use { m ->
            repeat(2) {
                val r=m.read(feed(listOf(listOf(collision,collision))),true)
                assertEquals(0,r.active);assertEquals(1,r.review)
            }
        }
        db { d -> assertEquals(0,d.count("hc_step_day")) }
    }

    @Test fun perTypeOwnerLateRevocationAndPageAtomicityAreFenced() {
        val f=feed(listOf(listOf(data())))
        open().use { m ->
            fails { m.read(f,p=grant(HcKind.SLEEP)) }
            fails { m.read(f,who=owner.copy(slot=Slot.B)) }
            assertTrue(f.calls.isEmpty())
            f.afterRead={provider.revoke(HcKind.STEPS)}
            fails { m.read(f) }
            f.afterRead={}
            val p=grant();f.calls.clear()
            fails { m.read(f,p=p){provider.revoke(HcKind.STEPS)} }
            fails { m.read(f,p=p) };val latest=grant();f.calls.clear()
            fails { m.read(f,p=latest){active=false} };active=true;f.calls.clear()
            val r=m.read(f,p=latest)
            assertEquals(1,r.active);assertEquals("token",f.calls.first())
        }
        db { d -> assertEquals(1,d.count("hc_event"));assertEquals(1,d.count("hc_step_day")) }
    }

    @Test fun rejectsHistoryBoundaryAndRestartsExpiredTokenWithoutDuplicates() {
        val row=data()
        val from=row.sample.start.instant.plusMillis(1)
        val f=feed(listOf(listOf(row)))
        val scoped=f.next(f.start("x",false),from,now)!!.first.single()
        assertNotEquals(row.id,scoped.id)
        assertFalse(scoped.raw().contains("fixture.vendor"))
        assertNull(scoped.sample.value)
        assertTrue(scoped.sample.sources.isEmpty())
        val fresh=feed(listOf(listOf(row)))
        open().use { m ->
            val r=m.read(fresh,from=from);assertEquals(0,r.active);assertEquals(1,r.review)
            assertEquals(1,m.read(fresh).active)
            fresh.expire();assertTrue(m.read(fresh).rebuilt)
            assertEquals(1,m.read(fresh,true).active)
        }
        db { d -> assertEquals(1,d.count("hc_step_day")) }
    }

    @Test fun conflictingTemporaryTodayIsNeverSummedOrPersisted() {
        val r=data("2026-12-27",count=50,presence=StepPresence.PROVISIONAL,version=null)
        val other=r.copy(sample=r.sample.copy(value=60))
        val f=feed(listOf(listOf(r,other,r)))
        open().use { m ->
            val view=m.read(f)
            assertEquals(0,view.active);assertNull(view.stepToday);assertTrue(view.stepTransientConflict)
        }
        db { d -> assertEquals(0,d.count("hc_event"));assertEquals(0,d.count("hc_head")) }
    }

    @Test fun currentDayWithInvalidPresenceNeverPersistsAnAmount() {
        val today=data("2026-12-27",count=51,presence=StepPresence.PROVISIONAL,version=null)
        val invalid=today.copy(version=1,sample=today.sample.copy(presence=StepPresence.VALUE))
        open().use { m ->
            val r=m.read(feed(listOf(listOf(invalid))))
            assertEquals(0,r.active);assertEquals(0,r.review);assertNull(r.stepToday)
            assertTrue(r.stepTransientConflict)
        }
        db { d -> assertEquals(0,d.count("hc_event"));assertEquals(0,d.count("hc_head")) }
    }

    @Test fun unchangedAggregateCanAdvanceRevisionButNeverReplaceOnStaleDelete() {
        val r=data()
        val advanced=r.copy(version=2)
        open().use { m ->
            val v=m.read(feed(listOf(listOf(r)),listOf(listOf(advanced),listOf(r.copy(deleted=true)))))
            assertEquals(1,v.active);assertEquals(1,v.review);assertEquals(0,v.deleted)
        }
        db { d -> d.rawQuery("SELECT revision,raw FROM hc_head",null).use {
            assertTrue(it.moveToFirst());assertEquals(2L,it.getLong(0));assertEquals(advanced.raw(),it.getString(1))
        } }
    }

    @Test fun unknownZoneAndFalseHistoricDateCannotPersistUnprovenPartialCounts() {
        val today=data("2026-12-27",count=51,presence=StepPresence.PROVISIONAL,version=null)
        val unknown=today.copy(version=1,sample=today.sample.copy(
            start=today.sample.start.copy(zoneId=null),end=today.sample.end.copy(zoneId=null),presence=StepPresence.VALUE))
        val falseHistorical=today.copy(version=1,sample=today.sample.copy(
            date=LocalDate.parse("2026-12-26"),value=99,presence=StepPresence.VALUE))
        open().use { m ->
            val r=m.read(feed(listOf(listOf(unknown,falseHistorical))))
            assertEquals(0,r.active);assertEquals(2,r.review);assertNull(r.stepToday)
        }
        db { d ->
            d.rawQuery("SELECT raw FROM hc_event",null).use { c ->
                var rows=0
                while(c.moveToNext()){
                    val raw=org.json.JSONArray(c.getString(0));rows++
                    assertTrue("unproven amount must not be durable",raw.isNull(7))
                    assertTrue(raw.getBoolean(15))
                }
                assertEquals(2,rows)
            }
            assertEquals(0,d.count("hc_head"))
        }
    }

    @Test fun pendingHigherRevisionFencesOlderAndSameRevisionDeletion() {
        val original=data()
        val uncertain=original.copy(version=3,sample=original.sample.copy(value=990))
        val oldDelete=original.copy(version=2,deleted=true)
        val collidingDelete=original.copy(version=3,deleted=true)
        val f=feed(listOf(listOf(original)),listOf(listOf(uncertain),listOf(oldDelete),listOf(collidingDelete)))
        open().use { m ->
            val blocked=m.read(f)
            assertEquals(1,blocked.active);assertEquals(0,blocked.deleted);assertEquals(3,blocked.review)
            val legitimate=m.read(feed(listOf(listOf(original)),listOf(listOf(uncertain,original.copy(version=4,deleted=true)))),true)
            assertEquals(0,legitimate.active);assertEquals(1,legitimate.deleted);assertEquals(1,legitimate.review)
        }
        db { d -> assertEquals(0,d.count("hc_step_day")) }
    }

    @Test fun pendingHigherRevisionAlsoFencesOldAndSameRevisionUnchangedValues() {
        val original=data()
        val uncertain=original.copy(version=3,sample=original.sample.copy(value=990))
        val old=original.copy(version=2)
        val colliding=original.copy(version=3)
        open().use { m ->
            val blocked=m.read(feed(listOf(listOf(original)),listOf(listOf(uncertain),listOf(old),listOf(colliding))))
            assertEquals(1,blocked.active);assertEquals(2,blocked.review)
        }
        db { d -> d.rawQuery("SELECT revision,raw FROM hc_head",null).use {
            assertTrue(it.moveToFirst());assertEquals(1L,it.getLong(0));assertEquals(original.raw(),it.getString(1))
        } }
        val advanced=original.copy(version=4)
        open(false).use { m ->
            val v=m.read(feed(listOf(listOf(original)),listOf(listOf(uncertain,advanced))),true)
            assertEquals(1,v.active);assertEquals(1,v.review)
        }
        db { d -> d.rawQuery("SELECT revision,raw FROM hc_head",null).use {
            assertTrue(it.moveToFirst());assertEquals(4L,it.getLong(0));assertEquals(advanced.raw(),it.getString(1))
        } }
    }

    @Test fun sourceIncompleteAndUnverifiedAreSeparateReviewProjection() {
        val valid=data("2026-12-23")
        val base=data()
        val incomplete=base.copy(sample=base.sample.copy(completeSources=false))
        val src=data("2026-12-25")
        val unproven=src.copy(sample=src.sample.copy(sources=listOf(src.sample.sources.first().copy(kind=StepOriginKind.UNKNOWN))))
        val other=data("2026-12-26")
        val invalidRule=other.copy(sample=other.sample.copy(rule="sum-of-apps"))
        val f=feed(listOf(listOf(valid,incomplete,unproven,invalidRule)))
        open().use { m ->
            repeat(2) {
                val v=m.read(f,it==1)
                assertEquals(1,v.active);assertEquals(3,v.review);assertEquals(2,v.stepIncompleteSources)
            }
        }
    }

    @Test fun scopeExpansionCannotDoubleCountPreviouslyAdmittedOverlappingDays() {
        val a=data()
        val b=data(z="America/New_York")
        open().use { m ->
            assertEquals(1,m.read(feed(listOf(listOf(a)))).active)
            val restricted=m.read(feed(listOf(listOf(b))),from=b.sample.start.instant)
            assertEquals(1,restricted.active);assertEquals(0,restricted.review)
        }
        open(false).use { m ->
            val expanded=m.read(feed(listOf(listOf(a,b))),true)
            assertEquals(0,expanded.active);assertEquals(2,expanded.review)
            val repeated=m.read(feed(listOf(listOf(a,b,a,b))),true)
            assertEquals(0,repeated.active);assertEquals(2,repeated.review)
        }
    }

    @Test fun threeTypesStayIndependentAndManualWeightIsUntouched() {
        val row=data()
        open().use { m ->
            val w=grant(HcKind.WEIGHT);val ordered=syntheticWeightFeed(now)
            assertEquals(2,collectWeight(m,lease,owner,auth,w,ordered,now.minusSeconds(45*86400L),now).active)
            val sleep=grant(HcKind.SLEEP);val sessions=syntheticSleepFeed(now)
            assertEquals(1,collectSleep(m,lease,owner,auth,sleep,sessions,now.minusSeconds(45*86400L),now).active)
            assertEquals(1,m.read(feed(listOf(listOf(row)))).active)
            assertEquals(0,m.readWeight { history(row.id).size })
        }
        db { d ->
            assertEquals(3,d.count("hc_cursor"))
            assertEquals(1,d.count("hc_step_day"))
            assertEquals(1,d.count("hc_sleep_range"))
        }
    }
}
