package org.healthdesk.preview

import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZoneOffset

// Local manual domain only. No step-feed identity, sensor, model-derived dimensions or weight copy.
internal val motionCards=setOf(CardId.activity,CardId.bodySize)
internal enum class Sport { walk, run, cycle, swim, strength, other }
internal enum class Effort { unknown, light, moderate, vigorous }
internal enum class Model { unspecified, female, male }
internal enum class SizeField { height, chest, waist, hips }

internal sealed interface MotionInput {
    val card:CardId
    val start:SleepClock
    val note:String
    fun checked():MotionInput
}

internal data class Dimensions(
    override val start:SleepClock,
    val model:Model=Model.unspecified,
    val height:String="", val chest:String="", val waist:String="", val hips:String="",
    override val note:String=""
):MotionInput {
    override val card get()=CardId.bodySize
    fun value(field:SizeField)=when(field) {
        SizeField.height -> height
        SizeField.chest -> chest
        SizeField.waist -> waist
        SizeField.hips -> hips
    }
    override fun checked():Dimensions {
        val values=SizeField.entries.map(::value).filter(String::isNotEmpty)
        if(!manualText(note,500) || values.isEmpty() && model==Model.unspecified ||
            values.any { !measurementDecimal.matches(it) || it.toBigDecimal().signum()<=0 || it.toBigDecimal()>500.toBigDecimal() })
            refuse("input.invalid")
        return copy(start=start.resolved().first)
    }
}

private val km=Regex("[0-9]{1,6}(\\.[0-9]{1,3})?")
private val count=Regex("[0-9]{1,8}")

internal data class Workout(
    override val start:SleepClock, val end:SleepClock,
    val kind:Sport?=null, val effort:Effort=Effort.unknown,
    val distance:String="", val steps:String="", override val note:String=""
):MotionInput {
    override val card get()=CardId.activity
    override fun checked():Workout {
        if(kind==null || !manualText(note,500) || distance.isNotEmpty() && !km.matches(distance) ||
            steps.isNotEmpty() && !count.matches(steps)) refuse("input.invalid")
        return checkedInterval()
    }

    private fun checkedInterval():Workout {
        if(start.zone!=end.zone || start.zone.isEmpty() && start.offset!=end.offset) refuse("input.invalid")
        val (a,s)=start.resolved()
        val (b,e)=end.resolved()
        if(!s.instant.isBefore(e.instant) || a.day>b.day) refuse("input.invalid")
        // Bound serialized day parts well below a single Android CursorWindow.
        if(LocalDate.parse(b.day).toEpochDay()-LocalDate.parse(a.day).toEpochDay()>32767) refuse("input.invalid")
        return copy(start=a,end=b)
    }

    fun previewMinutes():Long? = try {
        val resolved=checkedInterval()
        resolved.end.epochMinute()-resolved.start.epochMinute()
    } catch(_:LocalFailure) { null }

    // Resolve boundaries once, in the original zone. Store the actual per-day allocation
    // alongside this revision so a later time-zone database change cannot rewrite history.
    fun split():List<DayPart> {
        val zone=if(start.zone.isEmpty()) ZoneOffset.ofTotalSeconds(checkNotNull(start.offset)*60) else ZoneId.of(start.zone)
        var date=LocalDate.parse(start.day)
        val last=LocalDate.parse(end.day)
        val until=end.epochMinute()
        var cursor=start.epochMinute()
        var offset=checkNotNull(start.offset)
        return buildList {
            while(cursor<until) {
                if(date>last) refuse("input.invalid")
                val next=date.plusDays(1).atStartOfDay(zone)
                if(next.offset.totalSeconds%60!=0) refuse("input.invalid")
                val edge=minOf(until,next.toEpochSecond()/60)
                if(edge<=cursor) refuse("input.invalid")
                add(DayPart(date,edge-cursor,offset))
                cursor=edge
                date=next.toLocalDate()
                offset=next.offset.totalSeconds/60
            }
        }
    }
}

internal fun SleepClock.epochMinute()=LocalDate.parse(day).atTime(LocalTime.parse(time))
    .toEpochSecond(ZoneOffset.ofTotalSeconds(checkNotNull(offset)*60))/60

internal data class DayPart(val date:LocalDate,val minutes:Long,val offset:Int)
internal data class MotionChange(val input:MotionInput,val space:String,val record:String=newId(),
    val parent:String?=null,val action:ManualAction=ManualAction.ADD,val reason:String="",val operation:String=newId())
internal data class MotionVersion(val change:MotionChange,val source:String,val saved:Long,val parts:List<DayPart>) {
    val record get()=change.record
    val input get()=change.input
    val voided get()=change.action==ManualAction.VOID
    fun next(action:ManualAction,reason:String,input:MotionInput=this.input)=
        MotionChange(input,change.space,record,change.operation,action,reason)
}

internal data class WorkoutTotal(val minutes:Long,val starts:Int,val metres:Long?,val steps:Long?)
internal data class MotionDay(val date:LocalDate,val rows:List<MotionVersion>) {
    fun latest(field:SizeField)=rows.firstNotNullOfOrNull {
        (it.input as? Dimensions)?.value(field)?.takeIf(String::isNotEmpty)
    }
    fun total():WorkoutTotal {
        val starts=rows.mapNotNull { it.input as? Workout }.filter { it.start.day==date.toString() }
        val metres=starts.mapNotNull { it.distance.takeIf(String::isNotEmpty)?.toBigDecimal()?.movePointRight(3)?.longValueExact() }
        val steps=starts.mapNotNull { it.steps.toLongOrNull() }
        return WorkoutTotal(rows.sumOf { v -> v.parts.first { it.date==date }.minutes },starts.size,
            metres.takeIf { it.isNotEmpty() }?.sum(),steps.takeIf { it.isNotEmpty() }?.sum())
    }
}

internal fun motionDays(rows:List<MotionVersion>,end:LocalDate,count:Int):List<MotionDay> {
    require(count in 1..90)
    val from=end.minusDays(count-1L)
    val buckets=List(count) { mutableListOf<MotionVersion>() }
    for(row in rows) if(!row.voided) for(part in row.parts) {
        val index=part.date.toEpochDay()-from.toEpochDay()
        if(index in 0L until count.toLong()) buckets[index.toInt()].add(row)
    }
    return buckets.mapIndexed { i,bucket -> MotionDay(from.plusDays(i.toLong()),bucket.sortedByDescending { it.input.start.epochMinute() }) }
}
