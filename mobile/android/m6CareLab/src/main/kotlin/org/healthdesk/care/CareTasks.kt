package org.healthdesk.care

import java.time.*
import java.util.Collections

/** Existing ErrorCatalog is authoritative for these codes. This layer is not an authorization or storage boundary. */
class CareRejection(val code:String):RuntimeException(code)
internal fun careRequire(ok:Boolean,code:String="input.invalid") { if(!ok) throw CareRejection(code) }
internal val careId=Regex("[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}")
internal fun careDay(d:LocalDate)=d.year in 1..9999
internal fun careClock(t:LocalTime)=t.second==0 && t.nano==0
private fun careText(s:String,max:Int,nonblank:Boolean=false,controls:Boolean=false)=
    s.codePointCount(0,s.length)<=max && '\u0000' !in s &&
    s.toByteArray(Charsets.UTF_8).toString(Charsets.UTF_8)==s &&
    (!nonblank || s.isNotBlank()) && (!controls || s.none(Char::isISOControl))
internal fun careInstant(t:Instant)=t>=Instant.parse("0001-01-01T00:00:00Z") &&
    t<=Instant.parse("9999-12-31T23:59:59.999Z") && t.nano%1_000_000==0

enum class CareSource { SELF_MANUAL, CAREGIVER_MANUAL }
enum class CareAction { ADD, EDIT, VOID, RESTORE, POSTPONE, DISMISS, FINISH }
enum class LinkKind { SLEEP, MEASUREMENT, REPORT, ENCOUNTER, EPISODE, SYMPTOM, MEDICATION }
data class CareLink(val space:String,val kind:LinkKind,val record:String,val revision:String?) {
    internal fun checked(spaceId:String) {
        careRequire(space==spaceId,"record.linkLost")
        careRequire(careId.matches(record))
        val pinned=kind in setOf(LinkKind.SLEEP,LinkKind.MEASUREMENT,LinkKind.REPORT,LinkKind.ENCOUNTER)
        careRequire(if(pinned) revision!=null && careId.matches(revision) else revision==null)
    }
}
sealed interface CareValue
data class NightTarget(val bed:LocalTime,val wake:LocalTime,val window:Int) {
    internal fun checked()=careRequire(careClock(bed)&&careClock(wake)&&bed!=wake&&window in 0..720)
}
data class RoutinePlan(val effective:LocalDate,val weekday:NightTarget?,val weekend:NightTarget?):CareValue {
    internal fun target(day:LocalDate)=if(day.dayOfWeek in setOf(DayOfWeek.SATURDAY,DayOfWeek.SUNDAY)) weekend else weekday
}
enum class FollowStatus { OPEN, DISMISSED, FINISHED }
data class FollowPlan(val due:LocalDate,val reason:String,val status:FollowStatus=FollowStatus.OPEN,val link:CareLink?=null,val completion:CareLink?=null):CareValue
data class DosePlan(val name:String,val time:LocalTime,val start:LocalDate,val end:LocalDate?,val enabled:Boolean):CareValue {
    internal fun applies(day:LocalDate)=enabled&&day>=start&&(end==null||day<=end)
}
enum class MedicineKind { MEDICATION, REACTION }
enum class Adherence { UNKNOWN, YES, NO }
/** Preserve original local clock, original offset, optional known IANA zone and absolute recorded instant. */
data class CareMoment(val day:LocalDate,val clock:LocalTime,val zone:String?,val offsetMinutes:Int,val instant:Instant) {
    internal fun checked() {
        careRequire(careDay(day)&&careClock(clock)&&offsetMinutes in -840..840&&careInstant(instant))
        val offset=ZoneOffset.ofTotalSeconds(offsetMinutes*60)
        val local=day.atTime(clock)
        careRequire(local.toInstant(offset)==instant)
        if(zone!=null) {
            careRequire(zone.length<=96 && zone in ZoneId.getAvailableZoneIds() &&
                zone!="localtime" && !zone.startsWith("posix/") && !zone.startsWith("right/"))
            careRequire(offset in ZoneId.of(zone).rules.getValidOffsets(local))
        }
    }
}
data class MedicationFact(val kind:MedicineKind,val name:String,val moment:CareMoment,val dose:String,
    val frequency:String,val start:LocalDate?,val end:LocalDate?,val adherence:Adherence?,val stop:String,val note:String,
    val links:List<CareLink>):CareValue {
    internal fun checked(space:String) {
        moment.checked()
        careRequire(careText(name,160,true,true)&&careText(dose,160,controls=true)&&careText(frequency,160,controls=true)&&
            careText(stop,1000)&&careText(note,1000)&&links.size<=500&&links.distinct().size==links.size)
        links.forEach { link ->
            link.checked(space)
            careRequire(link.kind in setOf(LinkKind.EPISODE,LinkKind.SYMPTOM,LinkKind.ENCOUNTER,LinkKind.MEDICATION) &&
                (link.kind!=LinkKind.MEDICATION||kind==MedicineKind.REACTION))
        }
        if(kind==MedicineKind.REACTION) {
            careRequire(dose.isEmpty()&&frequency.isEmpty()&&start==null&&end==null&&adherence==null&&stop.isEmpty())
        } else {
            careRequire(adherence!=null && (start==null||careDay(start)&&start<=moment.day) &&
                (end==null||careDay(end)&&end>=moment.day) && (end!=null||stop.isEmpty()),"medication.rangeInvalid")
        }
    }
}
data class CareEdit(val space:String,val record:String,val operation:String,val expected:Int,val parent:String?,val action:CareAction,
    val value:CareValue?,val reason:String)
data class CareVersion(val edit:CareEdit,val value:CareValue,val source:CareSource,val saved:Instant,val voided:Boolean)

/**
 * Pure immutable member journal. Native caller must derive space and source from its current lease,
 * resolve links itself and apply returned version in a short encrypted CAS transaction before delivery.
 * Neither this type nor the supplied facts can grant native authorization.
 */
class CareBook private constructor(val space:String, private val journal:List<CareVersion>) {
    constructor(space:String):this(space,emptyList())
    init { careRequire(careId.matches(space)) }
    val revisions:List<CareVersion> get()=journal.toList()
    fun heads():List<CareVersion> = journal.associateBy { it.edit.record }.values.filterNot { it.voided }
    private fun currentLinks()=heads().filter { (it.value as? MedicationFact)?.kind==MedicineKind.MEDICATION }
        .map { CareLink(space,LinkKind.MEDICATION,it.edit.record,null) }.toSet()

    fun apply(request:CareEdit,source:CareSource,saved:Instant,facts:Set<CareLink> = emptySet()):CareBook {
        careRequire(request.space==space,"session.locked")
        // Copy the one caller-owned collection before comparing/storing it.
        val c=request.copy(value=(request.value as? MedicationFact)?.let { it.copy(links=Collections.unmodifiableList(ArrayList(it.links))) } ?: request.value)
        careRequire(careId.matches(c.record)&&careId.matches(c.operation)&&careInstant(saved))
        journal.firstOrNull { it.edit.operation==c.operation }?.let {
            careRequire(it.edit==c&&it.source==source,"operation.conflict")
            return this
        }
        careRequire(c.expected==journal.size,"record.revisionConflict")
        val head=journal.lastOrNull { it.edit.record==c.record }
        careRequire(head?.edit?.operation==c.parent,"record.revisionConflict")
        careRequire(careText(c.reason,200,c.action!=CareAction.ADD,true) &&
            (c.action!=CareAction.ADD||c.reason.isEmpty()))
        val old=head?.value
        val valid= currentLinks()+facts.filter { it.space==space && it.kind!=LinkKind.MEDICATION }
        fun linked(link:CareLink,prev:List<CareLink> = emptyList()) {
            link.checked(space)
            careRequire(link in valid||link in prev,"record.linkLost")
        }
        val value:CareValue
        var voided=false
        if(c.action==CareAction.ADD) {
            careRequire(head==null,"record.stateConflict")
            value=c.value ?: throw CareRejection("input.invalid")
        } else {
            careRequire(head!=null,"record.stateConflict")
            val last=checkNotNull(head)
            if(old is FollowPlan) {
                careRequire(!last.voided,"record.stateConflict")
                value=when(c.action) {
                    CareAction.POSTPONE -> {
                        val next=c.value as? FollowPlan ?: throw CareRejection("input.invalid")
                        careRequire(old.status==FollowStatus.OPEN&&next.due>old.due&&
                            next==old.copy(due=next.due,reason=next.reason),"record.stateConflict")
                        next
                    }
                    CareAction.DISMISS -> {
                        careRequire(old.status==FollowStatus.OPEN&&c.value==null,"record.stateConflict")
                        old.copy(status=FollowStatus.DISMISSED)
                    }
                    CareAction.FINISH -> {
                        val next=c.value as? FollowPlan ?: throw CareRejection("input.invalid")
                        val fact=next.completion ?: throw CareRejection("record.linkLost")
                        careRequire(old.status==FollowStatus.OPEN&&next==old.copy(status=FollowStatus.FINISHED,completion=fact),"record.stateConflict")
                        careRequire(old.link?.record!=fact.record,"record.stateConflict")
                        linked(fact);next
                    }
                    CareAction.RESTORE -> {
                        careRequire(old.status!=FollowStatus.OPEN&&c.value==null,"record.stateConflict")
                        old.copy(status=FollowStatus.OPEN,completion=null)
                    }
                    else -> throw CareRejection("record.stateConflict")
                }
            } else {
                careRequire(old !is RoutinePlan,"record.stateConflict") // disable by a new effective plan, never erase prior plan.
                value=when(c.action) {
                    CareAction.EDIT -> {
                        careRequire(!last.voided,"record.stateConflict")
                        val next=c.value ?: throw CareRejection("input.invalid")
                        careRequire(old?.javaClass==next.javaClass && old!=next)
                        if(old is MedicationFact&&next is MedicationFact) careRequire(old.kind==next.kind)
                        next
                    }
                    CareAction.VOID -> {
                        careRequire(!last.voided&&c.value==null,"record.stateConflict")
                        voided=true;checkNotNull(old)
                    }
                    CareAction.RESTORE -> {
                        careRequire(last.voided&&c.value==null,"record.stateConflict")
                        checkNotNull(old)
                    }
                    else -> throw CareRejection("record.stateConflict")
                }
            }
        }
        when(value) {
            is RoutinePlan -> {
                careRequire(careDay(value.effective))
                value.weekday?.checked();value.weekend?.checked()
            }
            is FollowPlan -> {
                careRequire(careDay(value.due)&&careText(value.reason,200,true,true))
                if(c.action==CareAction.ADD) careRequire(value.status==FollowStatus.OPEN&&value.completion==null)
                for(link in listOfNotNull(value.link,value.completion)) {
                    careRequire(link.kind in setOf(LinkKind.MEASUREMENT,LinkKind.REPORT))
                    link.checked(space)
                }
                if(c.action==CareAction.ADD) value.link?.let { linked(it) }
                careRequire((value.status==FollowStatus.FINISHED)==(value.completion!=null))
            }
            is DosePlan -> careRequire(careText(value.name,100,true,true)&&careClock(value.time)&&careDay(value.start)&&
                (value.end==null||careDay(value.end)&&value.end>=value.start))
            is MedicationFact -> {
                value.checked(space)
                if(c.action==CareAction.ADD||c.action==CareAction.EDIT)
                    value.links.forEach { linked(it,(old as? MedicationFact)?.links.orEmpty()) }
            }
        }
        return CareBook(space,journal+CareVersion(c,value,source,saved,voided))
    }
}
