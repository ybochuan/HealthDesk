package org.healthdesk.preview

import org.healthdesk.care.*
import androidx.compose.runtime.*

// Signatures only. Do not render or infer Android behavior.
fun <T> remember(vararg keys:Any?,block:()->T):T=block()
fun <T> remember(block:()->T):T=block()
internal val MemberGate.oral:OralRepository get()=repository
private lateinit var repository:OralRepository

fun main() {
    val db=FakeDb(newId())
    val room=MemberDatabase(db)
    repository=OralRepository(room,db.spaceId,Slot.B)
    val state=OralState(OralController(MemberGate(CycleRepository(room,db.spaceId,Slot.B)),1L))
    state.show()
    state.begin(OralAction.CREATE)
    state.draft!!.apply { date="2024-02-29";time="02:30";teeth="11,85";seconds="1.2" }
    state.save()
    check(state.failure!!.definition.code=="input.invalid" && db.rows.isEmpty())
    state.draft!!.seconds=""
    state.save()
    val initial=state.book!!.heads.single()
    check(initial.row.seconds==null && initial.source==CareSource.CAREGIVER_MANUAL)
    for(action in listOf(OralAction.EDIT,OralAction.VOID,OralAction.RESTORE)) {
        state.begin(action)
        state.draft!!.apply { reason="fixture";seconds="0" }
        state.save()
        check(state.failure==null)
    }
    val history=repository.read { true }.history(initial.edit.record)
    check(history.size==4 && history.first().row.seconds==null && history.last().row.seconds==0)
    check(history[2].voided && !history.last().voided)
    state.back();state.back()
    check(!state.open && state.draft==null && state.book==null)
    println("Oral state and fake rows only OK")
}
