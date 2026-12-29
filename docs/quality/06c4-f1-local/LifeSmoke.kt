package org.healthdesk.preview

import org.healthdesk.care.*

// C1 fake rows and fake lease only. No SQL, encryption or device execution.
internal val MemberGate.life:LifeRepository get()=lifeRepo
private lateinit var lifeRepo:LifeRepository

fun main() {
    val db=FakeDb(newId())
    val room=MemberDatabase(db)
    lifeRepo=LifeRepository(room,db.spaceId,Slot.B)
    val s=LifeState(LifeController(MemberGate(CycleRepository(room,db.spaceId,Slot.B)),1L))
    s.show()
    s.begin(LifeAction.DEFINE,"Water")
    check(db.rows.isEmpty())
    s.save()
    val metric=checkNotNull(s.metric)
    check(s.book!!.templates.getValue(metric).water)
    s.begin(LifeAction.ADD)
    s.draft!!.apply { date="2024-02-29";time="23:55" }
    s.save()
    check(s.failure!!.definition.code=="input.invalid" && db.rows.size==1)
    s.draft!!.value="000.000000"
    s.save()
    val id=checkNotNull(s.entry)
    for(action in listOf(LifeAction.EDIT,LifeAction.VOID,LifeAction.RESTORE)) {
        s.begin(action)
        s.draft!!.apply { reason="sample";unknown=true }
        s.save()
        check(s.failure==null)
    }
    s.back()
    s.begin(LifeAction.CONFIGURE)
    s.draft!!.apply { reason="sample";enabled=false }
    s.save()
    val reopened=lifeRepo.read { true }
    check(reopened.source==CareSource.CAREGIVER_MANUAL && reopened.events.size==6)
    check(reopened.events[1].change.reading!!.value=="000.000000")
    check(reopened.entries.getValue(id).reading.value==null && reopened.visibleRows().isEmpty())
    check(reopened.entries.getValue(id).revisions==listOf(1,2,3,4))
    s.begin(LifeAction.CONFIGURE)
    s.draft!!.apply { reason="sample";enabled=true }
    lifeRepo.change(reopened.command(newId(),LifeAction.DEFINE,"",LifeTemplate("Test",LifeKind.EVENT,"",true))) { true }
    s.save()
    check(s.failure!!.definition.code=="record.revisionConflict" && s.draft==null && s.book==null)
    s.show();s.back()
    check(!s.open && s.metric==null && s.entry==null)
    println("Life state and fake rows only OK")
}
