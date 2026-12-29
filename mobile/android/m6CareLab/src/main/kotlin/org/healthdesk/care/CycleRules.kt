package org.healthdesk.care

import java.time.LocalDate
import java.time.DateTimeException
import java.time.temporal.ChronoUnit.DAYS

enum class CycleGap { COMPLETE, MISSING, UNCERTAIN }
enum class CycleAction { CREATE, EDIT, VOID, RESTORE }
data class CycleEdit(val space:String,val record:String,val operation:String,val expected:Int,val parent:String?,
    val action:CycleAction,val period:CyclePeriod?,val reason:String)
data class CycleVersion(val edit:CycleEdit,val period:CyclePeriod,val voided:Boolean)
data class CycleInterval(val from:String,val to:String,val days:Long?,val excluded:String?)
data class CycleStats(val intervals:List<CycleInterval>,val count:Int,val average:Double?)

private fun date(raw:String):LocalDate {
    val day=try { LocalDate.parse(raw) } catch(_:DateTimeException) { throw CareRejection("input.invalid") }
    careRequire(careDay(day) && raw==day.toString())
    return day
}
private fun validText(s:String,max:Int)=s.codePointCount(0,s.length)<=max &&
    '\u0000' !in s && s.toByteArray().toString(Charsets.UTF_8)==s

data class CyclePeriod(val start:String,val end:String?,val confirmed:Boolean,val gap:CycleGap,
    val notes:String,val summary:String) {
    internal fun check(today:LocalDate) {
        val begin=date(start)
        careRequire(begin<=today && (end==null || date(end) in begin..today))
        careRequire(validText(notes,1000) && validText(summary,1000))
    }
    fun duration(today:LocalDate)=DAYS.between(date(start),end?.let(::date) ?: today)+1
    fun covers(day:LocalDate,today:LocalDate)=day in date(start)..(end?.let(::date) ?: today)
}

class CycleBook private constructor(val space:String,private val versions:List<CycleVersion>) {
    constructor(space:String):this(space,emptyList())
    init { careRequire(careId.matches(space)) }
    val heads get()=versions.associateBy { it.edit.record }.values.sortedByDescending { it.period.start }
    val size get()=versions.size
    fun history(record:String)=versions.filter { it.edit.record==record }
    fun command(record:String,operation:String,action:CycleAction,period:CyclePeriod?,reason:String):CycleEdit {
        val prior=history(record)
        return CycleEdit(space,record,operation,prior.size,prior.lastOrNull()?.edit?.operation,action,period,reason)
    }
    fun apply(edit:CycleEdit,today:LocalDate):CycleBook {
        careRequire(edit.space==space,"session.locked")
        versions.find { it.edit.operation==edit.operation }?.let {
            careRequire(it.edit==edit,"operation.conflict")
            return this
        }
        val prior=history(edit.record)
        val head=prior.lastOrNull()
        val creating=edit.action==CycleAction.CREATE
        val metadata=creating || edit.action==CycleAction.EDIT
        careRequire(careId.matches(edit.record) && careId.matches(edit.operation) && careDay(today))
        careRequire((edit.period!=null)==metadata && validText(edit.reason,200) &&
            edit.reason.none(Char::isISOControl) && (if(creating) edit.reason.isEmpty() else edit.reason.isNotBlank()))
        edit.period?.check(today)
        careRequire(creating==(head==null),"record.stateConflict")
        careRequire(edit.expected==prior.size && edit.parent==head?.edit?.operation,"record.revisionConflict")
        careRequire((head?.voided==true)==(edit.action==CycleAction.RESTORE),"record.stateConflict")
        if(metadata) careRequire(edit.period!=head?.period)
        val period=edit.period ?: head?.period ?: throw CareRejection("input.invalid")
        val voided=edit.action==CycleAction.VOID
        // Open ends are unbounded for conflicts. Only display is capped at today.
        if(!voided) careRequire(heads.none { other ->
            other.edit.record!=edit.record && !other.voided &&
                (period.end==null || period.end>=other.period.start) &&
                (other.period.end?.let { it>=period.start } ?: true)
        },"record.stateConflict")
        careRequire(size<1024,"storage.failed")
        return CycleBook(space,versions+CycleVersion(edit,period,voided))
    }

    fun stats():CycleStats {
        val active=heads.filterNot { it.voided }.asReversed().map { it.period }
        val intervals=active.zipWithNext { previous,next ->
            val excluded=when {
                !previous.confirmed || !next.confirmed -> "cyUnknown"
                next.gap==CycleGap.MISSING -> "cyMissing"
                next.gap==CycleGap.UNCERTAIN -> "cyUncertain"
                else -> null
            }
            val days=if(excluded==null) DAYS.between(date(previous.start),date(next.start)) else null
            CycleInterval(previous.start,next.start,days,excluded)
        }
        val known=intervals.mapNotNull { it.days }
        val average=if(known.isEmpty()) null else ((10L*known.sum()+known.size/2)/known.size)/10.0
        return CycleStats(intervals,known.size,average)
    }
}
