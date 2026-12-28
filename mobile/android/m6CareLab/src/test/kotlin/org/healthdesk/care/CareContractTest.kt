package org.healthdesk.care

import org.junit.Assert.*
import org.junit.Test
import java.time.*

class CareContractTest {
    private val a="10000000-0000-4000-8000-000000000001"
    private val b="10000000-0000-4000-8000-000000000002"
    private fun id(n:Int)="20000000-0000-4000-8000-"+n.toString().padStart(12,'0')
    private fun d(s:String)=LocalDate.parse(s)
    private fun t(s:String)=LocalTime.parse(s)
    private fun i(s:String)=Instant.parse(s)
    private val saved=i("2026-12-28T00:00:00Z")
    private val zone=ZoneId.of("America/New_York")
    private fun book()=CareBook(a)
    private fun cmd(value:CareValue?, n:Int, expected:Int, action:CareAction=CareAction.ADD,
                    record:String=id(n), parent:String?=null, reason:String=if(action==CareAction.ADD) "" else "synthetic",
                    space:String=a)=CareEdit(space,record,id(n+100),expected,parent,action,value,reason)
    private fun write(book:CareBook, value:CareValue, n:Int, facts:Set<CareLink> = emptySet())=
        book.apply(cmd(value,n,book.revisions.size),CareSource.SELF_MANUAL,saved,facts)
    private fun reject(code:String,run:()->Unit) {
        try { run();fail("expected "+code) } catch(e:CareRejection){ assertEquals(code,e.code) }
    }
    private val night=NightTarget(t("23:30"),t("08:00"),30)
    private val routine=RoutinePlan(d("2026-12-18"),night,night)
    private val follow=FollowPlan(d("2026-12-19"),"synthetic review")
    private val dose=DosePlan("synthetic reminder",t("01:30"),d("2026-10-31"),null,true)
    private val moment=CareMoment(d("2026-11-01"),t("01:30"),"America/New_York",-240,i("2026-11-01T05:30:00Z"))
    private val med=MedicationFact(MedicineKind.MEDICATION,"synthetic medication",moment,"0.050 unit","",null,null,Adherence.UNKNOWN,"","",emptyList())

    @Test fun routineUsesWakeDayAndEffectiveRevision() {
        var h=write(book(),routine,1)
        h=write(h,RoutinePlan(d("2026-12-19"),null,NightTarget(t("23:10"),t("09:00"),30)),2)
        h=write(h,RoutinePlan(d("2026-12-19"),null,NightTarget(t("23:20"),t("08:00"),30)),3)
        val s=ReminderRules.snapshot(h,ReminderSettings(enabled=true,routine=true),1,d("2026-12-18"),zone,2)
        assertEquals(setOf("2026-12-18/23:20/2026-12-19","2026-12-19/23:20/2026-12-20"),
            s.rows.filter { it.kind==ReminderKind.BED }.map{"${it.day}/${it.clock}/${it.wakeDay}"}.toSet())
        assertEquals(2,s.rows.count{it.kind==ReminderKind.WAKE})
        assertFalse(s.rows.any { it.day==d("2026-12-20") })
    }

    @Test fun planAndDailyReviewDoNotInventSleep() {
        val h=write(book(),routine,1)
        val date=d("2026-12-19")
        val n=NightFact(CareLink(a,LinkKind.SLEEP,id(3),id(4)),date.minusDays(1),t("23:40"),date,t("08:20"))
        assertEquals(RoutineStatus.MISSING,ReminderRules.review(h,date, emptyList()).status)
        assertEquals(RoutineStatus.INSIDE,ReminderRules.review(h,date,listOf(n)).status)
        val other=n.copy(link=n.link.copy(record=id(5)))
        assertEquals(RoutineStatus.CHOOSE,ReminderRules.review(h,date,listOf(n,other)).status)
        assertEquals(RoutineStatus.INSIDE,ReminderRules.review(h,date,listOf(n,other),n.link).status)
        assertEquals(RoutineStatus.CHOOSE,ReminderRules.review(h,date,listOf(n,other),n.link.copy(space=b)).status)
        assertEquals(RoutineStatus.MISSING,ReminderRules.review(h,date,listOf(n.copy(link=n.link.copy(space=b)))).status)
    }

    @Test fun defaultOffAndCategoryGates() {
        var h=write(book(),routine,1)
        h=write(h,follow,2);h=write(h,dose,3)
        assertTrue(ReminderRules.snapshot(h,ReminderSettings(),1,d("2026-12-19"),zone,28).rows.isEmpty())
        assertTrue(ReminderRules.snapshot(h,ReminderSettings(enabled=true),1,d("2026-12-19"),zone,28).rows.isEmpty())
        val only=ReminderRules.snapshot(h,ReminderSettings(enabled=true,routine=true,routineMode=RoutineMode.WAKE),1,d("2026-12-19"),zone,1)
        assertEquals(listOf(ReminderKind.WAKE),only.rows.map{it.kind})
        assertFalse(ReminderSettings(enabled=true,medication=true).afterRestore().enabled)
    }

    @Test fun nonexistentAndRepeatedWallClockAreSafe() {
        val spring=DosePlan("synthetic",t("02:30"),d("2026-03-08"),d("2026-03-08"),true)
        var h=write(book(),spring,1);h=write(h,dose,2)
        val settings=ReminderSettings(enabled=true,medication=true)
        val gap=ReminderRules.snapshot(h,settings,1,d("2026-03-08"),zone,1)
        assertEquals(1,gap.rows.size)
        assertNull(gap.rows.single().deadline)
        val same=ReminderRules.snapshot(h,settings,2,d("2026-03-08"),ZoneId.of("Asia/Shanghai"),1)
        assertEquals(gap.rows.single().key,same.rows.single().key)
        val fall=ReminderRules.snapshot(h,settings,3,d("2026-11-01"),zone,1)
        assertEquals(i("2026-11-01T05:30:00Z"),fall.rows.single().deadline)
        assertNotEquals(fall.rows.single().key,ReminderRules.snapshot(
            CareBook(b).apply(cmd(dose,9,0,space=b),CareSource.CAREGIVER_MANUAL,saved),settings,3,d("2026-11-01"),zone,1).rows.single().key)
    }

    @Test fun calendarDoseStartEndAndNoDuplicateOnRebuild() {
        val rule=dose.copy(start=d("2026-12-31"),end=d("2027-01-01"))
        val h=write(book(),rule,1)
        val s=ReminderRules.snapshot(h,ReminderSettings(enabled=true,medication=true),1,d("2026-12-30"),zone,4)
        assertEquals(listOf(d("2026-12-31"),d("2027-01-01")),s.rows.map{it.day})
        assertEquals(2,s.rows.map{it.key}.distinct().size)
        assertTrue(s.rows.all{!it.toString().contains("synthetic reminder")})
    }

    @Test fun journalConflictsIsolationAndNoOp() {
        val first=cmd(med,1,0)
        val h=book().apply(first,CareSource.SELF_MANUAL,saved)
        assertEquals(h,h.apply(first,CareSource.SELF_MANUAL,saved.plusSeconds(1)))
        reject("operation.conflict"){h.apply(first.copy(value=med.copy(dose="1.0")),CareSource.SELF_MANUAL,saved)}
        reject("session.locked"){h.apply(cmd(med,2,1,space=b),CareSource.CAREGIVER_MANUAL,saved)}
        reject("record.revisionConflict"){h.apply(cmd(med,3,0),CareSource.SELF_MANUAL,saved)}
        reject("record.revisionConflict"){h.apply(cmd(med.copy(dose="2"),4,1,CareAction.EDIT,first.record,"missing"),CareSource.SELF_MANUAL,saved)}
        reject("input.invalid"){h.apply(cmd(med,5,1,CareAction.EDIT,first.record,first.operation),CareSource.SELF_MANUAL,saved)}
        val edit=cmd(med.copy(dose="0.0500 unit"),6,1,CareAction.EDIT,first.record,first.operation)
        val corrected=h.apply(edit,CareSource.SELF_MANUAL,saved)
        val void=cmd(null,7,2,CareAction.VOID,first.record,edit.operation)
        val gone=corrected.apply(void,CareSource.SELF_MANUAL,saved)
        assertTrue(gone.heads().isEmpty())
        val restored=gone.apply(cmd(null,8,3,CareAction.RESTORE,first.record,void.operation),CareSource.SELF_MANUAL,saved)
        assertEquals("0.0500 unit",(restored.heads().single().value as MedicationFact).dose)
        assertEquals("0.050 unit",(restored.revisions.first().value as MedicationFact).dose)
        assertEquals(4,restored.revisions.size)
    }

    @Test fun medicationRawClockRangesAndReactionFields() {
        for (m in listOf(med.copy(moment=moment.copy(offsetMinutes=-300)), med.copy(moment=moment.copy(instant=moment.instant.plusSeconds(1))),
            med.copy(moment=moment.copy(day=d("2026-03-08"),clock=t("02:30"),instant=i("2026-03-08T07:30:00Z"))),
            med.copy(name=" "),med.copy(name="a\n"),med.copy(kind=MedicineKind.REACTION))) {
            reject("input.invalid"){write(book(),m,1)}
        }
        for(m in listOf(med.copy(start=d("2026-12-01")),med.copy(end=d("2026-10-31")),med.copy(stop="synthetic stop"))) {
            reject("medication.rangeInvalid"){write(book(),m,1)}
        }
        assertEquals(med,write(book(),med,1).heads().single().value)
    }

    @Test fun reactionLinkMustBeSameCurrentMemberAndActive() {
        val h=write(book(),med,1)
        val link=CareLink(a,LinkKind.MEDICATION,id(1),null)
        val reaction=med.copy(kind=MedicineKind.REACTION,dose="",adherence=null,note="synthetic",links=listOf(link))
        val yes=write(h,reaction,2)
        assertEquals(2,yes.heads().size)
        reject("record.linkLost"){write(h,reaction.copy(links=listOf(link.copy(space=b))),3)}
        reject("record.linkLost"){write(book(),reaction,4)}
        reject("input.invalid"){write(h,reaction.copy(links=listOf(link,link)),5)}
        val first=h.heads().single()
        val void=h.apply(cmd(null,6,1,CareAction.VOID,first.edit.record,first.edit.operation),CareSource.SELF_MANUAL,saved)
        reject("record.linkLost"){write(void,reaction,7)}
        reject("input.invalid"){write(h,med.copy(links=listOf(link)),8)}
    }

    @Test fun followUpPostponeFinishWithIndependentFactAndRestore() {
        val h=write(book(),follow,1)
        val original=h.heads().single()
        val before=ReminderRules.snapshot(h,ReminderSettings(enabled=true,follow=true),1,d("2026-12-18"),zone,3)
        val postpone=cmd(follow.copy(due=d("2026-12-20")),2,1,CareAction.POSTPONE,original.edit.record,original.edit.operation)
        val later=h.apply(postpone,CareSource.SELF_MANUAL,saved)
        val after=ReminderRules.snapshot(later,ReminderSettings(enabled=true,follow=true),2,d("2026-12-18"),zone,3)
        assertNotEquals(before.rows.single().key,after.rows.single().key)
        val fact=CareLink(a,LinkKind.MEASUREMENT,id(9),id(10))
        val finish=cmd(follow.copy(due=d("2026-12-20"),status=FollowStatus.FINISHED,completion=fact),3,2,CareAction.FINISH,original.edit.record,postpone.operation)
        reject("record.linkLost"){later.apply(finish,CareSource.SELF_MANUAL,saved)}
        val completed=later.apply(finish,CareSource.SELF_MANUAL,saved,setOf(fact))
        assertTrue(ReminderRules.snapshot(completed,ReminderSettings(enabled=true,follow=true),3,d("2026-12-18"),zone,3).rows.isEmpty())
        val restored=completed.apply(cmd(null,4,3,CareAction.RESTORE,original.edit.record,finish.operation),CareSource.SELF_MANUAL,saved)
        assertEquals(FollowStatus.OPEN,(restored.heads().single().value as FollowPlan).status)
    }

    @Test fun receiptIsNotMedicationOrCompletionAndNeverReplays() {
        val h=write(book(),dose,1)
        val s=ReminderRules.snapshot(h,ReminderSettings(enabled=true,medication=true),1,d("2026-11-01"),zone,1)
        val o=s.rows.single()
        val at=o.deadline!!
        fun receipt(n:Int,expected:Int,kind:ReceiptAction,whenAt:Instant=at)=ReminderEdit(a,1,o.key,id(n+200),expected,kind,whenAt)
        val start=ReminderBook(a)
        val attempt=receipt(1,0,ReceiptAction.ATTEMPT)
        val tried=start.apply(attempt,s)
        assertEquals(NoticeStatus.OUTCOME_UNKNOWN,tried.states().single().status)
        assertEquals(tried,tried.apply(attempt,s))
        reject("record.stateConflict"){tried.apply(receipt(2,1,ReceiptAction.ATTEMPT),s)}
        val visible=tried.apply(receipt(3,1,ReceiptAction.IN_APP_VISIBLE),s)
        val ack=visible.apply(receipt(4,2,ReceiptAction.ACKNOWLEDGE),s)
        assertEquals(NoticeStatus.ACKNOWLEDGED,ack.states().single().status)
        assertTrue(h.heads().none{it.value is MedicationFact})
        assertTrue(ack.pending(s).isEmpty())
        reject("session.locked"){ack.apply(receipt(6,3,ReceiptAction.ATTEMPT).copy(space=b),s)}
        reject("alert.paused"){ack.apply(receipt(6,3,ReceiptAction.ATTEMPT).copy(generation=2),s)}
        assertEquals(1,h.revisions.size)
    }

    @Test fun snoozeDoesNotExtendOriginalDeadlineAndStaleEditRejects() {
        val h=write(book(),dose,1)
        val s=ReminderRules.snapshot(h,ReminderSettings(enabled=true,medication=true),1,d("2026-11-01"),zone,1)
        val o=s.rows.single();val at=o.deadline!!
        fun r(n:Int,v:Int,act:ReceiptAction,whenAt:Instant=at,minutes:Int?=null)=ReminderEdit(a,1,o.key,id(n+300),v,act,whenAt,minutes)
        val tried=ReminderBook(a).apply(r(1,0,ReceiptAction.ATTEMPT),s)
        val seen=tried.apply(r(2,1,ReceiptAction.IN_APP_VISIBLE),s)
        reject("alert.snoozeOutsideWindow"){seen.apply(r(3,2,ReceiptAction.SNOOZE,at.plusSeconds(10*60),10),s)}
        val deferred=seen.apply(r(4,2,ReceiptAction.SNOOZE,at,5),s)
        assertEquals(at.plusSeconds(300),deferred.states().single().until)
        reject("record.stateConflict"){deferred.apply(r(5,3,ReceiptAction.RESUME,at.plusSeconds(299)),s)}
        val resumed=deferred.apply(r(5,3,ReceiptAction.RESUME,at.plusSeconds(300)),s)
        assertEquals(NoticeStatus.PENDING,resumed.states().single().status)
        val retimed=h.apply(cmd(dose.copy(time=t("02:00")),6,1,CareAction.EDIT,id(1),id(101)),CareSource.SELF_MANUAL,saved)
        val fresh=ReminderRules.snapshot(retimed,ReminderSettings(enabled=true,medication=true),2,d("2026-11-01"),zone,1)
        assertTrue(resumed.pending(fresh).isEmpty())
        reject("alert.paused"){resumed.apply(r(6,4,ReceiptAction.ACKNOWLEDGE),fresh)}
    }
    @Test fun callerCollectionsCannotMutateStoredRevision() {
        val h=write(write(book(),med,1),med,3)
        val source=CareLink(a,LinkKind.MEDICATION,id(1),null)
        val source2=CareLink(a,LinkKind.MEDICATION,id(3),null)
        val links=mutableListOf(source,source2)
        val reaction=med.copy(kind=MedicineKind.REACTION,dose="",adherence=null,links=links)
        val savedBook=write(h,reaction,2)
        links.clear()
        val fact=savedBook.heads().last().value as MedicationFact
        assertEquals(listOf(source,source2),fact.links)
        try { (fact.links as MutableList<CareLink>).clear() } catch (_:UnsupportedOperationException) {}
        assertEquals(listOf(source,source2),(savedBook.heads().last().value as MedicationFact).links)
    }

    @Test fun suppliedFactCannotReplaceOwnMedicationHead() {
        val link=CareLink(a,LinkKind.MEDICATION,id(9),null)
        val reaction=med.copy(kind=MedicineKind.REACTION,dose="",adherence=null,links=listOf(link))
        reject("record.linkLost"){write(book(),reaction,1,setOf(link))}
    }

}
