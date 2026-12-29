package org.healthdesk.care

import java.time.*
import java.util.Collections

enum class MealKind { BREAKFAST, LUNCH, DINNER, SNACK, DRINK, OTHER }
data class MealFood(val name:String,val drink:Boolean,val amount:String?,val unit:String)
data class MealOrigin(val id:String,val revision:Int)
data class MealTiming(val start:String,val end:String?,val day:String,val origin:MealOrigin?)
data class MealRow(val kind:MealKind,val foods:List<MealFood>,val tags:List<String>,val source:String,
    val note:String,val name:String?,val meal:MealTiming?)
data class MealStats(val count:Int,val drinks:Int,val days:List<List<String>>,val byKind:Map<MealKind,List<String>>)
enum class MealAction { CREATE, EDIT, VOID, RESTORE }
data class MealEdit(val space:String,val record:String,val operation:String,val expected:Int,val parent:String?,
    val action:MealAction,val row:MealRow?,val reason:String)
data class MealVersion(val edit:MealEdit,val row:MealRow,val source:CareSource,val accepted:LocalDateTime,val saved:Instant) {
    val voided get()=edit.action==MealAction.VOID
}
class MealBook private constructor(val space:String,val source:CareSource,private val versions:List<MealVersion>,private val encodedBytes:Int) {
    constructor(space:String,source:CareSource):this(space,source,emptyList(),0)
    init { careRequire(careId.matches(space)) }
    val size get()=versions.size
    val heads get()=versions.associateBy { it.edit.record }.values.toList().asReversed()
        .sortedByDescending { it.row.meal?.let { m -> m.day+m.start } ?: it.row.name.orEmpty() }
    fun history(record:String)=versions.filter { it.edit.record==record }
    fun command(record:String,operation:String,action:MealAction,row:MealRow?,reason:String):MealEdit {
        val prior=history(record)
        return MealEdit(space,record,operation,prior.size,prior.lastOrNull()?.edit?.operation,action,row,reason)
    }
    fun apply(edit:MealEdit,now:LocalDateTime,saved:Instant):MealBook {
        careRequire(edit.space==space,"session.locked")
        val request=edit.copy(row=edit.row?.snapshot())
        versions.firstOrNull { it.edit.operation==request.operation }?.let {
            careRequire(it.edit==request,"operation.conflict")
            return this
        }
        careRequire(careId.matches(request.record) && careId.matches(request.operation) &&
            careInstant(saved) && careDay(now.toLocalDate()))
        val creating=request.action==MealAction.CREATE
        careRequire(cleanMeal(request.reason,200) && creating==request.reason.isBlank())
        careRequire((request.row!=null)==(creating || request.action==MealAction.EDIT))
        val prior=history(request.record)
        val last=prior.lastOrNull()
        careRequire(request.expected==prior.size && request.parent==last?.edit?.operation,"record.revisionConflict")
        careRequire(creating==(last==null) && (last?.voided==true)==(request.action==MealAction.RESTORE),"record.stateConflict")
        request.row?.let { next ->
            next.validate(now)
            val origin=next.meal?.origin
            if(last!=null) {
                // A correction may keep an old template snapshot, never rebind it.
                careRequire(last.row!=next && (last.row.name==null)==(next.name==null) &&
                    last.row.meal?.origin==origin,"record.stateConflict")
            } else if(origin!=null) {
                val template=activeTemplate(origin.id)
                careRequire(template.edit.expected+1==origin.revision,"record.stateConflict")
            }
        }
        val row=request.row ?: last?.row ?: throw CareRejection("record.stateConflict")
        careRequire(size<1024,"storage.failed")
        val accepted=MealVersion(request,row,source,now,saved)
        val bytes=encodedBytes+MealCodec.encode(accepted).size
        careRequire(bytes<=16*1024*1024,"storage.failed")
        return MealBook(space,source,versions+accepted,bytes)
    }

    private fun activeTemplate(id:String)=history(id).lastOrNull()?.takeIf { !it.voided && it.row.name!=null }
        ?: throw CareRejection("record.stateConflict")

    fun copyTemplate(id:String,start:String):MealRow {
        val template=activeTemplate(id)
        val timing=MealTiming(start,null,start.take(10),MealOrigin(id,template.edit.expected+1))
        return template.row.copy(name=null,meal=timing).snapshot()
    }

    fun similar(row:MealRow,exclude:String?):Boolean {
        val start=row.meal?.start ?: return false
        fun names(r:MealRow)=r.foods.map { it.drink.toString()+":"+it.name.trim().lowercase() }.sorted()
        val key=names(row)
        return heads.any { !it.voided && it.edit.record!=exclude && it.row.meal?.start==start &&
            it.row.kind==row.kind && names(it.row)==key }
    }

    fun stats(end:LocalDate,span:Int):MealStats {
        careRequire(span in 1..90 && careDay(end) && careDay(end.minusDays(span-1L)))
        val first=end.toEpochDay()-span+1
        val days=List(span) { mutableListOf<String>() }
        val kinds=MealKind.entries.associateWith { mutableListOf<String>() }
        var count=0;var drinks=0
        for(v in heads) {
            if(v.voided) continue
            val m=v.row.meal ?: continue
            val index=LocalDate.parse(m.day).toEpochDay()-first
            if(index !in 0L until span.toLong()) continue
            val time=m.start.substring(11)
            days[index.toInt()]+=time
            kinds.getValue(v.row.kind)+=time
            count++
            drinks+=v.row.foods.count { it.drink }
        }
        return MealStats(count,drinks,days.map { it.sorted() },kinds.mapValues { it.value.sorted() })
    }
}

private fun MealRow.snapshot()=copy(foods=Collections.unmodifiableList(ArrayList(foods)),
    tags=Collections.unmodifiableList(ArrayList(tags)))
private val portion=Regex("[0-9]{1,12}([.][0-9]{1,6})?")
private fun cleanMeal(s:String,n:Int)=s.codePointCount(0,s.length)<=n && s.none(Char::isISOControl) &&
    s.toByteArray().toString(Charsets.UTF_8)==s
private fun minute(raw:String):LocalDateTime {
    careRequire(raw.length==16)
    val stamp=try { LocalDateTime.parse(raw) } catch(_:DateTimeException) { throw CareRejection("input.invalid") }
    careRequire(careDay(stamp.toLocalDate()) && stamp.toString()==raw)
    return stamp
}

internal fun MealRow.validate(now:LocalDateTime) {
    careRequire(foods.size in 1..40 && tags.size<=20 && cleanMeal(source,100) && cleanMeal(note,1000))
    for(f in foods) {
        careRequire(cleanMeal(f.name,100) && f.name.isNotBlank() && cleanMeal(f.unit,20))
        careRequire(if(f.amount==null) f.unit.isEmpty() else portion.matches(f.amount) && f.unit.isNotBlank())
    }
    careRequire(tags.all { cleanMeal(it,32) && it.isNotBlank() } && tags.map { it.trim() }.distinct().size==tags.size)
    if(meal==null) {
        careRequire(name!=null && name.isNotBlank() && cleanMeal(name,60))
        return
    }
    careRequire(name==null)
    val start=minute(meal.start)
    val end=meal.end?.let(::minute) ?: start
    careRequire(end>=start && end<=now && minute(meal.day+"T00:00")<=now)
    meal.origin?.let { careRequire(careId.matches(it.id) && it.revision>0) }
}
