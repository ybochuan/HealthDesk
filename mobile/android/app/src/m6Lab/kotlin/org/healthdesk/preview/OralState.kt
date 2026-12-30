package org.healthdesk.preview

import androidx.compose.runtime.*
import org.healthdesk.care.*
import org.healthdesk.contract.Failure

internal class OralDraft(val action:OralAction,head:OralVersion?) {
    val record=head?.edit?.record ?: newId()
    val operation=newId()
    var kind by mutableStateOf(head?.row?.kind ?: OralKind.BRUSH)
        private set
    var date by mutableStateOf(head?.row?.date.orEmpty())
    var time by mutableStateOf(head?.row?.time.orEmpty())
    var seconds by mutableStateOf(head?.row?.seconds?.toString().orEmpty())
    var teeth by mutableStateOf(head?.row?.teeth?.joinToString(",").orEmpty())
    var product by mutableStateOf(head?.row?.product.orEmpty())
    var detail by mutableStateOf(head?.row?.detail.orEmpty())
    var note by mutableStateOf(head?.row?.note.orEmpty())
    var reason by mutableStateOf("")
    val editing get()=action==OralAction.CREATE || action==OralAction.EDIT
    fun selectKind(next:OralKind) {
        if(!editing) return
        kind=next
        if(!next.care) seconds=""
        if(next.clinical) product=""
    }
    fun row():OralRow? {
        if(!editing) return null
        val duration=seconds.takeIf { it.isNotEmpty() }?.let {
            require(it.all { ch -> ch in '0'..'9' })
            it.toInt()
        }
        val selected=if(teeth.isEmpty()) emptyList() else teeth.split(',').map {
            val code=it.trim()
            require(code.length==2 && code.all { ch -> ch in '0'..'9' })
            code.toInt()
        }
        return OralRow(kind,date,time,duration,selected,product,detail,note)
    }
}

/** Scoped to ManualState's member epoch. No saved state, background reads or automatic retry. */
internal class OralState(private val controller:OralController) {
    var open by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var book by mutableStateOf<OralBook?>(null); private set
    var selected by mutableStateOf<String?>(null); private set
    var draft by mutableStateOf<OralDraft?>(null); private set
    var failure by mutableStateOf<Failure?>(null); private set
    private fun failed(t:Throwable) {
        failure=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
        if(failure?.definition?.code!="input.invalid") {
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
    fun begin(action:OralAction) {
        if(busy || draft!=null) return
        val head=selected?.let { book?.history(it)?.lastOrNull() }
        if((head==null)!=(action==OralAction.CREATE)) return
        draft=OralDraft(action,head)
    }
    fun save() {
        if(!open || busy) return
        val form=draft ?: return
        val snapshot=book ?: return
        val row=try { form.row() } catch(_:IllegalArgumentException) {
            failure=Failure.local("input.invalid");return
        }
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
            selected!=null -> selected=null
            else -> { book=null;open=false }
        }
        return true
    }
}
