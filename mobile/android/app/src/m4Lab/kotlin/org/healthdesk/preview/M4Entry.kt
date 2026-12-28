package org.healthdesk.preview

import android.Manifest
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.healthdesk.contract.Hinge
import org.healthdesk.preview.design.*
import kotlinx.coroutines.delay

/** Separate debug-only entry. There is no automatic activation, send or receipt retry. */
@Composable internal fun M4Entry(gate: MemberGate, geometry: List<Hinge>) {
    val ctx=LocalContext.current.applicationContext
    val epoch=gate.dailyEpoch
    val config=LocalConfiguration.current
    val windowKey=Pair(gate.experimentGeneration,Triple(config.screenWidthDp,config.screenHeightDp,geometry))
    var opened by remember(epoch,windowKey) { mutableStateOf(false) }
    val permission=rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {
        // System prompt may lock the existing member. Never continue a pending action.
        opened=false
    }
    HdCard {
        Text(stringResource(R.string.m4_title), style=MaterialTheme.typography.titleMedium)
        HdStatus(stringResource(R.string.m4_boundary))
        if (!nearbyAllowed(ctx)) {
            HdButton(stringResource(R.string.m4_permission), true) { permission.launch(Manifest.permission.NEARBY_WIFI_DEVICES) }
        }
        if (!opened) {
            HdButton(stringResource(R.string.m4_open),true) { opened=true }
        } else {
            val state=remember(epoch,windowKey) { ForegroundLab(gate,ctx,epoch) }
            var admitted by remember(state) { mutableStateOf<Boolean?>(null) }
            DisposableEffect(state) {
                val claim = gate.claimForegroundExperiment(epoch, state::dispose)
                admitted = claim != null
                onDispose { claim?.let(gate::releaseForegroundExperiment) }
            }
            if (admitted != true) {
                if (admitted == false) {
                    HdStatus(stringResource(R.string.m4_failed),failed=true)
                    TextButton({ opened=false }) { Text(stringResource(R.string.m4_close)) }
                }
                return@HdCard
            }
            LaunchedEffect(state) {
                while(true) { delay(250); state.invalidateChangedNetwork() }
            }
            Text(stringResource(if(gate.active==Slot.A) R.string.m4_self else R.string.m4_care))
            Text(stringResource(R.string.m4_weight_scope))
            if (state.info.isNotEmpty()) {
                Text(stringResource(R.string.m4_receiver))
                Text(state.info,style=MaterialTheme.typography.bodySmall)
            }
            if(state.record.isNotEmpty()) Text(state.record)
            if(state.receipt.isNotEmpty()) {
                Text(stringResource(R.string.m4_batch))
                Text(state.receipt,style=MaterialTheme.typography.bodySmall)
                Text(stringResource(R.string.m4_binding)+" "+state.bindingInfo,style=MaterialTheme.typography.bodySmall)
            }
            when(state.step) {
                ForegroundLab.Step.START -> {
                    HdButton(stringResource(R.string.m4_local_batches),true,state::inspectLocal)
                    HdButton(stringResource(R.string.m4_preview),nearbyAllowed(ctx),state::inspect)
                    HdButton(stringResource(R.string.m4_resume),nearbyAllowed(ctx),state::inspectResume)
                }
                ForegroundLab.Step.LOCAL -> {
                    HdStatus(stringResource(R.string.m4_local_only))
                    if(state.originals.isEmpty()) Text(stringResource(R.string.m4_none_unresolved))
                    state.originals.forEachIndexed { index,p ->
                        key(p.batch) {
                            Text(p.batch,style=MaterialTheme.typography.bodySmall)
                            Text(stringResource(R.string.m4_binding)+" "+p.binding,style=MaterialTheme.typography.bodySmall)
                            Text(stringResource(when {
                                p.state==DeliveryState.FROZEN -> R.string.m4_old_frozen
                                p.paused -> R.string.m4_paused
                                p.cooling -> R.string.m4_cooldown
                                p.state==DeliveryState.PENDING -> R.string.m4_pending_review
                                else -> R.string.m4_waiting
                            }))
                            if(p.legacy) Text(stringResource(R.string.m4_legacy))
                            if(p.state==DeliveryState.FROZEN)
                                HdButton(stringResource(R.string.m4_cancel_batch),true) { state.cancelLocal(index) }
                        }
                    }
                }
                ForegroundLab.Step.LOADING -> HdStatus(stringResource(R.string.running))
                ForegroundLab.Step.SCOPE -> HdButton(stringResource(R.string.m4_pair),true,state::pair)
                ForegroundLab.Step.PAIR_PENDING, ForegroundLab.Step.PAIR_UNKNOWN -> {
                    HdStatus(stringResource(if(state.step==ForegroundLab.Step.PAIR_PENDING) R.string.m4_pair_pending else R.string.m4_pair_unknown))
                    HdButton(stringResource(R.string.m4_pair_retry),true,state::completeOriginal)
                }
                ForegroundLab.Step.PAIR_EXPIRED -> HdStatus(stringResource(R.string.m4_pair_expired),failed=true)
                ForegroundLab.Step.FROZEN -> {
                    HdButton(stringResource(R.string.m4_send),true,state::send)
                    TextButton(state::cancelFrozen, Modifier.heightIn(min=48.dp)) { Text(stringResource(R.string.m4_cancel_batch)) }
                }
                ForegroundLab.Step.ABANDONED -> {
                    HdStatus(stringResource(R.string.m4_old_frozen))
                    HdButton(stringResource(R.string.m4_cancel_batch),true,state::cancelFrozen)
                }
                ForegroundLab.Step.WAITING -> {
                    HdStatus(stringResource(if(state.pendingReview) R.string.m4_pending_review else R.string.m4_waiting))
                    HdButton(stringResource(R.string.m4_lookup),true,state::lookup)
                }
                ForegroundLab.Step.COOLDOWN -> HdStatus(stringResource(R.string.m4_cooldown))
                ForegroundLab.Step.PAUSED -> HdStatus(stringResource(R.string.m4_paused),failed=true)
                ForegroundLab.Step.COMMITTED -> HdStatus(stringResource(R.string.m4_committed))
                ForegroundLab.Step.REJECTED -> HdStatus(stringResource(R.string.m4_rejected),failed=true)
                ForegroundLab.Step.FAILED -> HdStatus(stringResource(R.string.m4_failed),failed=true)
                ForegroundLab.Step.CANCELLED -> HdStatus(stringResource(R.string.m4_cancelled))
                ForegroundLab.Step.NO_RECORD -> HdStatus(stringResource(R.string.m4_no_record))
            }
            TextButton({ state.dispose(); opened=false }, Modifier.heightIn(min=48.dp)) {
                Text(stringResource(R.string.m4_close))
            }
        }
    }
}
