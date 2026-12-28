package org.healthdesk.preview

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import java.time.LocalDate
import org.healthdesk.care.*
import org.healthdesk.contract.Failure
import org.healthdesk.preview.design.*

/** Scoped to DailyState's current epoch. Never saved in a Bundle or read from a background task. */
internal class FollowPanelState(private val controller:CareController) {
    var open by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var view by mutableStateOf<FollowWorkspace?>(null); private set
    var selected by mutableStateOf<String?>(null); private set
    var action by mutableStateOf<CareAction?>(null); private set
    var date by mutableStateOf("")
    var reason by mutableStateOf("")
    var failure by mutableStateOf<Failure?>(null); private set
    private var operation=""
    private var record=""
    private var ticket=0L
    private fun clearForm() { action=null;date="";reason="";record="";operation="" }
    fun show() {
        if(open) return
        open=true;reload()
    }
    fun reload() {
        if(!open || busy) return
        val token=++ticket
        busy=true;clearForm();view=null;failure=null
        controller.followPlans { result ->
            if(open && token==ticket) {
                busy=false
                result.onSuccess { view=it }.onFailure(::failed)
            }
        }
    }
    fun select(record:String) { if(!busy) { selected=record;failure=null } }
    fun begin(next:CareAction) {
        if(busy || view==null) return
        val row=selected?.let { view?.history(it)?.firstOrNull() }
        if(next!=CareAction.ADD && row==null) return
        action=next;record=if(next==CareAction.ADD) newId() else checkNotNull(row).edit.record
        operation=newId();reason="";failure=null
        date=when(next) {
            CareAction.ADD -> LocalDate.now().toString()
            CareAction.POSTPONE -> (checkNotNull(row).value as FollowPlan).due.toString()
            else -> ""
        }
    }
    fun save() {
        val captured=view ?: return
        val intent=action ?: return
        if(!open || busy) return
        val edit=try { if(intent==CareAction.ADD) captured.create(record,operation,date,reason)
            else captured.revise(record,operation,intent,date,reason) }
            catch(e:CareRejection) { failure=Failure.local(e.code);return }
        val token=++ticket
        busy=true;failure=null
        controller.change(edit) { result ->
            if(open && token==ticket) {
                busy=false
                result.onSuccess { selected=it.edit.record;reload() }.onFailure {
                    failed(it)
                    // For stale/unknown commits force a fresh read; never silently resubmit a user's intention.
                    if(failure?.definition?.code !in setOf("input.invalid","record.stateConflict")) { clearForm();view=null }
                }
            }
        }
    }
    fun back():Boolean {
        if(!open) return false
        if(busy) return true
        failure=null
        when {
            action!=null -> clearForm()
            selected!=null && view!=null -> selected=null
            else -> { ++ticket;open=false;view=null;selected=null;clearForm() }
        }
        return true
    }
    private fun failed(t:Throwable) { failure=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed") }
}

@Composable private fun followStatus(v:FollowStatus)=stringResource(when(v) {
    FollowStatus.OPEN -> R.string.m6_follow_open
    FollowStatus.DISMISSED -> R.string.m6_follow_ignored
    FollowStatus.FINISHED -> R.string.m6_follow_finished
})
@Composable private fun actionName(v:CareAction)=stringResource(when(v) {
    CareAction.ADD -> R.string.m6_follow_add
    CareAction.POSTPONE -> R.string.m6_follow_postpone
    CareAction.DISMISS -> R.string.m6_follow_dismiss
    CareAction.RESTORE -> R.string.m6_follow_restore
    else -> R.string.m6_follow_finished
})

@Composable internal fun FollowPanel(s:FollowPanelState) {
    Text(stringResource(R.string.m6_follow_title),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.m6_follow_scope))
    ErrorText(s.failure)
    val view=s.view
    val history=s.selected?.let { view?.history(it) }.orEmpty()
    val head=history.firstOrNull()
    val current=head?.value as? FollowPlan
    val active=s.action
    when {
        active!=null -> {
            Text(actionName(active),style=MaterialTheme.typography.titleMedium)
            if(active==CareAction.ADD || active==CareAction.POSTPONE)
                LocalField(s.date,stringResource(R.string.m6_follow_date),10,!s.busy) { s.date=it }
            LocalField(s.reason,stringResource(if(active==CareAction.ADD) R.string.m6_follow_reason else R.string.m6_follow_change_reason),200,!s.busy) { s.reason=it }
            HdButton(stringResource(R.string.local_save),!s.busy && s.reason.isNotBlank()) { s.save() }
        }
        view==null -> {
            if(s.busy) Text(stringResource(R.string.local_loading))
            else HdButton(stringResource(R.string.m6_follow_reload)) { s.reload() }
        }
        current!=null -> {
            Text(current.reason,style=MaterialTheme.typography.titleMedium)
            Text(current.due.toString()+" · "+followStatus(current.status))
            if(current.status==FollowStatus.OPEN) {
                HdButton(actionName(CareAction.POSTPONE),!s.busy) { s.begin(CareAction.POSTPONE) }
                HdButton(actionName(CareAction.DISMISS),!s.busy) { s.begin(CareAction.DISMISS) }
            } else HdButton(actionName(CareAction.RESTORE),!s.busy) { s.begin(CareAction.RESTORE) }
            Text(stringResource(R.string.m6_history),style=MaterialTheme.typography.titleMedium)
            var count by remember(view,s.selected) { mutableIntStateOf(8) }
            history.take(count).forEach { row -> HdCard {
                val fact=row.value as FollowPlan
                Text(actionName(row.edit.action)+" · "+followStatus(fact.status))
                Text(fact.due.toString()+" · "+fact.reason)
                if(row.edit.reason.isNotEmpty()) Text(row.edit.reason)
                Text(stringResource(if(row.source==CareSource.SELF_MANUAL) R.string.weight_self else R.string.weight_care))
                Text(row.saved.toString())
            } }
            if(count<history.size) HdButton(stringResource(R.string.m6_follow_more)) { count+=8 }
        }
        else -> {
            HdButton(actionName(CareAction.ADD),!s.busy) { s.begin(CareAction.ADD) }
            val plans=remember(view) { view.plans }
            var count by remember(view) { mutableIntStateOf(8) }
            if(plans.isEmpty()) HdEmpty(stringResource(R.string.no_record))
            plans.take(count).forEach { row -> val f=row.value as FollowPlan
                HdButton(f.due.toString()+" · "+f.reason+" · "+followStatus(f.status),!s.busy) { s.select(row.edit.record) }
            }
            if(count<plans.size) HdButton(stringResource(R.string.m6_follow_more)) { count+=8 }
        }
    }
    TextButton({ s.back() },enabled=!s.busy) { Text(stringResource(if(active==null) R.string.local_back else R.string.local_cancel)) }
}
