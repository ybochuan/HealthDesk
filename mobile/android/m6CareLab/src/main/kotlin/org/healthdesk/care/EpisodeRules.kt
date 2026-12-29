package org.healthdesk.care

import java.time.*

sealed interface EpisodeRow { val name:String;val note:String }
data class Course(override val name:String,val source:String,val start:String,val end:String?,override val note:String):EpisodeRow {
    fun completedDays(until:LocalDate):Long?=if(end==null || end>until.toString()) null
        else LocalDate.parse(end).toEpochDay()-LocalDate.parse(start).toEpochDay()+1
    fun contains(date:String)=date>=start && (end==null || date<=end)
}
data class Symptom(val parent:String,override val name:String,val date:String,val time:String,val zone:String,
    val offset:Int,val utc:String,val level:String,override val note:String):EpisodeRow
enum class EpisodeAction { CREATE, EDIT, VOID, RESTORE }
data class EpisodeEdit(val space:String,val record:String,val operation:String,val expected:Int,val parent:String?,
    val action:EpisodeAction,val row:EpisodeRow?,val reason:String)
data class EpisodeVersion(val edit:EpisodeEdit,val row:EpisodeRow,val source:CareSource,val accepted:LocalDateTime,val saved:Instant) {
    val voided get()=edit.action==EpisodeAction.VOID
}
class EpisodeBook private constructor(val space:String,val source:CareSource,private val versions:List<EpisodeVersion>,private val encodedBytes:Int) {
    constructor(space:String,source:CareSource):this(space,source,emptyList(),0)
    init { careRequire(careId.matches(space)) }
    val size get()=versions.size
    private val heads get()=versions.associateBy { it.edit.record }
    fun courses()=heads.values.filter { it.row is Course }.sortedByDescending { (it.row as Course).start }
    fun points(parent:String,archive:Boolean=false):List<EpisodeVersion> {
        val current=heads
        if(!archive && current[parent]?.voided!=false) return emptyList()
        return current.values.filter { (archive || !it.voided) && (it.row as? Symptom)?.parent==parent }
            .sortedWith(compareBy({ (it.row as Symptom).date },{ Instant.parse((it.row as Symptom).utc) },{ it.edit.record }))
    }
    fun summary(until:LocalDate):List<Int> {
        val active=courses().filter { !it.voided && (it.row as Course).start<=until.toString() }
        val closed=active.count { (it.row as Course).completedDays(until)!=null }
        return listOf(active.size-closed,closed,active.size)
    }
    fun history(record:String)=versions.filter { it.edit.record==record }
    fun command(record:String,operation:String,action:EpisodeAction,row:EpisodeRow?,reason:String):EpisodeEdit {
        val prior=history(record)
        return EpisodeEdit(space,record,operation,prior.size,prior.lastOrNull()?.edit?.operation,action,row,reason)
    }
    fun apply(edit:EpisodeEdit,now:LocalDateTime,saved:Instant):EpisodeBook {
        careRequire(edit.space==space,"session.locked")
        val request=edit
        versions.firstOrNull { it.edit.operation==request.operation }?.let {
            careRequire(it.edit==request,"operation.conflict")
            return this
        }
        careRequire(careId.matches(request.record) && careId.matches(request.operation) &&
            careInstant(saved) && careDay(now.toLocalDate()))
        val creating=request.action==EpisodeAction.CREATE
        careRequire(cleanEpisode(request.reason,200) && if(creating) request.reason.isEmpty() else request.reason.isNotBlank())
        careRequire((request.row!=null)==(creating || request.action==EpisodeAction.EDIT))
        val prior=history(request.record)
        val last=prior.lastOrNull()
        careRequire(request.expected==prior.size && request.parent==last?.edit?.operation,"record.revisionConflict")
        careRequire(creating==(last==null) && (last?.voided==true)==(request.action==EpisodeAction.RESTORE),"record.stateConflict")
        val row=request.row ?: last?.row ?: throw CareRejection("record.stateConflict")
        if(request.row!=null) {
            row.validateEpisode()
            careRequire(last?.row!=row && (last?.row as? Symptom)?.parent.let { old ->
                last==null || old==(row as? Symptom)?.parent
            })
            // Page entry has a local day ceiling. Replay uses the accepted day, never today's zone.
            val day=when(row) { is Course -> row.end ?: row.start; is Symptom -> row.date }
            careRequire(day<=now.toLocalDate().toString(),"episode.rangeInvalid")
        }
        when(row) {
            is Course -> careRequire(heads.values.none {
                val child=it.row as? Symptom
                child!=null && !it.voided && child.parent==request.record && !row.contains(child.date)
            },"episode.rangeInvalid")
            is Symptom -> {
                val course=heads[row.parent]?.takeUnless { it.voided }?.row as? Course
                    ?: throw CareRejection("record.stateConflict")
                careRequire(request.action==EpisodeAction.VOID || course.contains(row.date),"episode.rangeInvalid")
            }
        }
        careRequire(size<1024,"storage.failed")
        val accepted=EpisodeVersion(request,row,source,now,saved)
        val bytes=encodedBytes+EpisodeCodec.encode(accepted).size
        careRequire(bytes<=4*1024*1024,"storage.failed")
        return EpisodeBook(space,source,versions+accepted,bytes)
    }
}
private fun cleanEpisode(s:String,n:Int)=s.codePointCount(0,s.length)<=n && s.none(Char::isISOControl) &&
    s.toByteArray().toString(Charsets.UTF_8)==s

private val utcMinute=Regex("""[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:00(\.0{1,9})?Z""")
private fun validDate(value:String)=value.length==10 && runCatching {
    val parsed=LocalDate.parse(value)
    careDay(parsed) && parsed.toString()==value
}.getOrDefault(false)

internal fun EpisodeRow.validateEpisode() {
    careRequire(name.isNotBlank() && cleanEpisode(name,80) && note.codePointCount(0,note.length)<=500 &&
        '\u0000' !in note && note.toByteArray().toString(Charsets.UTF_8)==note)
    when(this) {
        is Course -> careRequire(source in setOf("self","visit") && validDate(start) &&
            (end==null || validDate(end) && end>=start),"episode.rangeInvalid")
        is Symptom -> {
            careRequire(careId.matches(parent) && level in setOf("unknown","mild","moderate","severe","gone"))
            careRequire(validDate(date) && time.length==5 && utcMinute.matches(utc))
            try {
                CareMoment(LocalDate.parse(date),LocalTime.parse(time),zone,offset,Instant.parse(utc)).checked()
            } catch(_:DateTimeException) { throw CareRejection("input.invalid") }
        }
    }
}
