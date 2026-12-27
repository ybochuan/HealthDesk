package org.healthdesk.preview

import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.stateDescription
import androidx.compose.ui.unit.dp
import org.healthdesk.preview.design.HdButton
import org.healthdesk.preview.design.HdCard
import org.healthdesk.preview.design.HdError
import org.healthdesk.preview.design.HdStatus

@Composable
internal fun HomeCardEditor(state: HomeState, geometry: Any) {
    val draft = state.draft ?: return
    val items = draft.items
    Text(stringResource(R.string.home_cards), Modifier.semantics { heading() },
        style = MaterialTheme.typography.titleLarge)
    HomeLayoutError(state)
    if (state.exitPrompt) {
        HdStatus(stringResource(R.string.home_leave_prompt))
        HdButton(stringResource(R.string.home_keep_draft), state.ready, state::keep)
        TextButton(state::discard, Modifier.heightIn(min = 48.dp), enabled = state.pending == 0 && !state.busy) {
            Text(stringResource(R.string.home_discard))
        }
        TextButton({ state.back() }, Modifier.heightIn(min = 48.dp)) { Text(stringResource(R.string.local_cancel)) }
        return
    }
    val defaults = state.defaultPreview
    if (defaults != null) {
        Text(stringResource(R.string.home_defaults), Modifier.semantics { heading() })
        deliveredCards.shown(defaults).forEach { Text(cardTitle(it.id)) }
        HdButton(stringResource(R.string.home_use_defaults), !state.busy, state::applyDefaults)
        TextButton(state::closePreview, Modifier.heightIn(min = 48.dp)) { Text(stringResource(R.string.local_cancel)) }
        return
    }

    val visible = deliveredCards.shown(items)
    val available = deliveredCards.available - visible.map { it.id }.toSet()
    Text(stringResource(R.string.home_showing), Modifier.semantics { heading() })
    if (visible.isEmpty()) HdStatus(stringResource(R.string.home_empty))
    visible.forEachIndexed { position, card -> key(card.id) {
        val pinned = stringResource(if (card.pinned) R.string.home_pinned else R.string.home_unpinned)
        val order = stringResource(R.string.home_position, position + 1, visible.size, pinned)
        HdCard {
            val name = cardTitle(card.id)
            Text(name, Modifier.semantics { heading(); stateDescription = order })
            Text(order)
            val up = deliveredCards.canMove(items, card.id, -1)
            val down = deliveredCards.canMove(items, card.id, 1)
            fun move(delta: Int) = state.edit(deliveredCards.move(items, card.id, delta))
            if (up || down) DragCard(geometry, !state.busy, ::move)
            TextButton({ move(-1) }, Modifier.heightIn(min = 48.dp), enabled = up && !state.busy) {
                Text(stringResource(R.string.home_move_up, name))
            }
            TextButton({ move(1) }, Modifier.heightIn(min = 48.dp), enabled = down && !state.busy) {
                Text(stringResource(R.string.home_move_down, name))
            }
            TextButton({ state.edit(deliveredCards.togglePin(items, card.id)) },
                Modifier.heightIn(min = 48.dp), enabled = !state.busy) {
                Text(stringResource(if (card.pinned) R.string.home_unpin else R.string.home_pin, name))
            }
            TextButton({ state.edit(deliveredCards.toggleDensity(items, card.id)) },
                Modifier.heightIn(min = 48.dp), enabled = !state.busy) {
                Text(stringResource(if (card.density == CardDensity.COMPACT) R.string.home_full else R.string.home_compact, name))
            }
            TextButton({ state.edit(deliveredCards.toggleVisible(items, card.id)) },
                Modifier.heightIn(min = 48.dp), enabled = !state.busy) {
                Text(stringResource(R.string.home_hide, name))
            }
        }
    } }
    if (available.isNotEmpty()) {
        Text(stringResource(R.string.home_addable), Modifier.semantics { heading() })
        for (id in available) {
            TextButton({ state.edit(deliveredCards.toggleVisible(items, id)) },
                Modifier.heightIn(min = 48.dp), enabled = !state.busy) {
                Text(stringResource(R.string.home_add, cardTitle(id)))
            }
        }
    }
    TextButton(state::previewDefaults, Modifier.heightIn(min = 48.dp), enabled = !state.busy) {
        Text(stringResource(R.string.home_defaults))
    }
    if (state.pending > 0) HdStatus(stringResource(R.string.weight_draft_pending))
    if (state.pending == 0 && !state.ready && !state.busy && state.failure != null) {
        HdButton(stringResource(R.string.weight_retry_draft), true, state::retry)
    }
    HdButton(stringResource(R.string.home_save), state.ready, state::save)
    TextButton({ state.back() }, Modifier.heightIn(min = 48.dp), enabled = !state.busy) {
        Text(stringResource(R.string.local_back))
    }
}

@Composable
private fun DragCard(geometry: Any, enabled: Boolean, move: (Int) -> Unit) {
    val latest = rememberUpdatedState(move)
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val drag = Modifier.sizeIn(minWidth = 48.dp, minHeight = 48.dp)
        val signedDrag = if (enabled) drag.pointerInput(geometry, maxWidth, maxHeight) {
            var amount = 0f
            detectDragGesturesAfterLongPress(
                onDragStart = { amount = 0f },
                onDrag = { change, delta -> change.consume(); amount += delta.y },
                onDragEnd = {
                    val threshold = 32.dp.toPx()
                    if (amount <= -threshold) latest.value(-1)
                    if (amount >= threshold) latest.value(1)
                },
                onDragCancel = { amount = 0f }
            )
        } else drag
        Text(stringResource(R.string.home_drag), signedDrag.align(Alignment.CenterStart))
    }
}

@Composable
internal fun HomeLayoutError(state: HomeState) {
    state.failure?.let {
        HdError(it.text(LocalConfiguration.current.locales[0].language == "zh"))
        if (it.definition.code == "record.revisionConflict" || it.definition.code == "operation.conflict") {
            HdButton(stringResource(R.string.home_reload), !state.busy, state::reloadForReview)
        }
    }
}

@Composable
internal fun cardTitle(id: CardId) = stringResource(when (id) {
    CardId.weight -> R.string.weight_title
    CardId.bp -> R.string.home_bp
    CardId.pulse -> R.string.home_pulse
    CardId.glucose -> R.string.home_glucose
    CardId.temp -> R.string.home_temp
    CardId.heartRate -> R.string.home_heart_rate
    CardId.sleep -> R.string.home_sleep
    CardId.steps -> R.string.home_steps
    CardId.activity -> R.string.home_activity
    CardId.bodySize -> R.string.home_body_size
    CardId.water -> R.string.home_water
    CardId.today -> R.string.today
    CardId.recentMedication -> R.string.home_medication
})
