package org.healthdesk.care

import java.time.*

/** D1b-A has no reference field. Revisit retains wording only. */
data class EncounterRow(val date:String,val hospital:String,val department:String,val doctor:String,
    val reason:String,val diagnosis:String,val advice:String,val revisit:String,val note:String)
enum class EncounterAction { CREATE, EDIT, VOID, RESTORE }
data class EncounterEdit(val space:String,val record:String,val operation:String,val expected:Int,val parent:String?,
    val action:EncounterAction,val row:EncounterRow?,val reason:String)
data class EncounterVersion(val edit:EncounterEdit,val row:EncounterRow,val source:CareSource,val accepted:LocalDateTime,val saved:Instant) {
    val voided get()=edit.action==EncounterAction.VOID
}
class EncounterBook private constructor(val space:String,val source:CareSource,private val versions:List<EncounterVersion>,private val encodedBytes:Int) {
    constructor(space:String,source:CareSource):this(space,source,emptyList(),0)
    init { careRequire(careId.matches(space)) }
    val size get()=versions.size
    val heads get()=versions.associateBy { it.edit.record }.values.sortedByDescending { it.row.date }
    fun history(record:String)=versions.filter { it.edit.record==record }
    fun command(record:String,operation:String,action:EncounterAction,row:EncounterRow?,reason:String):EncounterEdit {
        val prior=history(record)
        return EncounterEdit(space,record,operation,prior.size,prior.lastOrNull()?.edit?.operation,action,row,reason)
    }
    fun apply(edit:EncounterEdit,now:LocalDateTime,saved:Instant):EncounterBook {
        careRequire(edit.space==space,"session.locked")
        val request=edit
        versions.firstOrNull { it.edit.operation==request.operation }?.let {
            careRequire(it.edit==request,"operation.conflict")
            return this
        }
        careRequire(careId.matches(request.record) && careId.matches(request.operation) &&
            careInstant(saved) && careDay(now.toLocalDate()))
        val creating=request.action==EncounterAction.CREATE
        careRequire(cleanEncounter(request.reason,200) && if(creating) request.reason.isEmpty() else request.reason.isNotBlank())
        careRequire((request.row!=null)==(creating || request.action==EncounterAction.EDIT))
        val prior=history(request.record)
        val last=prior.lastOrNull()
        careRequire(request.expected==prior.size && request.parent==last?.edit?.operation,"record.revisionConflict")
        careRequire(creating==(last==null) && (last?.voided==true)==(request.action==EncounterAction.RESTORE),"record.stateConflict")
        val row=request.row ?: last?.row ?: throw CareRejection("record.stateConflict")
        if(request.row!=null) {
            careRequire(row!=last?.row)
            row.validate(now.toLocalDate())
        }
        careRequire(size<1024,"storage.failed")
        val accepted=EncounterVersion(request,row,source,now,saved)
        val bytes=encodedBytes+EncounterCodec.encode(accepted).size
        careRequire(bytes<=4*1024*1024,"storage.failed")
        return EncounterBook(space,source,versions+accepted,bytes)
    }
}
private fun cleanEncounter(s:String,n:Int)=s.codePointCount(0,s.length)<=n && s.none(Char::isISOControl) &&
    s.toByteArray().toString(Charsets.UTF_8)==s

private fun EncounterRow.validate(today:LocalDate) {
    val day=try { LocalDate.parse(date) } catch(_:DateTimeException) { throw CareRejection("input.invalid") }
    careRequire(careDay(day) && day.toString()==date && day<=today)
    careRequire(hospital.isNotBlank() && reason.isNotBlank())
    careRequire(listOf(hospital,department,doctor).all { cleanEncounter(it,120) })
    careRequire(listOf(reason,diagnosis,advice,revisit,note).all {
        it.codePointCount(0,it.length)<=2000 && '\u0000' !in it && it.toByteArray().toString(Charsets.UTF_8)==it
    })
}
