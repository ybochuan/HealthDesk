package org.healthdesk.care

import java.time.LocalDate
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

class CycleContractTest {
    private fun id()=UUID.randomUUID().toString()
    private val space=id()
    private val today=LocalDate.parse("2024-03-31")
    private val p=CyclePeriod("2024-02-28","2024-03-01",true,CycleGap.COMPLETE,"原文","")
    private val first=CycleEdit(space,id(),id(),0,null,CycleAction.CREATE,p,"")
    private val empty=CycleBook(space)
    private fun reject(code:String,run:()->Unit) {
        assertEquals(code,assertThrows(CareRejection::class.java,run).code)
    }
    private fun other(period:CyclePeriod)=first.copy(record=id(),operation=id(),period=period)
    private fun revise(book:CycleBook,action:CycleAction,period:CyclePeriod?=null)=
        book.command(first.record,id(),action,period,"reason")

    @Test fun inclusiveAndOpen() {
        assertEquals(3L,p.duration(today))
        assertTrue(p.covers(LocalDate.parse("2024-03-01"),today))
        val open=p.copy(end=null)
        assertEquals(33L,open.duration(today))
        assertFalse(open.covers(today.plusDays(1),today))
        val book=empty.apply(first.copy(period=open),today)
        reject("record.stateConflict") { book.apply(other(p.copy(start="2024-03-03",end=null)),today) }
    }

    @Test fun editAndRestoreRecheckOtherActiveHeads() {
        val book=empty.apply(first,today)
        reject("record.stateConflict") { book.apply(other(p.copy(start=p.end!!,end=null)),today) }
        val two=book.apply(other(p.copy(start="2024-03-02",end=null)),today)
        reject("record.stateConflict") { two.apply(revise(two,CycleAction.EDIT,p.copy(end="2024-03-02")),today) }
        val gone=two.apply(revise(two,CycleAction.VOID),today)
        val restored=gone.apply(revise(gone,CycleAction.RESTORE),today)
        assertEquals(3,restored.history(first.record).size)
        assertEquals(p,restored.history(first.record).last().period)
        val occupied=gone.apply(other(p),today)
        reject("record.stateConflict") { occupied.apply(revise(occupied,CycleAction.RESTORE),today) }
        assertTrue(gone.history(first.record).last().voided)
    }

    @Test fun memberOperationAndPerRecordCas() {
        val book=empty.apply(first,today)
        assertSame(book,book.apply(first,today.minusYears(1)))
        reject("session.locked") { book.apply(first.copy(space=id()),today) }
        reject("operation.conflict") { book.apply(first.copy(record=id()),today) }
        val edit=revise(book,CycleAction.EDIT,p.copy(confirmed=false))
        reject("record.revisionConflict") { book.apply(edit.copy(parent=id()),today) }
        reject("record.revisionConflict") { book.apply(edit.copy(expected=0),today) }
        val two=book.apply(other(p.copy(start="2024-03-02",end=null)),today)
        val changed=two.apply(edit,today)
        assertEquals(p,changed.history(first.record).first().period)
        assertNull(changed.stats().average)
        assertEquals("cyUnknown",changed.stats().intervals.single().excluded)
        reject("record.revisionConflict") { changed.apply(edit.copy(operation=id()),today) }
    }

    @Test fun invalidDatesAndUnchangedOrMalformedChanges() {
        val book=empty.apply(first,today)
        for(bad in listOf(p.copy(start="0000-01-01"),p.copy(start="2023-02-29"),p.copy(start="2024-2-01"),
            p.copy(end="2024-04-01"),p.copy(start="2024-04-01",end=null),p.copy(end="2024-02-27"),
            p.copy(notes="\u0000"),p.copy(notes="\uD800"),p.copy(summary="字".repeat(1001)))) {
            reject("input.invalid") { empty.apply(other(bad),today) }
        }
        val edit=revise(book,CycleAction.EDIT,p)
        reject("input.invalid") { book.apply(edit,today) }
        reject("input.invalid") { book.apply(edit.copy(reason=" ",period=p.copy(notes="x")),today) }
        reject("input.invalid") { book.apply(edit.copy(action=CycleAction.VOID),today) }
        assertNull(empty.stats().average)
        assertEquals(0,empty.stats().count)
    }

    @Test fun persistedLocalDaySurvivesTravelAndCorruptionFailsClosed() {
        val event=CycleEvent(first,CareSource.CAREGIVER_MANUAL,today,java.time.Instant.EPOCH)
        val bytes=event.encode()
        val restored=CycleEvent.decode(bytes)
        assertEquals(event,restored)
        val book=empty.apply(restored.edit,restored.accepted)
        assertEquals(p,book.heads.single().period)
        reject("storage.failed") { CycleEvent.decode(bytes+0.toByte()) }
        reject("storage.failed") { CycleEvent.decode(bytes.copyOf(bytes.size-1)) }
        reject("storage.failed") { CycleEvent.decode(bytes.clone().also { it[3]=2 }) }
    }
}
