package org.healthdesk.preview

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.time.LocalDate
import java.time.YearMonth
import org.healthdesk.contract.Failure

/** Activity-local presentation state. It is recreated for every lease and never saved as a bundle. */
internal class DailyState(private val gate: MemberGate) {
    private val epoch = gate.dailyEpoch
    val manual = ManualState(gate,epoch)
    var failure by mutableStateOf<Failure?>(null)
        private set
    var busy by mutableStateOf(false)
        private set
    var pendingDraftWrites by mutableIntStateOf(0)
        private set
    var draft by mutableStateOf<WeightDraft?>(null)
        private set
    var editing by mutableStateOf(false)
        private set
    var history by mutableStateOf<List<WeightVersion>?>(null)
        private set
    var confirmation by mutableStateOf<WeightChange?>(null)
        private set
    private var rows by mutableStateOf<List<WeightVersion>?>(null)
    private var displayedWindow by mutableStateOf<WeightWindow?>(null)
    var trendDays by mutableIntStateOf(7)
        private set
    var trendDay by mutableStateOf<LocalDate?>(null)
    var recordMonth by mutableStateOf(YearMonth.now())
    var calendarMonth by mutableStateOf(false)
    var quickChooser by mutableStateOf(false)

    fun selectRange(days: Int) {
        trendDays = days
        trendDay = null
    }

    fun rows(window: WeightWindow) = rows.takeIf { displayedWindow == window }
    var refresh by mutableIntStateOf(0)
        private set
    private var query = 0L
    private var detail = 0L
    private var durableDraft: WeightDraft? = null
    private var draftWriteFailed = false
    val draftReady get() = draft != null && pendingDraftWrites == 0 && draft == durableDraft

    fun loadDraft() {
        gate.readDraft(epoch) { result -> result.onSuccess { durableDraft = it; draft = it }.onFailure(::failed) }
    }

    fun loadRows(window: WeightWindow) {
        val sequence = ++query
        rows = null
        displayedWindow = window
        gate.weightRows(epoch, window.range.start, window.range.endInclusive, window.includeVoids) {
            if (sequence == query) it.onSuccess { rows = it }.onFailure(::failed)
        }
    }

    fun openDraft(record: String? = null, unit: WeightUnit = WeightUnit.kg, day: LocalDate? = null) {
        if (busy) return
        failure = null
        busy = true
        gate.beginDraft(epoch, record, unit, day) { result ->
            busy = false
            result.onSuccess {
                durableDraft = it
                draft = it
                quickChooser = false
                editing = true
            }.onFailure(::failed)
        }
    }

    fun edit(fields: WeightFields) {
        val current = draft ?: return
        if (busy || fields == current.fields) return
        val next = current.copy(version = current.version + 1, operation = newId(), fields = fields)
        draft = next
        persist(next)
    }

    fun retryDraft() {
        val current = draft ?: return
        val stored = durableDraft ?: return
        if (pendingDraftWrites != 0 || busy) return
        val next = current.copy(version = stored.version + 1, operation = newId())
        draft = next
        persist(next)
    }

    private fun persist(next: WeightDraft) {
        failure = null
        draftWriteFailed = false
        pendingDraftWrites++
        gate.persistDraft(epoch, next) { result ->
            pendingDraftWrites--
            result.onSuccess {
                durableDraft = it
                if (draft?.version == it.version) draft = it
            }.onFailure { draftWriteFailed = true; failed(it) }
        }
    }

    fun discardDraft() {
        val current = durableDraft ?: return
        if (busy || pendingDraftWrites != 0) return
        busy = true
        gate.discardDraft(epoch, current) { result ->
            busy = false
            result.onSuccess { clearDraft() }.onFailure(::failed)
        }
    }

    fun saveDraft() {
        val current = draft ?: return
        if (!draftReady || busy) return
        mutate(WeightChange(current.operation, current.record, current.parent,
            if (current.parent == null) WeightAction.ADD else WeightAction.CORRECT, current)) {
            clearDraft()
        }
    }

    fun showHistory(id: String) {
        val sequence = ++detail
        failure = null
        history = emptyList()
        gate.weightHistory(epoch, id) {
            if (detail == sequence) it.onSuccess { history = it }.onFailure(::failed)
        }
    }

    fun ask(action: WeightAction, item: WeightVersion) {
        if (!busy) {
            failure = null
            confirmation = WeightChange(newId(), item.record, item.revision, action)
        }
    }

    fun changeReason(reason: String) {
        if (!busy && reason.length <= 500) confirmation = confirmation?.copy(reason = reason, operation = newId())
    }

    fun confirm() {
        val request = confirmation ?: return
        if (!busy) mutate(request) { confirmation = null }
    }

    fun back(): Boolean {
        if(manual.back()) return true
        if (busy || pendingDraftWrites != 0 || (editing && draftWriteFailed)) return true
        when {
            confirmation != null -> confirmation = null
            editing -> editing = false
            quickChooser -> quickChooser = false
            history != null -> { ++detail; history = null }
            else -> return false
        }
        failure = null
        return true
    }

    private fun mutate(command: WeightChange, after: () -> Unit) {
        busy = true
        failure = null
        gate.changeWeight(epoch, command) { result ->
            busy = false
            result.onSuccess { saved ->
                after()
                rows = null
                refresh++
                if (history != null) showHistory(saved.record)
            }.onFailure(::failed)
        }
    }

    private fun clearDraft() {
        draft = null
        durableDraft = null
        failure = null
        draftWriteFailed = false
        editing = false
    }

    private fun failed(error: Throwable) {
        failure = (error as? LocalFailure)?.failure ?: Failure.local("storage.failed")
    }
}
