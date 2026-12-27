@file:OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)
package org.healthdesk.preview

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import java.time.Instant
import java.time.LocalDate
import org.healthdesk.preview.design.*

private fun Sport.label()=when(this) {
    Sport.walk -> R.string.mv_walk
    Sport.run -> R.string.mv_run
    Sport.cycle -> R.string.mv_cycle
    Sport.swim -> R.string.mv_swim
    Sport.strength -> R.string.mv_strength
    Sport.other -> R.string.mv_other
}
private fun Effort.label()=when(this) {
    Effort.unknown -> R.string.m6_unknown
    Effort.light -> R.string.mv_light
    Effort.moderate -> R.string.mv_moderate
    Effort.vigorous -> R.string.mv_vigorous
}
private fun Model.label()=when(this) {
    Model.unspecified -> R.string.mv_unset
    Model.female -> R.string.mv_female
    Model.male -> R.string.mv_male
}
internal fun SizeField.label()=when(this) {
    SizeField.height -> R.string.mv_height
    SizeField.chest -> R.string.mv_chest
    SizeField.waist -> R.string.mv_waist
    SizeField.hips -> R.string.mv_hips
}

@Composable private fun WorkoutForm(s:MotionState,f:Workout) {
    val enabled=!s.busy
    Text(stringResource(R.string.mv_type))
    FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
        Sport.entries.forEach { kind ->
            FilterOption(stringResource(kind.label()),f.kind==kind,enabled) { s.draft=f.copy(kind=kind) }
        }
    }
    Text(stringResource(R.string.mv_effort))
    FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
        Effort.entries.forEach { effort ->
            FilterOption(stringResource(effort.label()),f.effort==effort,enabled) { s.draft=f.copy(effort=effort) }
        }
    }
    Text(stringResource(R.string.mv_zone_hint))
    ClockFields(f.start,true,enabled) { s.draft=f.copy(start=it) }
    ClockFields(f.end,false,enabled,R.string.mv_end_date,R.string.mv_end_time,R.string.mv_end_zone) { s.draft=f.copy(end=it) }
    val minutes=remember(f.start,f.end) {
        try { f.end.resolved().first.epochMinute()-f.start.resolved().first.epochMinute() }
        catch(_:LocalFailure) { null }
    }
    if(minutes!=null && minutes>0) Text(stringResource(R.string.mv_duration,minutes))
    LocalField(f.distance,stringResource(R.string.mv_km),10,enabled,KeyboardType.Decimal) { s.draft=f.copy(distance=it) }
    LocalField(f.steps,stringResource(R.string.mv_steps),8,enabled,KeyboardType.Number) { s.draft=f.copy(steps=it) }
    LocalField(f.note,stringResource(R.string.m6_note),1000,enabled) { s.draft=f.copy(note=it) }
    Text(stringResource(R.string.mv_separate),style=MaterialTheme.typography.bodySmall)
}

@Composable private fun DimensionsForm(s:MotionState,f:Dimensions) {
    val enabled=!s.busy
    Text(stringResource(R.string.mv_model))
    FlowRow(horizontalArrangement=Arrangement.spacedBy(6.dp)) {
        Model.entries.forEach { model ->
            FilterOption(stringResource(model.label()),f.model==model,enabled) { s.draft=f.copy(model=model) }
        }
    }
    Text(stringResource(R.string.mv_cm_hint))
    SizeField.entries.forEach { field ->
        LocalField(f.value(field),stringResource(field.label())+" (cm)",11,enabled,KeyboardType.Decimal) {
            s.draft=when(field) {
                SizeField.height -> f.copy(height=it)
                SizeField.chest -> f.copy(chest=it)
                SizeField.waist -> f.copy(waist=it)
                SizeField.hips -> f.copy(hips=it)
            }
        }
    }
    ClockFields(f.start,true,enabled,R.string.weight_date,R.string.weight_time,R.string.mv_zone) { s.draft=f.copy(start=it) }
    LocalField(f.note,stringResource(R.string.m6_note),1000,enabled) { s.draft=f.copy(note=it) }
}

@Composable internal fun MotionReading(row:MotionVersion) {
    when(val f=row.input) {
        is Workout -> {
            Text(stringResource(checkNotNull(f.kind).label())+" · "+stringResource(f.effort.label()),style=MaterialTheme.typography.titleMedium)
            Text(f.start.display()+" → "+f.end.display())
            Text(stringResource(R.string.mv_duration,row.parts.sumOf { it.minutes }))
            Text(stringResource(R.string.mv_raw,f.distance.ifEmpty { "—" },f.steps.ifEmpty { "—" }))
        }
        is Dimensions -> {
            Text(f.start.display())
            Text(stringResource(R.string.mv_model)+" · "+stringResource(f.model.label()))
            SizeField.entries.forEach { field ->
                Text(stringResource(R.string.mv_size_read,stringResource(field.label()),f.value(field).ifEmpty { "—" }))
            }
        }
    }
    Text(stringResource(if(row.source=="SELF_MANUAL") R.string.weight_self else R.string.weight_care))
    if(row.input.note.isNotEmpty()) Text(row.input.note)
    if(row.voided) HdStatus(stringResource(R.string.weight_voided))
}

@Composable internal fun MotionEditor(s:MotionState,onDate:(LocalDate)->Unit) {
    val history=s.history
    val f=history?.first()?.input ?: s.draft ?: return
    Text(cardTitle(f.card),style=MaterialTheme.typography.titleLarge)
    Text(stringResource(R.string.m6_local))
    val enabled=!s.busy
    if(history!=null) {
        val head=history.first()
        MotionReading(head)
        if(!head.voided) HdButton(stringResource(R.string.mv_edit),enabled) { s.edit(ManualAction.EDIT,head) }
        TextButton({ s.edit(if(head.voided) ManualAction.RESTORE else ManualAction.VOID,head) },enabled=enabled) {
            Text(stringResource(if(head.voided) R.string.mv_restore else R.string.mv_void))
        }
        TextButton({ s.back() },enabled=enabled) { Text(stringResource(R.string.local_back)) }
        Text(stringResource(R.string.m6_history))
        history.forEach { row -> HdCard {
            Text(stringResource(when(row.change.action) {
                ManualAction.ADD -> R.string.weight_added
                ManualAction.EDIT -> R.string.weight_corrected
                ManualAction.VOID -> R.string.weight_voided
                ManualAction.RESTORE -> R.string.weight_restored
            }))
            MotionReading(row)
            if(row.change.reason.isNotEmpty()) Text(row.change.reason)
            Text(Instant.ofEpochMilli(row.saved).toString())
        } }
        return
    }
    val edit=s.action==ManualAction.ADD || s.action==ManualAction.EDIT
    if(edit) when(f) {
        is Workout -> WorkoutForm(s,f)
        is Dimensions -> DimensionsForm(s,f)
    } else {
        Text(stringResource(if(s.action==ManualAction.VOID) R.string.mv_void else R.string.mv_restore))
        s.confirming?.let { MotionReading(it) }
    }
    if(s.action!=ManualAction.ADD) LocalField(s.reason,stringResource(R.string.m6_reason),400,enabled) { s.reason=it }
    ErrorText(s.failure)
    HdButton(stringResource(if(edit) R.string.local_save else R.string.local_confirm),enabled) { s.save(onDate) }
    TextButton({ s.back() },enabled=enabled) { Text(stringResource(R.string.local_cancel)) }
}
