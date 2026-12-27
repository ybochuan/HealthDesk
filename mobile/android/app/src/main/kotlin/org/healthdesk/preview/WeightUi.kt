@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)

package org.healthdesk.preview

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import java.text.DateFormat
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.ZoneId
import java.util.Date
import org.healthdesk.preview.design.HdButton
import org.healthdesk.preview.design.HdCard
import org.healthdesk.preview.design.HdError
import org.healthdesk.preview.design.HdStatus

@Composable
internal fun DailyError(state: DailyState) {
    state.failure?.let {
        HdError(it.text(LocalConfiguration.current.locales[0].language == "zh"))
    }
}

@Composable
internal fun WeightEditor(state: DailyState) {
    val draft = state.draft ?: return
    val fields = draft.fields
    var discard by remember(draft.id) { mutableStateOf(false) }
    val busy = state.busy
    Text(stringResource(if (draft.parent == null) R.string.weight_quick else R.string.weight_correct),
        Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge)
    if (discard) {
        HdStatus(stringResource(R.string.weight_discard_prompt))
        HdButton(stringResource(R.string.weight_discard), !busy && state.pendingDraftWrites == 0, state::discardDraft)
        TextButton({ discard = false }, Modifier.heightIn(min = 48.dp)) { Text(stringResource(R.string.local_cancel)) }
        return
    }
    LocalField(fields.value, stringResource(R.string.weight_value), 16, !busy, KeyboardType.Decimal) {
        state.edit(fields.copy(value = it))
    }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        WeightUnit.entries.forEach { unit ->
            FilterOption(unit.name, unit == fields.unit, !busy) { state.edit(fields.copy(unit = unit)) }
        }
    }
    LocalField(fields.day, stringResource(R.string.weight_date), 10, !busy) {
        state.edit(fields.copy(day = it, offsetMinutes = null))
    }
    LocalField(fields.time, stringResource(R.string.weight_time), 5, !busy) {
        state.edit(fields.copy(time = it, offsetMinutes = null))
    }
    Text(stringResource(R.string.weight_zone, fields.zone))
    val offsets = remember(fields.day, fields.time, fields.zone) {
        runCatching {
            ZoneId.of(fields.zone).rules.getValidOffsets(LocalDateTime.parse(fields.day + "T" + fields.time))
        }.getOrDefault(emptyList())
    }
    if (offsets.size > 1) {
        Text(stringResource(R.string.weight_overlap))
        offsets.forEach { offset ->
            val minutes = offset.totalSeconds / 60
            FilterOption(offset.id, fields.offsetMinutes == minutes, !busy) {
                state.edit(fields.copy(offsetMinutes = minutes))
            }
        }
    }
    if (draft.parent != null)
        LocalField(fields.reason, stringResource(R.string.weight_reason), 500, !busy) {
            state.edit(fields.copy(reason = it))
        }
    when {
        state.pendingDraftWrites > 0 -> HdStatus(stringResource(R.string.weight_draft_pending))
        !state.draftReady -> HdButton(stringResource(R.string.weight_retry_draft), !busy, state::retryDraft)
        else -> HdStatus(stringResource(R.string.weight_draft_at,
            DateFormat.getDateTimeInstance().format(Date(draft.updatedAt))))
    }
    HdButton(stringResource(R.string.local_save), state.draftReady && !busy, state::saveDraft)
    TextButton({ state.back() }, Modifier.heightIn(min = 48.dp), enabled = state.draftReady && !busy) {
        Text(stringResource(R.string.weight_keep_draft))
    }
    TextButton({ discard = true }, Modifier.heightIn(min = 48.dp), enabled = !busy) {
        Text(stringResource(R.string.weight_discard))
    }
}

@Composable
internal fun WeightHistory(state: DailyState, history: List<WeightVersion>) {
    val newest = history.firstOrNull()
    Text(stringResource(R.string.weight_history), Modifier.semantics { heading() },
        style = MaterialTheme.typography.titleLarge)
    TextButton({ state.back() }, Modifier.heightIn(min = 48.dp)) { Text(stringResource(R.string.local_back)) }
    if (newest == null) {
        HdStatus(stringResource(R.string.local_loading))
        return
    }
    if (newest.action == WeightAction.VOID) {
        HdButton(stringResource(R.string.weight_restore), !state.busy) { state.ask(WeightAction.RESTORE, newest) }
    } else {
        HdButton(stringResource(R.string.weight_correct), !state.busy && state.draft == null) {
            state.openDraft(newest.record)
        }
        HdButton(stringResource(R.string.weight_void), !state.busy) { state.ask(WeightAction.VOID, newest) }
    }
    if (state.draft != null) {
        TextButton({ state.openDraft() }, Modifier.heightIn(min = 48.dp)) {
            Text(stringResource(R.string.weight_resume))
        }
    }
    history.forEach { item ->
        HdCard {
            Text(stringResource(actionTitle(item.action)), style = MaterialTheme.typography.titleMedium)
            WeightFact(item)
            Text(stringResource(R.string.weight_saved_at,
                DateFormat.getDateTimeInstance().format(Date(item.savedAt))))
            if (item.reason.isNotEmpty()) Text(item.reason)
        }
    }
}

@Composable
internal fun WeightConfirmation(state: DailyState, change: WeightChange) {
    val text = if (change.action == WeightAction.VOID) R.string.weight_void else R.string.weight_restore
    Text(stringResource(text), Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge)
    state.history?.firstOrNull()?.let { WeightFact(it) }
    LocalField(change.reason, stringResource(R.string.weight_reason), 500, !state.busy, update = state::changeReason)
    HdButton(stringResource(R.string.local_confirm), !state.busy && change.reason.isNotBlank(), state::confirm)
    TextButton({ state.back() }, Modifier.heightIn(min = 48.dp), enabled = !state.busy) {
        Text(stringResource(R.string.local_cancel))
    }
}

@Composable
internal fun WeightFact(item: WeightVersion) {
    val reading = item.reading
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(originalLabel(item), style = MaterialTheme.typography.titleMedium)
        if (reading.unit == WeightUnit.g) Text(stringResource(R.string.weight_in_kg, reading.kilograms.toPlainString()))
        Text(stringResource(R.string.weight_measured_at, reading.day.toString(), reading.time.toString(),
            reading.zone, if (reading.offset.totalSeconds == 0) "+00:00" else reading.offset.id))
        Text(stringResource(R.string.weight_precision, reading.precision))
        Text(stringResource(if (item.source == WeightSource.SELF_MANUAL) R.string.weight_self else R.string.weight_care))
    }
}

internal fun originalLabel(item: WeightVersion) = item.reading.original + " " + item.reading.unit.name

private fun actionTitle(action: WeightAction) = when (action) {
    WeightAction.ADD -> R.string.weight_added
    WeightAction.CORRECT -> R.string.weight_corrected
    WeightAction.VOID -> R.string.weight_voided
    WeightAction.RESTORE -> R.string.weight_restored
}

@Composable
internal fun WeightTimeline(rows: List<WeightVersion>?, state: DailyState) {
    if (rows == null) {
        if (state.failure == null) HdStatus(stringResource(R.string.local_loading))
        return
    }
    if (rows.isEmpty()) Text(stringResource(R.string.no_record))
    for ((date, readings) in rows.groupBy { it.reading.day }) {
        Text(date.toString(), Modifier.semantics { heading() }, style = MaterialTheme.typography.titleMedium)
        readings.forEach { item ->
            TextButton({ state.showHistory(item.record) }, Modifier.heightIn(min = 48.dp)) {
                Text(stringResource(R.string.weight_timeline_item, item.reading.time.toString(),
                    originalLabel(item), stringResource(actionTitle(item.action))))
            }
        }
    }
}

@Composable
internal fun QuickChooser(state: DailyState) {
    Text(stringResource(R.string.local_quick_record), Modifier.semantics { heading() },
        style = MaterialTheme.typography.titleLarge)
    HdButton(stringResource(R.string.local_weight_kg), !state.busy) { state.openDraft(unit = WeightUnit.kg) }
    HdButton(stringResource(R.string.local_weight_g), !state.busy) { state.openDraft(unit = WeightUnit.g) }
    ManualQuick(state)
    TextButton({ state.back() }, Modifier.heightIn(min = 48.dp)) { Text(stringResource(R.string.local_cancel)) }
}

@Composable
internal fun WeightQuick(state: DailyState, day: LocalDate? = null) {
    HdButton(stringResource(if (state.draft == null) R.string.weight_quick else R.string.weight_resume), !state.busy) {
        state.openDraft(day = day)
    }
}

@Composable
internal fun FilterOption(label: String, selected: Boolean, enabled: Boolean = true, choose: () -> Unit) {
    androidx.compose.material3.FilterChip(selected, choose, { Text(label) },
        modifier = Modifier.heightIn(min = 48.dp), enabled = enabled)
}

@Composable
internal fun LocalField(value: String, label: String, max: Int, enabled: Boolean,
                        keyboard: KeyboardType = KeyboardType.Text, update: (String) -> Unit) {
    OutlinedTextField(value, { if (it.length <= max) update(it) }, Modifier.fillMaxWidth().heightIn(min = 56.dp),
        label = { Text(label) }, enabled = enabled, singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = keyboard))
}
