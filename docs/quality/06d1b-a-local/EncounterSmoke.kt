package org.healthdesk.preview

import org.healthdesk.care.*

internal val MemberGate.encounters:EncounterRepository get()=repo
private lateinit var repo:EncounterRepository

fun main() {
    val db=FakeDb(newId())
    val room=MemberDatabase(db)
    repo=EncounterRepository(room,db.spaceId,Slot.B)
    val state=EncounterState(EncounterController(MemberGate(CycleRepository(room,db.spaceId,Slot.B)),1L))
    val row=EncounterRow("2024-02-29","  Fixture  ","","","原文","A\nB","","复诊原文","")
    state.show();state.begin(EncounterAction.CREATE)
    state.draft!!.fields=row
    state.back()
    check(db.rows.isEmpty() && state.draft==null)
    state.begin(EncounterAction.CREATE)
    state.save()
    check(state.failure!!.definition.code=="input.invalid" && db.rows.isEmpty())
    state.draft!!.fields=row
    state.save()
    val key=checkNotNull(state.selected)
    val b=checkNotNull(state.book)
    check(b.source==CareSource.CAREGIVER_MANUAL && b.heads.single().row==row)
    state.begin(EncounterAction.EDIT)
    state.draft!!.apply { fields=row.copy(note="draft");reason="fixture" }
    repo.change(b.command(key,newId(),EncounterAction.EDIT,row.copy(note="newer"),"fixture")) { true }
    state.save()
    check(state.failure!!.definition.code=="record.revisionConflict" && state.book==null && state.draft==null)
    state.show();state.select(key)
    for(action in listOf(EncounterAction.VOID,EncounterAction.RESTORE)) {
        state.begin(action)
        state.draft!!.reason="fixture"
        state.save()
        check(state.book!!.heads.single().voided==(action==EncounterAction.VOID))
    }
    val loaded=repo.read { true }
    check(loaded.history(key).size==4 && loaded.heads.single().row==row.copy(note="newer"))
    state.begin(EncounterAction.EDIT)
    state.clear()
    check(!state.open && state.book==null && state.selected==null && state.draft==null)
    val denied=runCatching { repo.read { false } }.exceptionOrNull()
    check(denied is LocalFailure && denied.failure.definition.code=="session.locked")
    val foreign=runCatching { EncounterRepository(room,newId(),Slot.A).read { true } }.exceptionOrNull()
    check(foreign is LocalFailure && foreign.failure.definition.code=="session.locked")
    check(db.rows.size==4)
    println("Unlinked visit: draft cancel, lossless fields, stale correction, void/restore, clear, denied reads and fake rows OK")
}
