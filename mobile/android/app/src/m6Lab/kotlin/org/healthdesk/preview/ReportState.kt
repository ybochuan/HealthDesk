package org.healthdesk.preview

import androidx.compose.runtime.*
import org.healthdesk.care.*
import org.healthdesk.contract.Failure

internal class ReportDraft(val index:Int,val action:ReviewAction,val initial:ReportRow) {
    val decision=action==ReviewAction.CONFIRM || action==ReviewAction.SKIP
    val operation=if(decision) null else newId()
    var reason by mutableStateOf("")
    var fields by mutableStateOf(initial)
    fun submitted()=when(action) {
        ReviewAction.SKIP -> initial
        ReviewAction.CONFIRM,ReviewAction.CORRECT -> fields
        else -> null
    }
}

internal class ReportState(private val controller:ReportController) {
    var open by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var book by mutableStateOf<ReportBook?>(null); private set
    var selected by mutableStateOf<Int?>(null); private set
    var draft by mutableStateOf<ReportDraft?>(null); private set
    var failure by mutableStateOf<Failure?>(null); private set
    private fun failed(t:Throwable) {
        failure=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
        if(failure?.definition?.code!="report.pdfInputInvalid") {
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
    fun select(index:Int) {
        val b=book ?: return
        if(!busy && draft==null && index in 0..b.candidates.size) selected=index
    }
    fun begin(action:ReviewAction) {
        val b=book ?: return
        val i=selected ?: return
        if(busy || draft!=null) return
        val h=b.head(i)
        val allowed=when {
            h==null -> action==ReviewAction.CONFIRM || (action==ReviewAction.SKIP && i<b.candidates.size)
            h.version==null -> false
            h.voided -> action==ReviewAction.RESTORE
            else -> action==ReviewAction.CORRECT || action==ReviewAction.VOID
        }
        if(allowed) draft=ReportDraft(i,action,h?.row ?: b.candidates.getOrNull(i) ?: b.manual)
    }
    fun save() {
        if(!open || busy) return
        val form=draft ?: return
        val snapshot=book ?: return
        val request=snapshot.command(form.index,form.action,form.submitted(),form.operation,form.reason)
        busy=true;failure=null
        controller.change(request) { result ->
            busy=false
            result.onSuccess { book=it;draft=null }.onFailure(::failed)
        }
    }
    fun back():Boolean {
        if(busy) return true
        failure=null
        when {
            draft!=null -> draft=null
            selected!=null -> selected=null
            else -> { book=null;open=false }
        }
        return true
    }
}
