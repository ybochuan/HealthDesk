package org.healthdesk.preview

import org.healthdesk.care.*

/** In-memory rows only. No rendering, SQL or real authority. */
internal val MemberGate.meals:MealRepository get()=mealRepo
private lateinit var mealRepo:MealRepository

fun main() {
    val db=FakeDb(newId())
    val room=MemberDatabase(db)
    mealRepo=MealRepository(room,db.spaceId,Slot.B)
    val s=MealState(MealController(MemberGate(CycleRepository(room,db.spaceId,Slot.B)),1L))
    s.show()
    s.begin(MealAction.CREATE,true)
    s.draft!!.apply {
        name="Sample";kind=MealKind.DRINK;source="raw";note="original"
        foods=listOf(MealFood("Water",true,"000.00","mL"))
        tags="a，b,a"
    }
    check(db.rows.isEmpty())
    s.save()
    val t=checkNotNull(s.selected)
    s.begin(MealAction.CREATE)
    check(s.draft!!.origin==MealOrigin(t,1) && db.rows.size==1)
    s.draft!!.apply { start="2024-02-29T23:45";end="2024-03-01T00:30" }
    s.save()
    val m=checkNotNull(s.selected)
    check(s.book!!.history(m).single().row.meal!!.day=="2024-02-29")
    s.back();s.select(t);s.begin(MealAction.CREATE)
    s.draft!!.apply { start="2024-02-29T23:45";end="2024-03-01T00:30" }
    s.save()
    check(db.rows.size==2)
    s.draft!!.confirmedDuplicate=s.draft!!.row()
    val b=checkNotNull(s.book)
    val changed=b.history(t).single().row.copy(note="changed")
    mealRepo.change(b.command(t,newId(),MealAction.EDIT,changed,"sample")) { true }
    s.save()
    check(s.failure!!.definition.code=="record.stateConflict" && s.book==null && s.draft==null)
    s.show();s.select(m)
    for(action in listOf(MealAction.EDIT,MealAction.VOID,MealAction.RESTORE)) {
        s.begin(action)
        s.draft!!.apply { reason="sample";day="2024-03-01";customDay=true }
        s.save()
        check(s.failure==null)
    }
    val reloaded=mealRepo.read { true }
    val v=reloaded.history(m).last()
    check(reloaded.size==6 && db.rows.size==6 && v.source==CareSource.CAREGIVER_MANUAL)
    check(v.row.meal?.origin==MealOrigin(t,1) && v.row.meal?.day=="2024-03-01")
    check(v.row.note=="original" && v.row.foods.single().amount=="000.00" && v.row.tags==listOf("a","b"))
    s.back();s.back()
    check(!s.open && s.book==null && s.draft==null)
    println("Meal template, duplicate confirmation, stale origin, owner day, history and fake rows OK")
}
