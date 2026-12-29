package org.healthdesk.preview

import androidx.compose.runtime.*
import java.time.*
import org.healthdesk.care.*
import org.healthdesk.contract.Failure

internal class MedicationDraft(val action:CareAction,val plan:Boolean,head:CareVersion?) {
    val record=head?.edit?.record ?: newId()
    val operation=newId()
    private val rule=head?.value as? DosePlan
    private val fact=head?.value as? MedicationFact
    var name by mutableStateOf(rule?.name ?: fact?.name.orEmpty())
    var day by mutableStateOf((rule?.start ?: fact?.moment?.day ?: LocalDate.now()).toString())
    var time by mutableStateOf((rule?.time ?: fact?.moment?.clock)?.toString().orEmpty())
    var end by mutableStateOf((rule?.end ?: fact?.end)?.toString().orEmpty())
    var enabled by mutableStateOf(rule?.enabled ?: false)
    var zone by mutableStateOf(fact?.moment?.zone ?: if(fact==null) ZoneId.systemDefault().id else "")
    var offset by mutableStateOf(fact?.moment?.offsetMinutes?.let {
        ZoneOffset.ofTotalSeconds(it*60).id.replace("Z","+00:00")
    }.orEmpty())
    var dose by mutableStateOf(fact?.dose.orEmpty())
    var adherence by mutableStateOf(fact?.adherence ?: Adherence.UNKNOWN)
    var reason by mutableStateOf("")
    val editing get()=action==CareAction.ADD || action==CareAction.EDIT

    fun value():CareValue? {
        if(!editing) return null
        val date=LocalDate.parse(day)
        val clock=LocalTime.parse(time)
        if(clock.toString()!=time || time.length!=5) throw CareRejection("input.invalid")
        if(plan) return DosePlan(name,clock,date,end.takeIf { it.isNotEmpty() }?.let(LocalDate::parse),enabled)
        val moment=medicationMoment(date,clock,zone,offset)
        return fact?.copy(name=name,moment=moment,dose=dose,adherence=adherence)
            ?: MedicationFact(MedicineKind.MEDICATION,name,moment,dose,"",null,null,adherence,"","",emptyList())
    }
}

/** Owned by the current member epoch. Never persist draft fields or retry an uncertain commit. */
internal class MedicationState(private val controller:CareController) {
    var open by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var view by mutableStateOf<MedicationWorkspace?>(null); private set
    var failure by mutableStateOf<Failure?>(null); private set
    var selected by mutableStateOf<String?>(null); private set
    var draft by mutableStateOf<MedicationDraft?>(null); private set
    private fun fail(t:Throwable) {
        failure=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
    }
    fun show() {
        if(busy) return
        open=true;busy=true;failure=null;view=null;draft=null
        controller.medications { result ->
            busy=false
            result.onSuccess { view=it }.onFailure(::fail)
        }
    }
    fun select(id:String) { if(!busy) selected=id }
    fun begin(action:CareAction,plan:Boolean) {
        if(busy || draft!=null) return
        val head=selected?.let { view?.history(it)?.firstOrNull() }
        if((head==null)!=(action==CareAction.ADD)) return
        draft=MedicationDraft(action,plan,head)
    }
    fun save() {
        if(!open || busy) return
        val form=draft ?: return
        val captured=view ?: return
        val request=try {
            captured.command(form.record,form.operation,form.action,form.value(),form.reason)
        } catch(_:DateTimeException) { failure=Failure.local("input.invalid");return }
          catch(e:CareRejection) { failure=Failure.local(e.code);return }
        busy=true;failure=null
        controller.change(request) { result ->
            busy=false
            result.onSuccess { selected=it.edit.record;show() }.onFailure {
                fail(it)
                if(failure?.definition?.code !in setOf("input.invalid","medication.rangeInvalid")) {
                    draft=null;view=null;selected=null
                }
            }
        }
    }
    fun back():Boolean {
        if(busy) return true
        failure=null
        when {
            draft!=null -> draft=null
            selected!=null && view!=null -> selected=null
            else -> { open=false;selected=null;view=null }
        }
        return true
    }
}
