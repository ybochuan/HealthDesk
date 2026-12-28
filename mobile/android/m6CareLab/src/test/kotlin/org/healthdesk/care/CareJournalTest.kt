package org.healthdesk.care

import java.time.*
import org.junit.Assert.*
import org.junit.Test

class CareJournalTest {
    private val a="11111111-1111-4111-8111-111111111111"
    private val b="22222222-2222-4222-8222-222222222222"
    private fun id(n:Int)="00000000-0000-4000-8000-"+n.toString().padStart(12,'0')
    private val source=CareSource.SELF_MANUAL
    private val today=LocalDate.parse("2026-12-28")
    private val now=Instant.parse("2026-12-28T01:10:00Z")
    private val zone=ZoneId.of("Asia/Shanghai")
    private fun edit(n:Int,value:CareValue,expected:Int=0)=CareEdit(a,id(n),id(n+100),expected,null,CareAction.ADD,value,"")
    private fun apply(book:CareJournal,event:CareEvent)=book.append(event)
    private fun reload(journal:CareJournal)=CareJournal.replay(a,source,journal.events.map(CareJournalCodec::encode).map(CareJournalCodec::decode))
    private fun refusal(code:String, action:()->Unit) {
        val e=runCatching(action).exceptionOrNull()
        assertTrue("$code != $e",e is CareRejection && e.code==code)
    }

    @Test fun allValuesRoundTripAndPreserveRawData() {
        val moment=CareMoment(today,LocalTime.of(9,10),zone.id,480,now)
        val fact=MedicationFact(MedicineKind.MEDICATION,"med\u0001-cut".replace("\u0001",""),moment,"0003.00 mg","2 times/day",today,null,Adherence.UNKNOWN,"","原始\n备注",emptyList())
        val entries=listOf<CareValue>(
            RoutinePlan(today, NightTarget(LocalTime.of(23,0),LocalTime.of(7,0),15),null),
            FollowPlan(today,"复测"),
            DosePlan("dose",LocalTime.of(9,10),today,null,true),
            fact
        )
        var h=CareJournal(a,source)
        entries.forEachIndexed { n,v -> h=apply(h,CareEvent.Record(edit(n+1,v,n),source,now,emptySet())) }
        val recovered=reload(h)
        assertEquals(h.book.revisions,recovered.book.revisions)
        assertEquals("0003.00 mg",(recovered.book.heads().last().value as MedicationFact).dose)
        assertEquals(5L,recovered.generation)
        assertFalse(recovered.settings.enabled)
    }
    @Test fun settingsAndReceiptRoundTripDoNotChangeCareFacts() {
        val start=CareJournal(a,source).append(CareEvent.Record(edit(1,DosePlan("dose",LocalTime.of(9,10),today,null,true)),source,now,emptySet()))
        val enabled=start.append(CareEvent.Settings(a,id(2),start.generation,ReminderSettings(enabled=true,medication=true)))
        val snap=ReminderRules.snapshot(enabled.book,enabled.settings,enabled.generation,today,zone,1)
        val row=snap.rows.single()
        val attempt=CareEvent.Receipt(ReminderEdit(a,enabled.generation,row.key,id(3),0,ReceiptAction.ATTEMPT,now),today,zone,snap.rows.single())
        val saved=reload(enabled.append(attempt))
        assertEquals(NoticeStatus.OUTCOME_UNKNOWN,saved.reminders.states().single().status)
        assertEquals(saved.book.revisions,start.book.revisions)
        assertEquals(saved.generation,enabled.generation)
        val visible=CareEvent.Receipt(ReminderEdit(a,saved.generation,row.key,id(4),1,ReceiptAction.IN_APP_VISIBLE,now),today,zone,row)
        val confirmed=reload(saved.append(visible).append(CareEvent.Receipt(ReminderEdit(a,saved.generation,row.key,id(5),2,ReceiptAction.ACKNOWLEDGE,now),today,zone,row)))
        assertEquals(NoticeStatus.ACKNOWLEDGED,confirmed.reminders.states().single().status)
        assertEquals(start.book.revisions,confirmed.book.revisions)
        refusal("record.stateConflict"){confirmed.append(attempt.copy(edit=attempt.edit.copy(operation=id(6),expected=3)))}
    }
    @Test fun generationMemberOperationAndReconstructedViewFailClosed() {
        val event=CareEvent.Record(edit(1,DosePlan("dose",LocalTime.of(9,10),today,null,true)),source,now,emptySet())
        val h=CareJournal(a,source).append(event)
        assertEquals(h.events,h.append(event).events)
        refusal("session.locked"){CareJournal(b,source).append(event)}
        refusal("session.locked"){CareJournal(a,CareSource.CAREGIVER_MANUAL).append(event)}
        refusal("operation.conflict"){h.append(CareEvent.Settings(a,event.operation,h.generation,ReminderSettings()))}
        refusal("record.revisionConflict"){h.append(CareEvent.Settings(a,id(3),1,ReminderSettings(enabled=true)))}
        val enabled=h.append(CareEvent.Settings(a,id(2),h.generation,ReminderSettings(enabled=true,medication=true)))
        val row=ReminderRules.snapshot(enabled.book,enabled.settings,enabled.generation,today,zone,1).rows.single()
        val attempt=CareEvent.Receipt(ReminderEdit(a,enabled.generation,row.key,id(3),0,ReceiptAction.ATTEMPT,now),today,zone,row.copy(deadline=now.minusSeconds(60)))
        refusal("alert.paused"){enabled.append(attempt)}
    }
    @Test fun malformedOrNoncanonicalEventNeverPartiallyReplays() {
        val event=CareEvent.Record(edit(1,FollowPlan(today,"复测")),source,now,emptySet())
        val raw=CareJournalCodec.encode(event)
        assertEquals(event,CareJournalCodec.decode(raw))
        for (bad in listOf(raw.copyOf(raw.size-1),raw+0.toByte(),raw.copyOf().also{it[0]=127},ByteArray(262145))) {
            assertTrue(runCatching { CareJournalCodec.decode(bad) }.isFailure)
        }
        refusal("storage.failed"){CareJournal.replay(a,source,listOf(event,event))}
    }
}
