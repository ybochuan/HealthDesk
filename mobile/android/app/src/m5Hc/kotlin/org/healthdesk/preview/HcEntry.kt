package org.healthdesk.preview

import android.app.Activity
import android.os.Bundle
import android.widget.TextView
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.health.connect.client.PermissionController
import org.healthdesk.contract.Hinge
import org.healthdesk.preview.design.*
import java.time.ZoneId
import java.util.concurrent.atomic.AtomicBoolean

class HcPrivacyActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(TextView(this).apply {
            setPadding(48,128,48,48)
            textSize = 18f
            setText(R.string.hc_privacy)
        })
    }
}

private fun HcKind.label() = when (this) {
    HcKind.WEIGHT -> R.string.hc_lab_weight
    HcKind.SLEEP -> R.string.hc_lab_sleep
    HcKind.STEPS -> R.string.hc_lab_steps
}

@Composable internal fun M5Entry(gate: MemberGate, geometry: List<Hinge>) {
    val context = LocalContext.current.applicationContext
    val epoch = gate.dailyEpoch
    val permission = rememberLauncherForActivityResult(
        PermissionController.createRequestPermissionResultContract()
    ) { /* Foreground loss revokes the lease. Never chain a read here. */ }
    HdCard {
        Text(stringResource(R.string.hc_title),style=MaterialTheme.typography.titleMedium)
        if (gate.active != Slot.A) {
            HdStatus(stringResource(R.string.hc_lab_caregiver))
            return@HdCard
        }
        Text(stringResource(R.string.hc_privacy))
        key(epoch,gate.experimentGeneration,geometry) {
            var opened by remember { mutableStateOf(false) }
            if (!opened) {
                HdButton(stringResource(R.string.hc_open)) { opened = true }
            } else {
                val valid = remember { AtomicBoolean(false) }
                val zone = remember { ZoneId.systemDefault() }
                var access by remember { mutableStateOf<HcProjection?>(null) }
                var progress by remember { mutableStateOf<HcProgress?>(null) }
                var busy by remember { mutableStateOf(false) }
                var failed by remember { mutableStateOf(false) }
                var pending by remember { mutableStateOf<HcKind?>(null) }
                var admitted by remember(valid) { mutableStateOf<Boolean?>(null) }
                DisposableEffect(valid) {
                    val claim = gate.claimForegroundExperiment(epoch) { valid.set(false) }
                    valid.set(claim != null)
                    admitted = claim != null
                    onDispose {
                        valid.set(false)
                        claim?.let(gate::releaseForegroundExperiment)
                    }
                }
                if (admitted != true) {
                    if (admitted == false) {
                        HdStatus(stringResource(R.string.hc_failed),failed=true)
                        TextButton({ opened=false }) { Text(stringResource(R.string.hc_cancel)) }
                    }
                } else {
                    fun work(kind: HcKind? = null, reset: Boolean = false) {
                        if (busy || !valid.get()) return
                        pending = null
                        busy = true
                        failed = false
                        progress = null
                        gate.experiment(epoch,{ member,lease ->
                            HcPlatform(context,HcOwner(member.spaceId,member.slot,epoch)) {
                                valid.get() && lease.live() && zone == ZoneId.systemDefault()
                            }.use { platform ->
                                val result = kind?.let { platform.read(member,lease,it,zone,reset) }
                                val state = platform.inspect()
                                if (kind != null && state.types[kind] != HcAccess.READY) refuse("session.locked")
                                state to result
                            }
                        }) { result ->
                            if (valid.get()) {
                                busy = false
                                failed = result.isFailure
                                access = result.getOrNull()?.first
                                progress = result.getOrNull()?.second
                            }
                        }
                    }
                    HdButton(stringResource(R.string.hc_sdk_check),!busy) { work() }
                    if (busy) HdStatus(stringResource(R.string.local_loading))
                    if (failed) HdStatus(stringResource(R.string.hc_failed),failed=true)
                    access?.let { state ->
                        Text(stringResource(R.string.hc_device,state.api ?: 0,state.extension ?: 0))
                        Text(stringResource(if (state.nativeStepPrerequisites == true)
                            R.string.hc_step_capable else R.string.hc_step_unknown))
                        state.types.forEach { (kind,status) ->
                            val label = stringResource(kind.label())
                            when (status) {
                                HcAccess.READY -> HdButton(stringResource(R.string.hc_sdk_review,label),!busy) {
                                    progress = null
                                    pending = kind
                                }
                                HcAccess.NEEDS_PERMISSION -> HdButton(stringResource(R.string.hc_request,label),!busy) {
                                    if (valid.get() && gate.active == Slot.A && gate.dailyEpoch == epoch) {
                                        gate.cancelExperiment()
                                        permission.launch(setOf(kind.permission()))
                                    }
                                }
                                else -> HdStatus(stringResource(when (status) {
                                    HcAccess.UPDATE_REQUIRED -> R.string.hc_update
                                    HcAccess.UNAVAILABLE -> R.string.hc_missing
                                    else -> R.string.hc_unsupported
                                },label))
                            }
                        }
                    }
                    pending?.let { kind ->
                        Text(stringResource(R.string.hc_confirm,stringResource(kind.label()),zone.id))
                        HdButton(stringResource(R.string.hc_once),!busy) { work(kind) }
                        HdButton(stringResource(R.string.hc_reset),!busy) { work(kind,true) }
                    }
                    progress?.let {
                        Text(stringResource(R.string.hc_result,it.active,it.deleted,it.review,it.pages,it.stepNoRecord))
                        if (it.stepAggregateGaps > 0)
                            HdStatus(stringResource(R.string.hc_aggregate_gap,it.stepAggregateGaps))
                        if (it.gap) HdStatus(stringResource(R.string.hc_gap))
                    }
                    HdButton(stringResource(R.string.hc_cancel)) { gate.cancelExperiment() }
                }
            }
        }
    }
}
