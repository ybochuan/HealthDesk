package org.healthdesk.preview

import org.healthdesk.care.*

internal fun clinicalSmoke(state:OralState,db:FakeDb) {
    val old=db.rows.size
    state.show()
    state.begin(OralAction.CREATE)
    state.draft!!.apply {
        date="2024-03-10";time="02:30";seconds="0";product="sample"
        selectKind(OralKind.OPEN)
        check(seconds.isEmpty() && product=="sample")
        selectKind(OralKind.PROFILE)
        check(product.isEmpty())
        detail="  original  "
    }
    state.save()
    check(state.failure!!.definition.code=="input.invalid" && db.rows.size==old)
    state.draft!!.teeth="11,85"
    state.save()
    val key=checkNotNull(state.selected)
    state.begin(OralAction.EDIT)
    state.draft!!.apply { selectKind(OralKind.REVIEW);reason="sample" }
    state.back()
    check(state.draft==null && db.rows.size==old+1)
    for(action in listOf(OralAction.EDIT,OralAction.VOID,OralAction.RESTORE)) {
        state.begin(action)
        state.draft!!.apply { selectKind(OralKind.REVIEW);reason="sample" }
        state.save()
        check(state.failure==null)
    }
    state.back();state.back()
    state.show()
    val history=state.book!!.history(key)
    check(history.size==4 && history.first().row.kind==OralKind.PROFILE && history[2].voided)
    val last=history.last()
    check(last.row.kind==OralKind.REVIEW && !last.voided && last.row.detail=="  original  ")
    check(last.row.teeth==listOf(11,85) && last.row.seconds==null && last.row.product.isEmpty())
    check(db.rows.size==old+4 && last.source==CareSource.CAREGIVER_MANUAL)
    state.back()
    check(state.book==null && !state.open)
    println("Clinical draft switches, profile FDI, cancel, review history and prior C2a fake rows OK")
}
