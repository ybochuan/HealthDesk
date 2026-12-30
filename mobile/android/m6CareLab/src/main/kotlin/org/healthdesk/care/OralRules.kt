package org.healthdesk.care

import java.time.*
import java.util.Collections

enum class OralKind(val key:String) {
    BRUSH("brush"), FLOSS("floss"), RINSE("rinse"), OTHER_CARE("otherCare"), OPEN("open"), REPLACE("replace"),
    PROFILE("profile"), SYMPTOM("symptom"), CLEANING("cleaning"), CHECKUP("checkup"),
    TREATMENT("treatment"), REVIEW("review");
    val care get()=this==BRUSH || this==FLOSS || this==RINSE || this==OTHER_CARE
    val supply get()=this==OPEN || this==REPLACE
    val clinical get()=!care && !supply
}
enum class OralAction { CREATE, EDIT, VOID, RESTORE }
data class OralRow(val kind:OralKind,val date:String,val time:String,val seconds:Int?,val teeth:List<Int>,
    val product:String,val detail:String,val note:String)
data class OralEdit(val space:String,val record:String,val operation:String,val expected:Int,val parent:String?,
    val action:OralAction,val row:OralRow?,val reason:String)
data class OralVersion(val edit:OralEdit,val row:OralRow,val source:CareSource,val accepted:LocalDateTime,val saved:Instant) {
    val voided get()=edit.action==OralAction.VOID
}
data class OralStats(val brushes:Int,val floss:Int,val timed:Int,val seconds:Int,val days:List<Int?>)

class OralBook private constructor(val space:String,val source:CareSource,private val versions:List<OralVersion>) {
    constructor(space:String,source:CareSource):this(space,source,emptyList())
    init { careRequire(careId.matches(space)) }
    val size get()=versions.size
    val heads get()=versions.associateBy { it.edit.record }.values.toList().asReversed()
        .sortedByDescending { it.row.date+it.row.time }
    fun history(record:String)=versions.filter { it.edit.record==record }
    fun command(record:String,operation:String,action:OralAction,row:OralRow?,reason:String):OralEdit {
        val prior=history(record)
        return OralEdit(space,record,operation,prior.size,prior.lastOrNull()?.edit?.operation,action,row,reason)
    }
    fun apply(edit:OralEdit,now:LocalDateTime,saved:Instant):OralBook {
        careRequire(edit.space==space,"session.locked")
        val request=edit.copy(row=edit.row?.let { it.copy(teeth=Collections.unmodifiableList(ArrayList(it.teeth))) })
        versions.firstOrNull { it.edit.operation==request.operation }?.let {
            careRequire(it.edit==request,"operation.conflict")
            return this
        }
        careRequire(careId.matches(request.record) && careId.matches(request.operation) &&
            careInstant(saved) && careDay(now.toLocalDate()))
        val creating=request.action==OralAction.CREATE
        careRequire(oralText(request.reason,200) && creating==request.reason.isBlank())
        careRequire((request.row!=null)==(creating || request.action==OralAction.EDIT))
        request.row?.validate(now)
        val prior=history(request.record)
        val last=prior.lastOrNull()
        careRequire(request.expected==prior.size && request.parent==last?.edit?.operation,"record.revisionConflict")
        careRequire(creating==(last==null) && (last?.voided==true)==(request.action==OralAction.RESTORE),"record.stateConflict")
        if(request.action==OralAction.EDIT) careRequire(last?.row!=request.row,"record.stateConflict")
        val row=request.row ?: last?.row ?: throw CareRejection("record.stateConflict")
        careRequire(size<1024,"storage.failed")
        return OralBook(space,source,versions+OralVersion(request,row,source,now,saved))
    }

    /** A null daily count is absence of a brush record. Timed counts include explicit zero. */
    fun stats(end:LocalDate,days:Int):OralStats {
        careRequire(days in 1..90)
        val start=end.minusDays(days-1L)
        val counts=MutableList<Int?>(days) { null }
        var brushes=0;var floss=0;var timed=0;var seconds=0
        for(head in heads) {
            if(head.voided) continue
            val r=head.row
            val date=LocalDate.parse(r.date)
            if(date !in start..end) continue
            if(r.kind==OralKind.FLOSS) floss++
            if(r.kind!=OralKind.BRUSH) continue
            val i=(date.toEpochDay()-start.toEpochDay()).toInt()
            counts[i]=(counts[i] ?: 0)+1
            brushes++
            r.seconds?.let { timed++;seconds+=it }
        }
        return OralStats(brushes,floss,timed,seconds,counts)
    }
}

private fun oralText(value:String,max:Int)=value.codePointCount(0,value.length)<=max &&
    value.none(Char::isISOControl) && value.toByteArray().toString(Charsets.UTF_8)==value

private fun OralRow.validate(now:LocalDateTime) {
    // Desktop stores local wall minutes, including DST gaps, with no inferred instant.
    careRequire(date.length==10 && time.length==5)
    val minute=try { LocalDateTime.parse(date+"T"+time) } catch(_:DateTimeException) { throw CareRejection("input.invalid") }
    careRequire(careDay(minute.toLocalDate()) && minute.toString()==date+"T"+time && minute<=now)
    careRequire(seconds==null || (kind.care && seconds in 0..86400))
    careRequire(teeth.size<=52 && teeth.zipWithNext().all { (a,b) -> a<b } && teeth.all {
        when(it/10) { in 1..4 -> it%10 in 1..8; in 5..8 -> it%10 in 1..5; else -> false }
    })
    careRequire(oralText(product,120) && oralText(detail,200) && oralText(note,1000))
    if(kind.supply) careRequire(product.isNotBlank())
    if(kind.clinical) {
        careRequire(product.isEmpty() && detail.isNotBlank())
        careRequire(kind!=OralKind.PROFILE || teeth.isNotEmpty())
    }
}
