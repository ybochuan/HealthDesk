package org.healthdesk.preview

import androidx.compose.runtime.*
import java.time.*
import org.healthdesk.care.*
import org.healthdesk.contract.Failure

internal class EpisodeDraft(val action:EpisodeAction,val record:String,initial:EpisodeRow) {
    val operation=newId()
    val point=initial as? Symptom
    val editing=action==EpisodeAction.CREATE || action==EpisodeAction.EDIT
    var name by mutableStateOf(initial.name)
    var note by mutableStateOf(initial.note)
    var reason by mutableStateOf("")
    var source by mutableStateOf((initial as? Course)?.source.orEmpty())
    var start by mutableStateOf((initial as? Course)?.start ?: point?.date.orEmpty())
        private set
    var end by mutableStateOf((initial as? Course)?.end.orEmpty())
    var time by mutableStateOf(point?.time.orEmpty())
        private set
    var zone by mutableStateOf(point?.zone.orEmpty())
        private set
    var level by mutableStateOf(point?.level.orEmpty())
    var offset by mutableStateOf(if(action==EpisodeAction.EDIT) point?.offset else null)
        private set

    fun clock(day:String=start,minute:String=time,region:String=zone) {
        start=day;time=minute;zone=region;offset=null
    }
    fun choices():List<Int> = try {
        val local=LocalDateTime.parse(start+"T"+time)
        if(time.length!=5 || zone !in ZoneId.getAvailableZoneIds()) emptyList()
        else ZoneId.of(zone).rules.getValidOffsets(local).filter { it.totalSeconds%60==0 }.map { it.totalSeconds/60 }
    } catch(_:DateTimeException) { emptyList() }
    fun choose(minutes:Int) { if(minutes in choices()) offset=minutes }
    fun row():EpisodeRow? {
        if(!editing) return null
        val original=point ?: return Course(name,source,start,end.ifEmpty { null },note)
        val options=choices()
        val minutes=options.singleOrNull() ?: offset?.takeIf { it in options } ?: return null
        val utc=if(action==EpisodeAction.EDIT && original.date==start && original.time==time &&
            original.zone==zone && original.offset==minutes) original.utc
            else LocalDateTime.parse(start+"T"+time).toInstant(ZoneOffset.ofTotalSeconds(minutes*60)).toString()
        return Symptom(original.parent,name,start,time,zone,minutes,utc,level,note)
    }
}
internal class EpisodeState(private val controller:EpisodeController) {
    var open by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var book by mutableStateOf<EpisodeBook?>(null); private set
    var selected by mutableStateOf<String?>(null); private set
    var draft by mutableStateOf<EpisodeDraft?>(null); private set
    var failure by mutableStateOf<Failure?>(null); private set
    private fun failed(t:Throwable) {
        failure=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
        if(failure?.definition?.code !in setOf("input.invalid","episode.rangeInvalid")) {
            draft=null;book=null;selected=null
        }
    }
    fun show() {
        if(busy) return
        open=true;busy=true;failure=null
        controller.read { result ->
            busy=false
            result.onSuccess { book=it }.onFailure(::failed)
        }
    }
    fun select(record:String) { if(!busy) selected=record }
    fun begin(action:EpisodeAction) {
        val current=book ?: return
        if(busy || draft!=null) return
        val head=selected?.let { current.history(it).lastOrNull() }
        if(action!=EpisodeAction.CREATE) {
            if(head!=null) draft=EpisodeDraft(action,head.edit.record,head.row)
            return
        }
        val now=ZonedDateTime.now()
        val today=now.toLocalDate().toString()
        val row=when {
            head==null -> Course("","",today,null,"")
            head.voided || head.row !is Course -> return
            else -> Symptom(head.edit.record,"",(head.row as Course).end ?: today,"",now.zone.id,0,"","unknown","")
        }
        draft=EpisodeDraft(action,newId(),row)
    }
    fun save() {
        if(!open || busy) return
        val form=draft ?: return
        val snapshot=book ?: return
        val row=form.row()
        if(form.editing && row==null) { failure=Failure.local("input.invalid");return }
        val request=snapshot.command(form.record,form.operation,form.action,row,form.reason.trim())
        busy=true;failure=null
        controller.change(request) { result ->
            busy=false
            result.onSuccess { book=it;selected=request.record;draft=null }.onFailure(::failed)
        }
    }
    fun back():Boolean {
        if(busy) return true
        failure=null
        when {
            draft!=null -> draft=null
            selected!=null -> selected=(book?.history(selected.orEmpty())?.lastOrNull()?.row as? Symptom)?.parent
            else -> { book=null;open=false }
        }
        return true
    }
}
