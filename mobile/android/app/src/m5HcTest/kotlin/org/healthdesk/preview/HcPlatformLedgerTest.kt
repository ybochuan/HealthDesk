package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import org.healthdesk.contract.DailyStepRules
import org.healthdesk.contract.StepOriginKind
import org.junit.Assert.*
import org.junit.Test
import java.security.SecureRandom
import java.time.LocalDate

/** Pure synthetic rows. No permission requests or platform data reads. */
class HcPlatformLedgerTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val space = newId()
    private val key = ByteArray(32).also(SecureRandom()::nextBytes)
    private val day = checkNotNull(DailyStepRules.window(LocalDate.parse("2026-11-01"),"America/New_York"))
    private val from = day.start.instant.toEpochMilli()
    private val until = day.end.instant.toEpochMilli()
    private fun open(): OpenMember {
        System.loadLibrary("sqlcipher")
        return MemberStore.attach(context,context.noBackupFilesDir.resolve("platform-$space").path,
            Slot.A,space,key.copyOf(),true)
    }

    @Test fun segmentWithoutAggregateIsAGapNeverAnImputedZero() {
        val page = HcPage()
        page.day(day,null,emptySet(),null)
        assertTrue(page.rows.isEmpty())
        val source = "test.steps"
        val segment = HcSegment("walk","synthetic",from,until)
        open().use {
            val store = it.sourceStore
            val a = HcCursor("scope","a",null,0)
            val b = a.copy(token="b")
            store.write(source,null,a,true,emptyList(),from,until,segments=listOf(segment),stepSource=true) {}
            assertEquals(1,store.missingAggregates(source,page.emptyDays))
            assertEquals(0,store.missingAggregates("elsewhere",page.emptyDays))
            assertTrue(runCatching {
                store.write(source,a,b,false,emptyList(),from,until,deletions=listOf("walk"),stepSource=true) {
                    error("rollback")
                }
            }.isFailure)
            assertEquals(a,store.cursor(source))
            assertEquals(1,store.missingAggregates(source,page.emptyDays))
            store.write(source,a,b,false,emptyList(),from,until,deletions=listOf("walk"),stepSource=true) {}
            assertEquals(0,store.missingAggregates(source,page.emptyDays))
            assertEquals(0,store.progress(source,2,false,false,HcKind.STEPS).active)
        }
    }

    @Test fun knownSpnOnlyAndNoFabricatedSourceRanking() {
        val page = HcPage()
        val current = "com.android.healthconnect.phone.current"
        val other = "com.android.healthconnect.phone.other"
        page.day(day,0,setOf("android",current,other,"app.vendor"),current)
        assertTrue(page.emptyDays.isEmpty())
        val prepared = page.rows.single()
        assertEquals("source-incomplete",prepared.issue)
        val sample = (prepared.row as HcSteps).sample
        assertEquals(0L,sample.value)
        assertTrue(sample.sources.all { it.priority == 0 && it.zone == null })
        assertEquals(mapOf("android" to StepOriginKind.NATIVE_PHONE,current to StepOriginKind.DEVICE_SPN,
            other to StepOriginKind.UNKNOWN,"app.vendor" to StepOriginKind.VENDOR_APP),
            sample.sources.associate { it.dataOrigin to it.kind })
    }

    @Test fun movedOutsideWindowAndDeletedReviewsAreNoLongerCurrent() {
        val row = HcWeight("vendor","id",1,"61000.0","g",1,day.start.instant,0,null)
        val review = row.copy(id="review",precision=null)
        val data = listOf(row,review).map { it.prepare(day.start.instant,day.end.instant) }
        open().use {
            val store = it.sourceStore
            val a = HcCursor("scope","a",null,0)
            val b = a.copy(token="b")
            store.write("source",null,a,true,data,from,until) {}
            store.write("source",a,b,false,emptyList(),from,until,
                deletions=listOf("review","unknown"),excluded=setOf("id")) {}
            val result = store.progress("source",2,false,false,HcKind.WEIGHT)
            assertEquals(0,result.active)
            assertEquals(0,result.review)
            assertEquals(1,result.deleted)
        }
    }

    @Test fun sdkDeleteFirstAndKnownStepDeletesFenceLateReplay() {
        val weight = HcWeight("vendor","never-observed",1,"61000.0","g",1,day.start.instant,0,null)
            .prepare(day.start.instant,day.end.instant)
        val stepSource = "sdk-step"
        val visible = HcSegment("observed","fixed-synthetic-segment",from,until)
        val unseen = HcSegment("never-observed-step","fixed-unseen-segment",from,until)
        open().use {
            val store=it.sourceStore
            val a=HcCursor("scope","a",null,0)
            val b=a.copy(token="b")
            val c=b.copy(token="c")
            store.write("sdk-weight",null,a,true,emptyList(),from,until,deletions=listOf(weight.row.id)) {}
            store.write("sdk-weight",a,b,false,listOf(weight),from,until) {}
            assertEquals(0,store.progress("sdk-weight",2,false,false,HcKind.WEIGHT).active)
            assertEquals(0,store.progress("sdk-weight",2,false,false,HcKind.WEIGHT).review)
            store.write(stepSource,null,a,true,emptyList(),from,until,segments=listOf(visible),stepSource=true) {}
            assertEquals(1,store.missingAggregates(stepSource,listOf(day)))
            store.write(stepSource,a,b,false,emptyList(),from,until,deletions=listOf(visible.id,unseen.id),stepSource=true) {}
            assertEquals(0,store.missingAggregates(stepSource,listOf(day)))
            store.write(stepSource,b,c,true,emptyList(),from,until,segments=listOf(visible,unseen),stepSource=true) {}
            assertEquals(0,store.missingAggregates(stepSource,listOf(day)))
            assertEquals(c,store.cursor(stepSource))
        }
    }

    @Test fun sdkDeleteFenceIsAtomicAndSourceScoped() {
        val weight = HcWeight("vendor","same-id",1,"61000.0","g",1,day.start.instant,0,null)
            .prepare(day.start.instant,day.end.instant)
        open().use {
            val store=it.sourceStore
            val a=HcCursor("scope","a",null,0)
            val b=a.copy(token="b")
            val c=b.copy(token="c")
            store.write("sdk-weight",null,a,true,emptyList(),from,until) {}
            assertTrue(runCatching {
                store.write("sdk-weight",a,b,false,emptyList(),from,until,deletions=listOf(weight.row.id)) {
                    error("rollback")
                }
            }.isFailure)
            assertEquals(a,store.cursor("sdk-weight"))
            store.write("sdk-weight",a,b,false,listOf(weight),from,until) {}
            assertEquals(1,store.progress("sdk-weight",2,false,false,HcKind.WEIGHT).active)
            store.write("sdk-weight",b,c,false,listOf(weight),from,until,deletions=listOf(weight.row.id)) {}
            assertEquals(0,store.progress("sdk-weight",3,false,false,HcKind.WEIGHT).active)
            assertEquals(1,store.progress("sdk-weight",3,false,false,HcKind.WEIGHT).deleted)
            store.write("independent-source",null,a,true,listOf(weight),from,until) {}
            assertEquals(1,store.progress("independent-source",1,false,false,HcKind.WEIGHT).active)
        }
    }

    @Test fun sdkWindowClipKeepsOnlyAuthorizedIntervalIndex() {
        val dayStart=day.start.instant
        val dayEnd=day.end.instant
        val after=dayEnd.plusSeconds(600)
        val late=sdkStepIndex(dayEnd.minusSeconds(600),after,dayStart,after,dayEnd)!!
        assertEquals(dayEnd.minusSeconds(600).toEpochMilli(),late.start)
        assertEquals(until,late.end)
        assertFalse(late.keepRaw)
        val early=sdkStepIndex(dayStart.minusSeconds(600),dayStart.plusSeconds(600),dayStart,after,dayEnd)!!
        assertEquals(from,early.start)
        assertFalse(early.keepRaw)
        assertNull(sdkStepIndex(dayEnd,after,dayStart,after,dayEnd))
        assertTrue(sdkStepIndex(dayStart,dayEnd,dayStart,after,dayEnd)!!.keepRaw)
        open().use {
            val store=it.sourceStore
            val a=HcCursor("scope","a",null,0)
            store.write("sdk-step",null,a,true,emptyList(),from,after.toEpochMilli(),
                segments=listOf(HcSegment("partial",null,late.start,late.end)),stepSource=true) {}
            assertEquals(1,store.missingAggregates("sdk-step",listOf(day)))
            store.write("sdk-step",a,a.copy(token="b"),false,emptyList(),from,after.toEpochMilli(),
                deletions=listOf("partial"),stepSource=true) {}
            assertEquals(0,store.missingAggregates("sdk-step",listOf(day)))
        }
        net.zetetic.database.sqlcipher.SQLiteDatabase.openDatabase(
            context.noBackupFilesDir.resolve("platform-$space").path,key.copyOf(),null,0,null
        ).use { db ->
            db.rawQuery("SELECT count(*) FROM hc_step_segment WHERE record='partial'",null).use {
                assertTrue(it.moveToFirst())
                assertEquals(0,it.getInt(0))
            }
        }
    }

    @Test fun sdkVersionsDoNotCrossClientOrOriginIdentity() {
        val raw = HcWeight("vendor","same-record",1,"61000.0","g",1,day.start.instant,0,null)
        fun candidate(r:HcWeight, client:String?) = r.copy(version=sdkComparableVersion(client,r.version ?: 0))
            .prepare(day.start.instant,day.end.instant).copy(sdkIdentity=HcSdkIdentity(client))
        assertNull(sdkComparableVersion(null,42))
        assertNull(sdkComparableVersion(" ",42))
        assertEquals(42L,sdkComparableVersion("c",42))
        open().use {
            val store=it.sourceStore
            val a=HcCursor("scope","a",null,0)
            val b=a.copy(token="b")
            val c=b.copy(token="c")
            val d=c.copy(token="d")
            store.write("sdk-weight",null,a,true,listOf(candidate(raw,"client-a")),from,until) {}
            store.write("sdk-weight",a,b,false,listOf(candidate(raw.copy(version=2,value="62000.0"),"client-a")),from,until) {}
            assertEquals(1,store.progress("sdk-weight",2,false,false,HcKind.WEIGHT).active)
            store.write("sdk-weight",b,c,false,listOf(candidate(raw.copy(version=3,value="63000.0"),"client-b")),from,until) {}
            store.write("sdk-weight",c,d,false,listOf(candidate(raw.copy(origin="other",version=3),"client-a")),from,until) {}
            val result=store.progress("sdk-weight",4,false,false,HcKind.WEIGHT)
            assertEquals(1,result.active)
            assertEquals(2,result.review)
        }
    }
}
