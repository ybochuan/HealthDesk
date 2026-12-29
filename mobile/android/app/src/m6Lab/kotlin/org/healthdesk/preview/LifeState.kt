package org.healthdesk.preview

import androidx.compose.runtime.*
import org.healthdesk.care.*
import org.healthdesk.contract.Failure

internal class LifeDraft(val action:LifeAction,val target:String,template:LifeTemplate?,reading:LifeReading?) {
    val operation=newId()
    val water=template?.water ?: false
    var kind by mutableStateOf(template?.kind ?: LifeKind.QUANTITY)
    var name by mutableStateOf(template?.name.orEmpty())
    var unit by mutableStateOf(template?.unit.orEmpty())
    var enabled by mutableStateOf(template?.enabled ?: true)
    var date by mutableStateOf(reading?.date.orEmpty())
    var time by mutableStateOf(reading?.time.orEmpty())
    var unknown by mutableStateOf(reading!=null && reading.value==null)
    var value by mutableStateOf(reading?.value.orEmpty())
    var note by mutableStateOf(reading?.note.orEmpty())
    var reason by mutableStateOf("")
    val templateMode get()=action==LifeAction.DEFINE || action==LifeAction.CONFIGURE
    val readingMode get()=action==LifeAction.ADD || action==LifeAction.EDIT
    fun change(book:LifeBook)=book.command(operation,action,target,
        if(templateMode) LifeTemplate(name.trim(),kind,if(kind==LifeKind.QUANTITY) unit.trim() else "",enabled,water) else null,
        if(readingMode) LifeReading(date,time,if(unknown) null else value,note) else null,reason.trim())
}

/** Epoch-local, explicit saves only. On an uncertain commit or stale snapshot require a fresh read. */
internal class LifeState(private val controller:LifeController) {
    var open by mutableStateOf(false); private set
    var busy by mutableStateOf(false); private set
    var book by mutableStateOf<LifeBook?>(null); private set
    var metric by mutableStateOf<String?>(null); private set
    var entry by mutableStateOf<String?>(null); private set
    var draft by mutableStateOf<LifeDraft?>(null); private set
    var failure by mutableStateOf<Failure?>(null); private set
    private fun clear() {
        book=null;metric=null;entry=null;draft=null
    }
    private fun failed(t:Throwable) {
        failure=(t as? LocalFailure)?.failure ?: Failure.local("storage.failed")
        if(failure?.definition?.code!="input.invalid") clear()
    }
    fun show() {
        if(busy) return
        clear();open=true;busy=true;failure=null
        controller.read { result ->
            busy=false
            result.onSuccess { book=it }.onFailure(::failed)
        }
    }
    fun selectMetric(id:String) { if(!busy && draft==null) { metric=id;entry=null } }
    fun selectEntry(id:String) { if(!busy && draft==null) entry=id }
    fun begin(action:LifeAction,waterName:String?=null) {
        if(busy || draft!=null) return
        val b=book ?: return
        if(action==LifeAction.DEFINE) {
            val preset=waterName?.let { LifeTemplate(it,LifeKind.QUANTITY,"mL",true,true) }
            draft=LifeDraft(action,"",preset,null)
            return
        }
        val id=metric ?: return
        val template=b.templates[id] ?: return
        val target=if(action==LifeAction.CONFIGURE || action==LifeAction.ADD) id else entry ?: return
        draft=LifeDraft(action,target,template,b.entries[target]?.reading)
    }
    fun save() {
        if(!open || busy) return
        val change=draft?.change(book ?: return) ?: return
        busy=true;failure=null
        controller.change(change) { result ->
            busy=false
            result.onSuccess {
                book=it;draft=null
                if(change.action==LifeAction.DEFINE) metric=change.operation
                if(change.action==LifeAction.ADD) entry=change.operation+"-0"
            }.onFailure(::failed)
        }
    }
    fun back():Boolean {
        if(busy) return true
        failure=null
        when {
            draft!=null -> draft=null
            entry!=null -> entry=null
            metric!=null -> metric=null
            else -> { clear();open=false }
        }
        return true
    }
}
