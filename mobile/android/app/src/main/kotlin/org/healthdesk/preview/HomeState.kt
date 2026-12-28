package org.healthdesk.preview

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import org.healthdesk.contract.Failure

internal class HomeState(private val gate: MemberGate) {
    private val epoch = gate.dailyEpoch
    var layout by mutableStateOf<HomeLayout?>(null)
        private set
    var draft by mutableStateOf<HomeDraft?>(null)
        private set
    var busy by mutableStateOf(false)
        private set
    var pending by mutableIntStateOf(0)
        private set
    var editing by mutableStateOf(false)
        private set
    var defaultPreview by mutableStateOf<List<CardItem>?>(null)
        private set
    var exitPrompt by mutableStateOf(false)
        private set
    var failure by mutableStateOf<Failure?>(null)
        private set
    var appearance by mutableStateOf(false)
    private var durable: HomeDraft? = null
    val ready get() = !busy && pending == 0 && draft != null && draft == durable

    fun load() = gate.readHome(epoch) { it.onSuccess(::accept).onFailure(::failed) }

    fun open() {
        if (busy) return
        busy = true
        failure = null
        gate.beginHome(epoch) { result ->
            busy = false
            result.onSuccess {
                durable = it
                draft = it
                editing = true
            }.onFailure(::failed)
        }
    }

    fun edit(items: List<CardItem>) {
        val current = draft ?: return
        if (busy || current.items == items) return
        persist(current.copy(version = current.version + 1, operation = newId(), items = items))
    }

    fun retry() {
        val current = draft ?: return
        val stored = durable ?: return
        if (busy || pending != 0) return
        persist(current.copy(version = stored.version + 1, operation = newId()))
    }

    private fun persist(next: HomeDraft) {
        draft = next
        pending++
        failure = null
        gate.editHome(epoch, next) { result ->
            pending--
            result.onSuccess {
                durable = it
                if (draft?.version == it.version) draft = it
            }.onFailure(::failed)
        }
    }

    fun previewDefaults() {
        draft?.let { defaultPreview = deliveredCards.defaultPreview(it.items) }
    }

    fun closePreview() { defaultPreview = null }

    fun applyDefaults() {
        defaultPreview?.let(::edit)
        closePreview()
    }

    fun save() {
        val current = draft ?: return
        if (!ready) return
        busy = true
        failure = null
        gate.saveHome(epoch, current) { result ->
            busy = false
            result.onSuccess { accept(it); closeEditor() }.onFailure(::failed)
        }
    }

    fun discard() {
        val current = durable ?: return
        if (busy || pending != 0) return
        busy = true
        failure = null
        gate.discardHome(epoch, current) { result ->
            busy = false
            result.onSuccess { accept(it); closeEditor() }.onFailure(::failed)
        }
    }

    fun reloadForReview() {
        if (busy || pending != 0) return
        busy = true
        failure = null
        gate.readHome(epoch) {
            busy = false
            it.onSuccess { current ->
                accept(current)
                if (draft == null) open() else exitPrompt = true
            }.onFailure(::failed)
        }
    }

    fun back(): Boolean {
        if (!editing) {
            if (!appearance) return false
            appearance = false
            return true
        }
        if (!busy && pending == 0) {
            when {
                defaultPreview != null -> closePreview()
                exitPrompt -> exitPrompt = false
                else -> exitPrompt = true
            }
        }
        return true
    }

    fun keep() {
        if (ready) closeEditor()
    }

    private fun closeEditor() {
        editing = false
        exitPrompt = false
        defaultPreview = null
    }

    private fun accept(next: HomePreferences) {
        layout = next.layout
        draft = next.draft
        durable = next.draft
    }

    private fun failed(error: Throwable) {
        failure = (error as? LocalFailure)?.failure ?: Failure.local("storage.failed")
    }
}
