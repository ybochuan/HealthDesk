package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.security.SecureRandom
import java.time.LocalDate
import org.junit.Assert.*
import org.junit.Test

class M6MeasureTest {
    private val ctx=InstrumentationRegistry.getInstrumentation().targetContext
    private val ids=Slot.entries.associateWith { newId() }
    private val keys=Slot.entries.associateWith { ByteArray(32).also(SecureRandom()::nextBytes) }
    private val day=LocalDate.parse("2026-12-24")
    private fun open(slot:Slot=Slot.A,create:Boolean=true):OpenMember {
        System.loadLibrary("sqlcipher")
        val id=ids.getValue(slot)
        return MemberStore.attach(ctx,ctx.noBackupFilesDir.resolve(id).path,slot,id,keys.getValue(slot).copyOf(),create)
    }
    private fun input(kind:Metric,value:String,second:String="",scene:String="")=
        ManualInput(kind,value,second,scene,"sample",day.toString(),"08:24","Asia/Shanghai",480)
    private fun reject(block:()->Unit) {
        assertTrue(runCatching(block).exceptionOrNull() is LocalFailure)
    }
    private fun checkFlow(fields:ManualInput) {
        val add=ManualChange(fields,ids.getValue(Slot.A))
        open().use { a ->
            val store=a.measurements
            val first=store.change(add){true}
            assertEquals(first,store.change(add){true})
            reject { store.change(add.copy(input=fields.copy(value="0"))){true} }
            assertEquals(fields,first.input)
            assertEquals("SELF_MANUAL",first.source)
            val other=store.change(ManualChange(fields,ids.getValue(Slot.A))){true}
            assertNotEquals(first.record,other.record)
            val edit=first.next(ManualAction.EDIT,"correction",fields.copy(value="33.0100"))
            var checks=0
            reject { store.change(edit){++checks==1} }
            assertEquals(2,checks)
            assertEquals(1,store.history(first.record).size)
            val latest=store.change(edit){true}
            reject { store.change(first.next(ManualAction.VOID,"stale")){true} }
            val removed=store.change(latest.next(ManualAction.VOID,"duplicate")){true}
            val rows=store.rows(fields.kind,day.minusDays(6),day)
            assertEquals(1,manualDays(rows,fields.kind,fields.scene,day,7).last().size)
            assertEquals(2,rows.size)
            assertEquals(0,a.readWeight { rows(day,day,false).size })
            open(Slot.B).use { b ->
                reject { b.measurements.change(add){true} }
                assertTrue(b.measurements.rows(fields.kind,day,day).isEmpty())
                reject { b.measurements.change(removed.next(ManualAction.RESTORE,"wrong member")){true} }
                assertEquals("CAREGIVER_MANUAL",b.measurements.change(ManualChange(fields,ids.getValue(Slot.B))){true}.source)
            }
            val restored=store.change(removed.next(ManualAction.RESTORE,"undo")){true}
            assertEquals("33.0100",restored.input.value)
            assertEquals(fields.second,restored.input.second)
        }
        open(create=false).use { a ->
            assertEquals(4,a.measurements.history(add.record).size)
            val days=manualDays(a.measurements.rows(fields.kind,day,day),fields.kind,fields.scene,day,7)
            assertEquals(2,days.last().size)
            assertTrue(days.first().isEmpty())
        }
    }
    @Test fun pressure()=checkFlow(input(Metric.bp,"120.0","80.00","left"))
    @Test fun pulse()=checkFlow(input(Metric.pulse,"072"))
    @Test fun glucose()=checkFlow(input(Metric.glucose,"5.200","","fasting"))
    @Test fun temperature()=checkFlow(input(Metric.temp,"36.50","","ear"))
    @Test fun rejectedInputsAndSceneSeparation() {
        val bg=input(Metric.glucose,"5.20","","after")
        open().use { m ->
            for(bad in listOf(bg.copy(value="5.20000"),bg.copy(value="1e2"),bg.copy(scene=""),
                bg.copy(offset=0),bg.copy(note="x".repeat(501)),bg.copy(second="1"),
                input(Metric.bp,"120","","left"),input(Metric.pulse,"72","","left"),
                input(Metric.temp,"36","","after"),bg.copy(day="2026-03-08",time="02:30",zone="America/New_York",offset=null)))
                reject { m.measurements.change(ManualChange(bad,ids.getValue(Slot.A))){true} }
            m.measurements.change(ManualChange(bg,ids.getValue(Slot.A))){true}
            val rows=m.measurements.rows(Metric.glucose,day,day)
            assertEquals(1,rows.size)
            assertTrue(manualDays(rows,Metric.glucose,"fasting",day,7).last().isEmpty())
        }
    }

    @Test fun dstOverlapLocalDatesAndCorrectionMovingAcrossWindows() {
        val f=input(Metric.pulse,"81").copy(day="2026-11-01",time="01:30",zone="America/New_York",offset=null)
        val date=LocalDate.parse(f.day)
        open().use { a ->
            val store=a.measurements
            fun add(fields:ManualInput)=store.change(ManualChange(fields,a.spaceId)){true}
            reject { add(f) }
            val late=add(f.copy(offset=-300))
            val early=add(f.copy(offset=-240,value="82"))
            val rows=store.rows(Metric.pulse,date,date)
            assertEquals(listOf(late,early),rows)
            for(span in listOf(7,30,90)) {
                val series=manualDays(rows.reversed(),Metric.pulse,"",date,span)
                assertEquals(late,series.last().first())
                assertEquals(span-1,series.count { it.isEmpty() })
            }
            store.change(late.next(ManualAction.EDIT,"new date",late.input.copy(day="2026-11-02"))){true}
            assertEquals(listOf(early),store.rows(Metric.pulse,date,date))
            assertEquals(1,store.rows(Metric.pulse,date.plusDays(1),date.plusDays(1)).size)
            reject { a.verifyEmptyScope() }
        }
    }
}
