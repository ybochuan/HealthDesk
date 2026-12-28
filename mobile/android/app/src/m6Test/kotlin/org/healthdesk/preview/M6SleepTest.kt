package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.security.SecureRandom
import java.time.LocalDate
import org.junit.Assert.*
import org.junit.Test

class M6SleepTest {
    private val ctx=InstrumentationRegistry.getInstrumentation().targetContext
    private val ids=Slot.entries.associateWith { newId() }
    private val keys=Slot.entries.associateWith { ByteArray(32).also(SecureRandom()::nextBytes) }
    private fun open(slot:Slot=Slot.A,create:Boolean=true):OpenMember {
        System.loadLibrary("sqlcipher")
        val id=ids.getValue(slot)
        return MemberStore.attach(ctx,ctx.noBackupFilesDir.resolve(id).path,slot,id,keys.getValue(slot).copyOf(),create)
    }
    private val date=LocalDate.parse("2026-03-08")
    private fun at(day:String,time:String,offset:Int?=null)=SleepClock(day,time,"America/New_York",offset)
    private val night=SleepInput(SleepKind.NIGHT,at("2026-03-07","18:00",-300),at("2026-03-08","18:00",-240),"example")
    private fun rejected(code:String, run:()->Unit) {
        val err=runCatching(run).exceptionOrNull()
        assertTrue("expected "+code+", got "+err,err is LocalFailure && err.failure.definition.code==code)
    }
    @Test fun manualSemanticsHalfOpenAndDay() {
        assertTrue(CardId.sleep in deliveredCards.available)
        assertFalse(deliveredCards.defaults().any { it.id==CardId.sleep })
        val (row,summary)=night.checked()
        assertEquals(date,summary.wakeDate)
        assertEquals(23*60*60*1000L,summary.elapsedMillis)
        assertNull(summary.netAsleepMillis)
        assertEquals(night,row)
        val fall=night.copy(start=at("2026-10-31","18:00",-240),end=at("2026-11-01","18:00",-300))
        assertEquals(25*60*60*1000L,fall.checked().second.elapsedMillis)
        rejected("input.invalid") { fall.copy(start=at("2026-11-01","01:30")).checked() }
        rejected("input.invalid") { night.copy(start=at("2026-03-08","02:30")).checked() }
        rejected("input.invalid") { night.copy(end=night.start).checked() }
        rejected("input.invalid") { night.copy(note="a".repeat(501)).checked() }
        val unknownZone=night.copy(end=SleepClock("2026-03-08","18:00","",-240))
        assertEquals("",unknownZone.checked().first.end.zone)
        rejected("input.invalid") { unknownZone.copy(end=unknownZone.end.copy(offset=null)).checked() }
        val travel=night.copy(end=SleepClock("2026-03-09","08:00","Asia/Tokyo",540))
        assertEquals(LocalDate.parse("2026-03-09"),travel.checked().second.wakeDate)
    }
    @Test fun ledgerOverlapIsolationRollbackAndRecovery() {
        val add=SleepChange(night,ids.getValue(Slot.A))
        val nap=night.copy(kind=SleepKind.NAP,start=night.end,end=at("2026-03-08","18:15",-240))
        open().use { a ->
            val store=a.measurements.sleep
            val first=store.change(add){true}
            assertEquals(first,store.change(add){true})
            rejected("operation.conflict") { store.change(add.copy(input=nap)){true} }
            val next=store.change(SleepChange(nap,a.spaceId)){true}
            rejected("sleep.overlap") { store.change(SleepChange(night,a.spaceId)){true} }
            rejected("sleep.overlap") { store.change(next.next(ManualAction.EDIT,"overlap",nap.copy(start=at("2026-03-08","17:59",-240)))){true} }
            val correction=first.next(ManualAction.EDIT,"earlier",night.copy(start=at("2026-03-07","17:58",-300)))
            var calls=0
            rejected("session.locked"){store.change(correction){++calls==1}}
            assertEquals(1,store.history(first.record).size)
            val revised=store.change(correction){true}
            rejected("operation.conflict") { store.change(first.next(ManualAction.VOID,"stale")){true} }
            val voided=store.change(revised.next(ManualAction.VOID,"duplicate")){true}
            val replacement=store.change(SleepChange(night,a.spaceId)){true}
            rejected("sleep.overlap"){ store.change(voided.next(ManualAction.RESTORE,"undo")){true} }
            store.change(replacement.next(ManualAction.VOID,"remove")){true}
            val restored=store.change(voided.next(ManualAction.RESTORE,"undo")){true}
            assertEquals(correction.input,restored.input)
            assertEquals("SELF_MANUAL",restored.source)
            assertTrue(store.rows(date.minusDays(1),date.minusDays(1)).isEmpty())
            for (n in listOf(7,30,90)) {
                val days=sleepDays(store.rows(date.minusDays(n-1L),date),date,n)
                assertEquals(2,days.last().size)
                assertTrue(days.dropLast(1).all { it.isEmpty() })
            }
            rejected("restore.schemaUnsupported"){ a.verifyEmptyScope() }
            open(Slot.B).use { b ->
                val bStore=b.measurements.sleep
                rejected("session.locked"){ bStore.change(add){true} }
                assertTrue(bStore.rows(date,date).isEmpty())
                assertEquals("CAREGIVER_MANUAL",bStore.change(SleepChange(night,b.spaceId)){true}.source)
            }
        }
        open(create=false).use { a ->
            assertEquals(4,a.measurements.sleep.history(add.record).size)
            assertEquals(night.end,a.measurements.sleep.history(add.record).last().input.end)
        }
    }
}
