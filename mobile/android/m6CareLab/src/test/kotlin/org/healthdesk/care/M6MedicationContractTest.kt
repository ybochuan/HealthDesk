package org.healthdesk.care

import java.time.*
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

class M6MedicationContractTest {
    private fun id()=UUID.randomUUID().toString()
    private val space=id()
    private val source=CareSource.SELF_MANUAL
    private val empty=CareJournal(space,source)
    private val day=LocalDate.parse("2026-12-29")
    private val plan=DosePlan("synthetic",LocalTime.NOON,day,null,false)
    private val now=Instant.parse("2026-12-29T04:00:00Z")
    private val fact=MedicationFact(MedicineKind.MEDICATION,"sample",CareMoment(day,LocalTime.NOON,
        "Asia/Shanghai",480,now),"0.50 unit","",null,null,Adherence.NO,"","",emptyList())
    private fun add(n:Int,value:CareValue)=CareEdit(space,id(),id(),n,null,CareAction.ADD,value,"")
    private fun event(edit:CareEdit)=CareEvent.Record(edit,source,now,emptySet())
    private fun save(j:CareJournal,e:CareEdit)=j.appendForLocalWrite(event(e))
    private fun reject(code:String, action:()->Unit) {
        assertEquals(code,assertThrows(CareRejection::class.java,action).code)
    }

    @Test fun disabledCountsAndRestoreCannotOverflow() {
        val full=(0 until 100).fold(empty) { j,n -> save(j,add(n,plan)) }
        val extra=add(100,plan.copy(enabled=true))
        reject("input.invalid") { save(full,extra) }
        val first=full.book.revisions.first().edit
        val void=CareEdit(space,first.record,id(),100,first.operation,CareAction.VOID,null,"sample")
        val freed=save(full,void)
        val restore=void.copy(operation=id(),parent=void.operation,expected=101,action=CareAction.RESTORE)
        assertEquals(100,save(freed,restore).book.heads().size)
        reject("input.invalid") { save(save(freed,add(101,plan)),restore.copy(expected=102)) }
        val legacy=CareJournal.replay(space,source,full.events+event(extra))
        assertEquals(101,legacy.book.heads().size)
        assertEquals(102,save(legacy,add(101,fact)).book.heads().size)
        assertEquals(100,save(legacy,void.copy(expected=101)).book.heads().size)
    }

    @Test fun settingsAreNotBusinessRevisionsAndParentIsIndependent() {
        val first=add(0,fact)
        val j=save(empty,first).append(CareEvent.Settings(space,id(),2,ReminderSettings(followClock=LocalTime.of(13,20))))
        assertEquals(3L,j.generation)
        reject("record.revisionConflict") { save(j,add(j.events.size,plan)) }
        val both=save(j,add(1,plan))
        val edit=first.copy(operation=id(),expected=2,parent=first.operation,action=CareAction.EDIT,
            value=fact.copy(adherence=Adherence.UNKNOWN),reason="correction")
        reject("record.revisionConflict") { save(both,edit.copy(expected=1)) }
        reject("record.revisionConflict") { save(both,edit.copy(parent=id())) }
        reject("session.locked") { save(both,edit.copy(space=id())) }
        val corrected=save(both,edit)
        assertSame(corrected,save(corrected,edit))
        reject("operation.conflict") { save(corrected,edit.copy(reason="different")) }
        val void=edit.copy(operation=id(),expected=3,parent=edit.operation,action=CareAction.VOID,value=null)
        val restored=save(save(corrected,void),void.copy(operation=id(),expected=4,parent=void.operation,action=CareAction.RESTORE))
        val reopened=CareJournal.replay(space,source,restored.events.map { CareJournalCodec.decode(CareJournalCodec.encode(it)) })
        assertEquals(restored.book.revisions,reopened.book.revisions)
        assertEquals(fact,reopened.book.revisions.first().value)
        assertEquals(edit.value,reopened.book.revisions.last().value)
        assertFalse(reopened.settings.enabled)
    }

    @Test fun snapshotUsesBusinessCountAndNeverInfersAdherence() {
        val j=save(empty,add(0,plan)).append(CareEvent.Settings(space,id(),2,ReminderSettings(followClock=LocalTime.NOON)))
        val view=MedicationWorkspace(j.book)
        assertTrue(view.records.isEmpty())
        assertEquals(1,view.definitions)
        val e=view.command(id(),id(),CareAction.ADD,fact,"")
        assertEquals(1,e.expected)
        val current=MedicationWorkspace(save(j,e).book)
        assertEquals(Adherence.NO,(current.records.single().value as MedicationFact).adherence)
        val void=current.command(e.record,id(),CareAction.VOID,null,"sample")
        assertEquals(e.operation,void.parent)
        assertEquals(2,void.expected)
        reject("input.invalid") { view.command(id(),id(),CareAction.ADD,fact.copy(kind=MedicineKind.REACTION),"") }
    }

    @Test fun ambiguousWallTimeRequiresRecordedOffset() {
        val zone="America/New_York"
        val date=LocalDate.parse("2026-11-01")
        val time=LocalTime.of(1,30)
        val early=medicationMoment(date,time,zone,"-04:00")
        val late=medicationMoment(date,time,zone,"-05:00")
        assertEquals(3600L,late.instant.epochSecond-early.instant.epochSecond)
        reject("input.invalid") { medicationMoment(date,time,zone,"-06:00") }
        reject("input.invalid") { medicationMoment(LocalDate.parse("2026-03-08"),LocalTime.of(2,30),zone,"-05:00") }
    }
}
