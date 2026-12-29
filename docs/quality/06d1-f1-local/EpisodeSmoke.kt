package org.healthdesk.preview

import org.healthdesk.care.*

internal val MemberGate.episodes:EpisodeRepository get()=episodeRepo
private lateinit var episodeRepo:EpisodeRepository

fun main() {
    val db=FakeDb(newId())
    val room=MemberDatabase(db)
    episodeRepo=EpisodeRepository(room,db.spaceId,Slot.A)
    val s=EpisodeState(EpisodeController(MemberGate(CycleRepository(room,db.spaceId,Slot.A)),1L))
    s.show()
    s.begin(EpisodeAction.CREATE)
    s.draft!!.apply { name="Fixture";clock(day="2024-01-01") }
    s.save()
    check(db.rows.isEmpty() && s.failure!!.definition.code=="episode.rangeInvalid")
    s.draft!!.source="visit"
    s.save()
    val course=checkNotNull(s.selected)
    s.begin(EpisodeAction.CREATE)
    val f=checkNotNull(s.draft)
    f.name="Example"
    f.clock("2024-03-10","02:30","America/New_York")
    check(f.choices().isEmpty() && f.row()==null)
    f.clock("2024-11-03","01:30")
    check(f.choices()==listOf(-240,-300) && f.row()==null)
    s.save()
    check(db.rows.size==1)
    f.choose(-240)
    f.clock(minute="01:31")
    check(f.row()==null)
    f.choose(-300)
    s.save()
    val symptom=checkNotNull(s.selected)
    check((s.book!!.points(course).single().row as Symptom).utc=="2024-11-03T06:31:00Z")
    s.begin(EpisodeAction.EDIT)
    s.draft!!.apply { reason="fixture";level="gone" }
    s.save()
    s.back()
    check(s.selected==course)
    for(action in listOf(EpisodeAction.VOID,EpisodeAction.RESTORE)) {
        s.begin(action)
        s.draft!!.reason="fixture"
        s.save()
        check(s.book!!.points(course).isEmpty()==(action==EpisodeAction.VOID))
    }
    val loaded=episodeRepo.read { true }
    check(loaded.size==5 && loaded.history(symptom).size==2)
    check((loaded.points(course).single().row as Symptom).level=="gone")
    s.back();s.back()
    check(!s.open && s.book==null && s.draft==null)
    println("Episode draft, gap, explicit fold, edit, archive and fake rows OK")
}
