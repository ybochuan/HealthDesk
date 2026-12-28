package org.healthdesk.preview

import androidx.compose.runtime.*
import java.time.LocalDate
import java.time.ZoneId
import org.healthdesk.contract.Failure

/** Dropped with the member epoch. No plaintext saved instance state, network or alternate capability. */
internal class SleepState(private val gate:MemberGate,private val epoch:Long) {
    var draft by mutableStateOf<SleepInput?>(null)
    var history by mutableStateOf<List<SleepVersion>?>(null)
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
    var filter by mutableStateOf<SleepKind?>(null)
    private var original:SleepVersion?=null
    private var operation=newId()
    private var record=newId()
    val open get()=draft!=null || history!=null
    fun back():Boolean {
        if(busy) return true
        if(!open) return false
        draft=null;history=null;original=null;reason="";failure=null;scrollKey++
        return true
    }
    fun start(day:LocalDate=LocalDate.now()) {
        val clock=SleepClock(day.toString(),"",ZoneId.systemDefault().id,null)
        edit(ManualAction.ADD,null,SleepInput(SleepKind.NIGHT,clock.copy(day=day.minusDays(1).toString()),clock,""))
    }
    fun edit(next:ManualAction,prior:SleepVersion?,input:SleepInput=checkNotNull(prior).input) {
        if(busy) return
        draft=input;original=prior;history=null;action=next;reason="";failure=null
        record=prior?.record ?: newId();operation=newId();scrollKey++
    }
    fun rows(from:LocalDate,to:LocalDate,deliver:(Result<List<SleepVersion>>)->Unit)=
        gate.experiment(epoch,{ m,lease ->
            if(!lease.live()) refuse("session.locked")
            m.measurements.sleep.rows(from,to)
        },deliver)
    fun inspect(row:SleepVersion) {
        if(busy) return
        busy=true;failure=null
        gate.experiment(epoch,{ m,lease ->
            if(m.spaceId!=row.change.space || !lease.live()) refuse("session.locked")
            m.measurements.sleep.history(row.record).also { if(it.isEmpty()) refuse("operation.conflict") }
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
            val cmd=SleepChange(input,m.spaceId,id,parent,next,why,op)
            lease.commit { m.measurements.sleep.change(cmd,lease::live) }
        }) { result ->
            busy=false
            result.onSuccess { version ->
                end=LocalDate.parse(version.input.end.day); revision++; back(); onDate(end)
            }.onFailure { failure=error(it) }
        }
    }
    fun error(t:Throwable)=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
}
