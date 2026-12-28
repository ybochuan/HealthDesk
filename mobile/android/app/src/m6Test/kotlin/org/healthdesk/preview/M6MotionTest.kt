package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.security.SecureRandom
import java.time.LocalDate
import org.junit.Assert.*
import org.junit.Test

class M6MotionTest {
    private val ctx=InstrumentationRegistry.getInstrumentation().targetContext
    private val ids=Slot.entries.associateWith { newId() }
    private val keys=Slot.entries.associateWith { ByteArray(32).also(SecureRandom()::nextBytes) }
    private fun open(slot:Slot=Slot.A,create:Boolean=true):OpenMember {
        System.loadLibrary("sqlcipher")
        val id=ids.getValue(slot)
        return MemberStore.attach(ctx,ctx.noBackupFilesDir.resolve(id).path,slot,id,keys.getValue(slot).copyOf(),create)
    }
    private fun rejected(code:String, run:()->Unit) {
        val err=runCatching(run).exceptionOrNull()
        assertTrue("expected "+code+", got "+err,err is LocalFailure && err.failure.definition.code==code)
    }
    private val day=LocalDate.parse("2026-03-08")
    private fun at(d:String,t:String,o:Int?=null)=SleepClock(d,t,"America/New_York",o)
    private val walk=Workout(at("2026-03-07","23:50",-300),at("2026-03-09","00:00",-240),
        Sport.walk,Effort.light,"003.040","0000","synthetic")
    private val body=Dimensions(walk.start,Model.female,"0170.1000","","63","")

    @Test fun elapsedMinutesAndStartOnlyTotals() {
        assertTrue(deliveredCards.available.containsAll(listOf(CardId.activity,CardId.bodySize)))
        assertFalse(deliveredCards.defaults().any { it.id in motionCards })
        open().use { m ->
            val store=m.measurements.motion
            val row=store.change(MotionChange(walk,m.spaceId)){true}
            assertEquals(listOf(10L,1380L),row.parts.map { it.minutes })
            assertEquals(listOf(-300,-300),row.parts.map { it.offset })
            assertTrue(store.rows(CardId.activity,day.plusDays(1),day.plusDays(1)).isEmpty())
            assertEquals(row,store.rows(CardId.activity,day,day).single())
            for(n in listOf(7,30,90)) {
                val series=motionDays(listOf(row),day,n)
                assertTrue(series.dropLast(2).all { it.rows.isEmpty() })
                val start=series[n-2].total()
                assertEquals(1,start.starts)
                assertEquals(3040L,start.metres)
                assertEquals(0L,start.steps)
                val tail=series.last().total()
                assertEquals(1380L,tail.minutes)
                assertEquals(0,tail.starts)
                assertNull(tail.metres)
                assertNull(tail.steps)
            }
            val fall=walk.copy(start=at("2026-11-01","00:00"),end=at("2026-11-02","00:00"))
            assertEquals(1500L,store.change(MotionChange(fall,m.spaceId)){true}.parts.single().minutes)
        }
    }

    @Test fun durationPreviewRequiresTheSameClockRulesAsSave() {
        assertEquals(1390L,walk.previewMinutes())
        val travel=walk.copy(end=walk.end.copy(zone="Asia/Shanghai",offset=480))
        val unknown=walk.copy(start=walk.start.copy(zone=""),end=walk.end.copy(zone=""))
        for (invalid in listOf(travel,unknown,walk.copy(start=walk.end),walk.copy(start=at("2026-03-08","02:10")))) {
            assertNull(invalid.previewMinutes())
            rejected("input.invalid"){invalid.checked()}
        }
    }

    @Test fun timeFieldsAndPrecision() {
        for(bad in listOf(walk.copy(start=walk.end),walk.copy(distance=".2"),walk.copy(distance="1.0001"),
            walk.copy(steps="100000000"),walk.copy(steps="-1"),walk.copy(kind=null),
            walk.copy(start=at("2026-03-08","02:30")), walk.copy(end=walk.end.copy(zone="Asia/Shanghai")),
            walk.copy(start=at("2025-11-02","01:30")),walk.copy(note="a".repeat(501)))) {
            rejected("input.invalid"){bad.checked()}
        }
        for(s in listOf("0","500.0001","1.23456","-1","1E1","0.0","NaN")) {
            rejected("input.invalid"){body.copy(chest=s).checked()}
        }
        assertEquals("0500.0000",body.copy(hips="0500.0000").checked().hips)
        rejected("input.invalid"){Dimensions(body.start).checked()}
    }

    @Test fun perFieldLatestAndMissing() {
        open().use { m ->
            val store=m.measurements.motion
            val a=store.change(MotionChange(body,m.spaceId)){true}
            val b=store.change(MotionChange(body.copy(start=at("2026-03-07","23:55"),height="",waist="064.0"),m.spaceId)){true}
            val slice=motionDays(listOf(b,a),day,7)[5]
            assertEquals(2,slice.rows.size)
            assertEquals("0170.1000",slice.latest(SizeField.height))
            assertEquals("064.0",slice.latest(SizeField.waist))
            assertNull(slice.latest(SizeField.chest))
            assertNull(slice.latest(SizeField.hips))
            val v=store.change(b.next(ManualAction.VOID,"duplicate")){true}
            assertEquals("63",motionDays(listOf(a,v),day,7)[5].latest(SizeField.waist))
            assertTrue(store.rows(CardId.activity,day.minusDays(1),day).isEmpty())
        }
    }

    @Test fun rollbackIsolationAndImmutableHistory() {
        open().use { a -> open(Slot.B).use { b ->
            val store=a.measurements.motion
            for (input in listOf(walk,body)) {
                val cmd=MotionChange(input,a.spaceId)
                val first=store.change(cmd){true}
                assertEquals("SELF_MANUAL",first.source)
                assertEquals(first,store.change(cmd){true})
                val updated=if(input is Workout) input.copy(steps="128") else body.copy(chest="090.00")
                rejected("operation.conflict"){store.change(cmd.copy(input=updated)){true}}
                rejected("session.locked"){b.measurements.motion.change(cmd){true}}
                val edit=first.next(ManualAction.EDIT,"correction",updated)
                var calls=0
                rejected("session.locked"){store.change(edit){++calls==1}}
                assertEquals(1,store.history(cmd.record).size)
                val edited=store.change(edit){true}
                rejected("record.revisionConflict"){store.change(first.next(ManualAction.VOID,"stale")){true}}
                val voided=store.change(edited.next(ManualAction.VOID,"duplicate")){true}
                rejected("record.revisionConflict"){store.change(voided.next(ManualAction.RESTORE,"changed",input)){true}}
                val restored=store.change(voided.next(ManualAction.RESTORE,"undo")){true}
                assertEquals(updated,restored.input)
                assertEquals(4,store.history(cmd.record).size)
                assertTrue(b.measurements.motion.history(cmd.record).isEmpty())
                assertEquals("CAREGIVER_MANUAL",b.measurements.motion.change(MotionChange(input,b.spaceId)){true}.source)
            }
            rejected("restore.schemaUnsupported"){ a.verifyEmptyScope() }
        } }
        open(create=false).use { a ->
            val store=a.measurements.motion
            for (input in listOf(walk,body)) {
                val row=store.rows(input.card,day.minusDays(1),day).single()
                assertEquals(input,store.history(row.record).last().input)
            }
        }
    }

    @Test fun adjacencyOverlapAndRestore() {
        open().use { m ->
            val store=m.measurements.motion
            val old=store.change(MotionChange(walk,m.spaceId)){true}
            val next=walk.copy(start=walk.end,end=at("2026-03-09","00:30"))
            val after=store.change(MotionChange(next,m.spaceId)){true}
            rejected("activity.overlap"){store.change(after.next(ManualAction.EDIT,"earlier",next.copy(start=walk.start))){true}}
            val gone=store.change(old.next(ManualAction.VOID,"duplicate")){true}
            store.change(MotionChange(walk,m.spaceId)){true}
            rejected("activity.overlap"){store.change(gone.next(ManualAction.RESTORE,"undo")){true}}
        }
    }
}
