package org.healthdesk.preview

import androidx.compose.runtime.*
import java.time.LocalDate
import java.time.ZonedDateTime
import org.healthdesk.contract.Failure

/** Session-local presentation state, dropped on member or lease change. */
internal class MotionState(private val gate:MemberGate,private val epoch:Long) {
    var draft by mutableStateOf<MotionInput?>(null)
    var history by mutableStateOf<List<MotionVersion>?>(null)
        private set
    var busy by mutableStateOf(false)
        private set
    var failure by mutableStateOf<Failure?>(null)
        private set
    var reason by mutableStateOf("")
    var action by mutableStateOf(ManualAction.ADD)
        private set
    var revision by mutableIntStateOf(0)
        private set
    var scrollKey by mutableIntStateOf(0)
        private set
    var end by mutableStateOf(LocalDate.now())
    var range by mutableIntStateOf(7)
    var month by mutableStateOf(false)
    private var original:MotionVersion?=null
    private var operation=newId()
    private var record=newId()
    val confirming get()=original
    val open get()=draft!=null || history!=null
    fun back():Boolean {
        if(busy) return true
        if(!open) return false
        draft=null;history=null;original=null;reason="";failure=null;scrollKey++
        return true
    }
    fun start(card:CardId,date:LocalDate?=null) {
        val now=ZonedDateTime.now()
        val day=date ?: now.toLocalDate()
        val clock=SleepClock(day.toString(),"",now.zone.id,null)
        val input=when(card) {
            CardId.bodySize -> Dimensions(clock.copy(time=now.toLocalTime().withSecond(0).withNano(0).toString(),
                offset=if(day==now.toLocalDate()) now.offset.totalSeconds/60 else null))
            CardId.activity -> Workout(clock,clock)
            else -> return
        }
        edit(ManualAction.ADD,null,input)
    }
    fun edit(next:ManualAction,prior:MotionVersion?,input:MotionInput=checkNotNull(prior).input) {
        if(busy) return
        draft=input;original=prior;history=null;action=next;reason="";failure=null
        record=prior?.record ?: newId();operation=newId();scrollKey++
    }
    fun dailyWeight(date:LocalDate,deliver:(Result<WeightVersion?>)->Unit) =
        gate.weightRows(epoch,date,date,false) { result ->
            deliver(result.map { weightDays(date..date,it).single().readings.firstOrNull() })
        }
    fun rows(card:CardId,from:LocalDate,to:LocalDate,deliver:(Result<List<MotionVersion>>)->Unit)=
        gate.experiment(epoch,{ m,lease ->
            if(!lease.live()) refuse("session.locked")
            m.measurements.motion.rows(card,from,to)
        },deliver)
    fun inspect(row:MotionVersion) {
        if(busy) return
        busy=true;failure=null
        gate.experiment(epoch,{ m,lease ->
            if(m.spaceId!=row.change.space || !lease.live()) refuse("session.locked")
            m.measurements.motion.history(row.record).also { if(it.isEmpty()) refuse("record.revisionConflict") }
        }) { result ->
            busy=false
            result.onSuccess { history=it;scrollKey++ }.onFailure { failure=error(it) }
        }
    }
    fun save(onDate:(LocalDate)->Unit) {
        if(busy) return
        val input=draft ?: return
        val parent=original?.change?.operation
        val priorSpace=original?.change?.space
        val id=record;val op=operation;val next=action;val why=reason
        busy=true;failure=null
        gate.experiment(epoch,{ m,lease ->
            if(priorSpace!=null && priorSpace!=m.spaceId) refuse("session.locked")
            val cmd=MotionChange(input,m.spaceId,id,parent,next,why,op)
            lease.commit { m.measurements.motion.change(cmd,lease::live) }
        }) { result ->
            busy=false
            result.onSuccess { version ->
                end=version.parts.first().date;revision++;back();onDate(end)
            }.onFailure { failure=error(it) }
        }
    }
    fun error(t:Throwable)=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
}
