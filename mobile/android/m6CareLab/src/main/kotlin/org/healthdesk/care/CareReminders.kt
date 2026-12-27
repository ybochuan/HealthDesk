package org.healthdesk.care

import java.nio.charset.StandardCharsets
import java.security.MessageDigest
import java.time.*
import java.time.temporal.ChronoUnit
import kotlin.math.abs

/** Read an existing active manual-night projection only. No inferred sleep or automatic selection of conflicting nights. */
data class NightFact(val link:CareLink,val startDay:LocalDate,val bed:LocalTime,val wakeDay:LocalDate,val wake:LocalTime)
enum class RoutineStatus { NO_PLAN, MISSING, CHOOSE, INSIDE, OUTSIDE }
data class RoutineReview(val status:RoutineStatus,val bedDeviation:Long?=null,val wakeDeviation:Long?=null)
enum class RoutineMode { BOTH, BED, WAKE }
data class ReminderSettings(val enabled:Boolean=false,val routine:Boolean=false,val follow:Boolean=false,val medication:Boolean=false,
    val followClock:LocalTime=LocalTime.of(9,0),val routineMode:RoutineMode=RoutineMode.BOTH) {
    fun afterRestore()=copy(enabled=false)
}
enum class ReminderKind { BED, WAKE, FOLLOW, MEDICATION }
data class ReminderRow(val key:String,val kind:ReminderKind,val day:LocalDate,val clock:LocalTime,val wakeDay:LocalDate?,
    val source:String?,val deadline:Instant?)
data class ReminderSnapshot(val space:String,val generation:Long,val zone:ZoneId,val rows:List<ReminderRow>)

object ReminderRules {
    private fun hash(id:String)=MessageDigest.getInstance("SHA-256").digest(id.toByteArray(StandardCharsets.UTF_8))
        .joinToString("") { "%02x".format(it) }
    private fun target(book:CareBook,wakeDay:LocalDate)=book.revisions.asReversed().mapNotNull { it.value as? RoutinePlan }
        .filter { it.effective<=wakeDay }.maxByOrNull { it.effective }?.target(wakeDay)
    private fun local(day:LocalDate,clock:LocalTime,zone:ZoneId):Instant? {
        val dateTime=day.atTime(clock)
        // No gap correction. Ambiguous wall time fires once, at earliest absolute instant.
        return zone.rules.getValidOffsets(dateTime).map { dateTime.toInstant(it) }.minOrNull()
    }
    fun snapshot(book:CareBook,settings:ReminderSettings,generation:Long,from:LocalDate,zone:ZoneId,days:Int=28):ReminderSnapshot {
        careRequire(generation>0&&careDay(from)&&days in 1..28&&careDay(from.plusDays(days.toLong()))&&careClock(settings.followClock))
        if(!settings.enabled) return ReminderSnapshot(book.space,generation,zone,emptyList())
        val until=from.plusDays(days.toLong())
        val result=mutableListOf<ReminderRow>()
        fun add(key:String,kind:ReminderKind,day:LocalDate,time:LocalTime,wake:LocalDate?=null,source:String?=null) {
            if(day>=from&&day<until) result.add(ReminderRow(hash(key),kind,day,time,wake,source,local(day,time,zone)))
        }
        if(settings.routine) for(index in 0..days) {
            val wakeDay=from.plusDays(index.toLong())
            val p=target(book,wakeDay) ?: continue
            if(settings.routineMode!=RoutineMode.BED)
                add("healthdesk.routine.v1:${book.space}:wake:$wakeDay:${p.wake}",ReminderKind.WAKE,wakeDay,p.wake,wakeDay)
            if(settings.routineMode!=RoutineMode.WAKE) {
                val bedDay=if(p.bed>p.wake) wakeDay.minusDays(1) else wakeDay
                add("healthdesk.routine.v1:${book.space}:bed:$bedDay:${p.bed}",ReminderKind.BED,bedDay,p.bed,wakeDay)
            }
        }
        for(row in book.heads()) {
            val id=row.edit.record
            when(val v=row.value) {
                is FollowPlan -> if(settings.follow&&v.status==FollowStatus.OPEN)
                    add("healthdesk.follow.v2:${book.space}:$id:${v.due}",ReminderKind.FOLLOW,v.due,settings.followClock,source=id)
                is DosePlan -> if(settings.medication) for(index in 0 until days) {
                    val day=from.plusDays(index.toLong())
                    if(v.applies(day)) add("healthdesk.dose.v1:${book.space}:$id:$day:${v.time}",ReminderKind.MEDICATION,day,v.time,source=id)
                }
                else -> Unit
            }
        }
        return ReminderSnapshot(book.space,generation,zone,result.distinctBy { it.key }
            .sortedWith(compareBy<ReminderRow>({ it.day },{ it.clock },{ it.key })))
    }

    fun review(book:CareBook,day:LocalDate,nights:List<NightFact>,selected:CareLink?=null):RoutineReview {
        careRequire(careDay(day))
        val plan=target(book,day) ?: return RoutineReview(RoutineStatus.NO_PLAN)
        val allowed=nights.filter { it.wakeDay==day&&it.link.space==book.space&&it.link.kind==LinkKind.SLEEP &&
            careId.matches(it.link.record)&&it.link.revision?.let(careId::matches)==true&&careDay(it.startDay)&&
            careClock(it.bed)&&careClock(it.wake)&&it.startDay<=it.wakeDay }
        if(allowed.isEmpty()) return RoutineReview(RoutineStatus.MISSING)
        val source=(if(selected!=null) allowed.singleOrNull { it.link==selected } else allowed.singleOrNull())
            ?: return RoutineReview(RoutineStatus.CHOOSE)
        val expectedBed=if(plan.bed>plan.wake) day.minusDays(1) else day
        val bed=ChronoUnit.MINUTES.between(expectedBed.atTime(plan.bed),source.startDay.atTime(source.bed))
        val wake=ChronoUnit.MINUTES.between(day.atTime(plan.wake),source.wakeDay.atTime(source.wake))
        return RoutineReview(if(maxOf(abs(bed),abs(wake))<=plan.window) RoutineStatus.INSIDE else RoutineStatus.OUTSIDE,bed,wake)
    }
}

enum class NoticeStatus { OUTCOME_UNKNOWN, PENDING, FAILED, SNOOZED, ACKNOWLEDGED }
enum class ReceiptAction { ATTEMPT, IN_APP_VISIBLE, FAILED, ACKNOWLEDGE, SNOOZE, RESUME }
data class ReminderEdit(val space:String,val generation:Long,val key:String,val operation:String,val expected:Int,
    val action:ReceiptAction,val at:Instant,val minutes:Int?=null)
data class ReminderState(val key:String,val status:NoticeStatus,val until:Instant?,val day:LocalDate,val deadline:Instant,
    val zone:ZoneId,val kind:ReminderKind,val last:Instant)
data class ReminderVersion(val edit:ReminderEdit,val state:ReminderState)

/**
 * In-app receipt reducer only, intentionally cannot send platform notifications or change care facts.
 * MemberGate must generate the authoritative snapshot, serialize mutations and guard final publication.
 */
class ReminderBook private constructor(val space:String,private val journal:List<ReminderVersion>) {
    constructor(space:String):this(space,emptyList())
    init { careRequire(careId.matches(space)) }
    val revisions:List<ReminderVersion> get()=journal.toList()
    fun states():List<ReminderState> = journal.associateBy { it.edit.key }.values.map { it.state }
    fun pending(snapshot:ReminderSnapshot):List<ReminderState> {
        careRequire(snapshot.space==space,"session.locked")
        val keys=snapshot.rows.map { it.key }.toSet()
        return states().filter { it.key in keys&&it.status!=NoticeStatus.ACKNOWLEDGED }
    }
    private fun within(state:ReminderState,time:Instant):Boolean {
        val window=if(state.kind==ReminderKind.FOLLOW) 7200L else 900L
        return time>=state.deadline&&time<=state.deadline.plusSeconds(window)&&time.atZone(state.zone).toLocalDate()==state.day
    }
    fun apply(edit:ReminderEdit,snapshot:ReminderSnapshot):ReminderBook {
        careRequire(edit.space==space&&snapshot.space==space,"session.locked")
        careRequire(edit.generation==snapshot.generation&&edit.generation>0,"alert.paused")
        careRequire(edit.key.matches(Regex("[0-9a-f]{64}"))&&careId.matches(edit.operation)&&careInstant(edit.at))
        careRequire((edit.action==ReceiptAction.SNOOZE)==(edit.minutes!=null))
        journal.firstOrNull { it.edit.operation==edit.operation }?.let {
            careRequire(it.edit==edit,"operation.conflict");return this
        }
        careRequire(edit.expected==journal.size,"record.revisionConflict")
        val row=snapshot.rows.singleOrNull { it.key==edit.key } ?: throw CareRejection("alert.paused")
        val previous=states().find { it.key==row.key }
        if(previous!=null) careRequire(edit.at>=previous.last,"record.stateConflict")
        val new=when(edit.action) {
            ReceiptAction.ATTEMPT -> {
                careRequire(previous==null,"record.stateConflict")
                val deadline=row.deadline ?: throw CareRejection("alert.paused")
                val initial=ReminderState(row.key,NoticeStatus.OUTCOME_UNKNOWN,null,row.day,deadline,snapshot.zone,row.kind,edit.at)
                careRequire(within(initial,edit.at),"alert.snoozeOutsideWindow")
                initial
            }
            else -> {
                val old=previous ?: throw CareRejection("record.stateConflict")
                careRequire(old.kind==row.kind&&old.day==row.day,"alert.paused")
                val next=when(edit.action) {
                    ReceiptAction.IN_APP_VISIBLE,ReceiptAction.FAILED -> {
                        careRequire(old.status==NoticeStatus.OUTCOME_UNKNOWN,"record.stateConflict")
                        old.copy(status=if(edit.action==ReceiptAction.IN_APP_VISIBLE) NoticeStatus.PENDING else NoticeStatus.FAILED)
                    }
                    ReceiptAction.ACKNOWLEDGE -> {
                        careRequire(old.status in setOf(NoticeStatus.OUTCOME_UNKNOWN,NoticeStatus.PENDING,NoticeStatus.FAILED),"record.stateConflict")
                        old.copy(status=NoticeStatus.ACKNOWLEDGED)
                    }
                    ReceiptAction.SNOOZE -> {
                        careRequire(old.status in setOf(NoticeStatus.PENDING,NoticeStatus.FAILED),"record.stateConflict")
                        careRequire(row.deadline==old.deadline&&snapshot.zone==old.zone,"alert.paused")
                        val minutes=checkNotNull(edit.minutes)
                        careRequire(minutes in setOf(1,5,10,30,60))
                        val until=edit.at.plusSeconds(minutes*60L)
                        careRequire(within(old,edit.at)&&within(old,until),"alert.snoozeOutsideWindow")
                        old.copy(status=NoticeStatus.SNOOZED,until=until)
                    }
                    ReceiptAction.RESUME -> {
                        careRequire(old.status==NoticeStatus.SNOOZED&&old.until!=null&&edit.at>=old.until,"record.stateConflict")
                        careRequire(row.deadline==old.deadline&&snapshot.zone==old.zone,"alert.paused")
                        careRequire(within(old,edit.at),"alert.snoozeOutsideWindow")
                        old.copy(status=NoticeStatus.PENDING,until=null)
                    }
                    ReceiptAction.ATTEMPT -> error("unreachable")
                }
                next.copy(last=edit.at)
            }
        }
        return ReminderBook(space,journal+ReminderVersion(edit,new))
    }
}
