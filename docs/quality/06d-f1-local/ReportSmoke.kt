package org.healthdesk.preview

import org.healthdesk.care.*

internal val MemberGate.reports:ReportSession get()=session
private lateinit var session:ReportSession

fun main() {
    val db=FakeDb(newId())
    val room=MemberDatabase(db)
    session=ReportSession(room,db.spaceId,Slot.B)
    val gate=MemberGate(CycleRepository(room,db.spaceId,Slot.B))
    val s=ReportState(ReportController(gate,1L))
    s.show()
    val b=checkNotNull(s.book)
    check(b.source==CareSource.CAREGIVER_MANUAL && session.read { true }===b)
    val e=b.command(0,ReviewAction.CONFIRM,b.candidates[0])
    var calls=0
    fun denied(work:()->Unit) {
        val err=runCatching(work).exceptionOrNull()
        check(err is LocalFailure && err.failure.definition.code=="session.locked")
    }
    denied { session.change(e) { ++calls==1 } }
    denied { ReportSession(room,newId(),Slot.A).read { true } }
    denied { session.read { false } }
    check(session.read { true }===b)
    s.select(2);s.begin(ReviewAction.CONFIRM);s.save()
    check(s.failure!!.definition.code=="report.pdfInputInvalid" && s.book!!.active().isEmpty())
    s.draft!!.apply { fields=fields.copy(date="2026-12-26") }
    s.save()
    check(s.book!!.active().single().row.value=="0.00")
    for(action in listOf(ReviewAction.CORRECT,ReviewAction.VOID,ReviewAction.RESTORE)) {
        s.begin(action)
        s.draft!!.apply { reason="fixture";fields=fields.copy(value="0.0000") }
        s.save()
        check(s.book!!.active().isEmpty()==(action==ReviewAction.VOID))
    }
    check(s.book!!.history(2).size==4 && s.book!!.candidates[2].date=="")
    s.back();s.select(1);s.begin(ReviewAction.SKIP);s.save()
    check(s.book!!.head(1)!!.version==null)
    s.begin(ReviewAction.CONFIRM)
    check(s.draft==null)
    s.back();s.select(0);s.begin(ReviewAction.CONFIRM)
    session.change(e) { true }
    s.save()
    check(s.failure!!.definition.code=="record.stateConflict" && s.book==null && s.draft==null)
    s.show();s.back()
    check(!s.open && db.rows.isEmpty())
    val fresh=ReportSession(room,db.spaceId,Slot.B).read { true }
    check(fresh.document!=b.document && fresh.active().isEmpty() && fresh.digest==b.digest)
    println("Report synthetic session: explicit review, skip, revisions, duplicate, isolation, late denial, zero writes OK")
}
