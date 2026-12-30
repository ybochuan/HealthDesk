package org.healthdesk.preview

import androidx.compose.runtime.*
import java.time.LocalDate
import java.time.ZonedDateTime
import org.healthdesk.contract.Failure

internal val measurementCards=Metric.entries.map { CardId.valueOf(it.name) }.toSet()+CardId.sleep+motionCards

internal class ManualState(private val gate:MemberGate,private val epoch:Long) {
    val sleep=SleepState(gate,epoch)
    val motion=MotionState(gate,epoch)
    val care=CareController(gate,epoch) // This candidate is session-local; no data is read until a user action.
    val follow=FollowPanelState(care)
    val medication=MedicationState(care)
    val cycles=CycleState(CycleController(gate,epoch))
    val oral=OralState(OralController(gate,epoch))
    val life=LifeState(LifeController(gate,epoch))
    val meals=MealState(MealController(gate,epoch))
    val episodes=EpisodeState(EpisodeController(gate,epoch))
    val reports=ReportState(ReportController(gate,epoch))
    val encounters=EncounterState(EncounterController(gate,epoch))
    var selected by mutableStateOf<CardId?>(null)
    val ready get()=!busy && !sleep.busy && !motion.busy && !follow.busy && !medication.busy && !cycles.busy && !oral.busy && !life.busy && !meals.busy && !episodes.busy && !reports.busy && !encounters.busy
    var metric by mutableStateOf<Metric?>(null)
    var end by mutableStateOf(LocalDate.now())
    var days by mutableIntStateOf(7)
    var month by mutableStateOf(false)
    val scenes=mutableStateMapOf<Metric,String>()
    fun scene(kind:Metric)=scenes[kind] ?: if(kind==Metric.pulse) "" else "unknown"
    val slot=checkNotNull(gate.active)
    var draft by mutableStateOf<ManualInput?>(null)
    var history by mutableStateOf<List<ManualVersion>?>(null)
        private set
    var reason by mutableStateOf("")
    var action by mutableStateOf(ManualAction.ADD)
        private set
    var busy by mutableStateOf(false)
        private set
    var failure by mutableStateOf<Failure?>(null)
        private set
    var refresh by mutableIntStateOf(0)
        private set
    private var measureScrollKey by mutableIntStateOf(0)
    val scrollKey get()=measureScrollKey+sleep.scrollKey+motion.scrollKey
    val open get()=draft!=null || history!=null || sleep.open || motion.open || follow.open || medication.open || cycles.open || oral.open || life.open || meals.open || episodes.open || reports.open || encounters.open
    private var ticket=0
    private var original:ManualVersion?=null
    private var operation=newId()
    private var record=newId()
    fun back():Boolean {
        if(meals.open) return meals.back()
        if(episodes.open) return episodes.back()
        if(reports.open) return reports.back()
        if(encounters.open) return encounters.back()
        if(life.open) return life.back()
        if(oral.open) return oral.back()
        if(cycles.open) return cycles.back()
        if(medication.open) return medication.back()
        if(follow.open) return follow.back()
        if(motion.open || motion.busy) return motion.back()
        if(sleep.open || sleep.busy) return sleep.back()
        if(busy) return true
        ticket++
        if(!open) return false
        draft=null;history=null;original=null;reason="";failure=null
        return true
    }
    fun start(kind:Metric,day:LocalDate?=null,repeatScene:String?=null) {
        if(busy) return
        val now=ZonedDateTime.now()
        val date=day ?: now.toLocalDate()
        edit(ManualAction.ADD,null,ManualInput(kind,"","",repeatScene ?: if(kind==Metric.pulse) "" else "unknown","",date.toString(),
            now.toLocalTime().withSecond(0).withNano(0).toString(),now.zone.id,
            if(date==now.toLocalDate()) now.offset.totalSeconds/60 else null))
    }
    fun edit(next:ManualAction,prior:ManualVersion?,fields:ManualInput=checkNotNull(prior).input) {
        if(busy) return
        operation=newId();record=prior?.record ?: newId()
        action=next;original=prior;draft=fields;history=null;reason="";failure=null;measureScrollKey++
    }
    fun load(kind:Metric,from:LocalDate,to:LocalDate,deliver:(Result<List<ManualVersion>>)->Unit) =
        gate.experiment(epoch,{ member,lease ->
            if(!lease.live()) refuse("session.locked")
            member.measurements.rows(kind,from,to)
        },deliver)

    fun inspect(version:ManualVersion) {
        if(busy) return
        val key=++ticket
        busy=true;failure=null
        gate.experiment(epoch,{ member,lease ->
            if(!lease.live()) refuse("session.locked")
            member.measurements.history(version.record).also { if(it.isEmpty()) refuse("operation.conflict") }
        }) { result ->
            if(key==ticket) {
                busy=false
                result.onSuccess { history=it;measureScrollKey++ }.onFailure(::failed)
            }
        }
    }
    fun save(again:Boolean=false,onDate:(LocalDate)->Unit) {
        val fields=draft ?: return
        if(busy) return
        val parent=original?.change?.operation
        val op=operation
        val id=record
        val requestAction=action
        val why=reason
        busy=true;failure=null
        gate.experiment(epoch,{ member,lease ->
            val cmd=ManualChange(fields,member.spaceId,id,parent,requestAction,why,op)
            lease.commit { member.measurements.change(cmd,lease::live) }
        }) { result ->
            busy=false
            result.onSuccess {
                scenes[fields.kind]=fields.scene
                end=LocalDate.parse(fields.day)
                refresh++
                back()
                onDate(end)
                if(again) start(fields.kind,end,fields.scene)
            }.onFailure(::failed)
        }
    }
    fun error(t:Throwable)=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
    private fun failed(t:Throwable) { failure=error(t) }
}
