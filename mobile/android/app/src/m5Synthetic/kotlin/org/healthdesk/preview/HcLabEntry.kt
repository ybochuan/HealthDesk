package org.healthdesk.preview

import android.os.Build
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import org.healthdesk.contract.Hinge
import org.healthdesk.preview.design.*

private fun kindName(k:HcKind)=when(k) {
    HcKind.WEIGHT -> R.string.hc_lab_weight
    HcKind.SLEEP -> R.string.hc_lab_sleep
    HcKind.STEPS -> R.string.hc_lab_steps
}
private fun accessName(s:HcAccess)=when(s) {
    HcAccess.FORBIDDEN -> R.string.hc_lab_forbidden
    HcAccess.UNAVAILABLE -> R.string.hc_lab_unavailable
    HcAccess.UPDATE_REQUIRED -> R.string.hc_lab_update
    HcAccess.UNSUPPORTED -> R.string.hc_lab_unsupported
    HcAccess.NEEDS_PERMISSION -> R.string.hc_lab_required
    HcAccess.DENIED -> R.string.hc_lab_denied
    HcAccess.REVOKED -> R.string.hc_lab_revoked
    HcAccess.READY -> R.string.hc_lab_ready
}

@Composable internal fun M5Entry(gate:MemberGate,geometry:List<Hinge>) {
    val ctx=LocalContext.current.applicationContext
    val epoch=gate.dailyEpoch
    val configuration=LocalConfiguration.current
    val windowKey=Pair(gate.experimentGeneration,Triple(configuration.screenWidthDp,configuration.screenHeightDp,geometry))
    var opened by remember(epoch,windowKey) { mutableStateOf(false) }
    HdCard {
        Text(stringResource(R.string.hc_lab_title),style=MaterialTheme.typography.titleMedium)
        Text(stringResource(R.string.hc_lab_boundary),style=MaterialTheme.typography.bodySmall)
        if(ctx.packageName!="org.healthdesk.preview.m5" || Build.VERSION.SDK_INT!=36 || !Build.MODEL.startsWith("sdk_gphone")) {
            HdStatus(stringResource(R.string.hc_lab_wrong_device),failed=true)
        } else if(!opened) {
            HdButton(stringResource(R.string.hc_lab_open),true){opened=true}
        } else {
            val controller=remember(epoch,windowKey) { HcLabController(gate,ctx,epoch) }
            var admitted by remember(controller) { mutableStateOf<Boolean?>(null) }
            DisposableEffect(controller) {
                val claim = gate.claimForegroundExperiment(epoch, controller::dispose)
                admitted = claim != null
                onDispose { claim?.let(gate::releaseForegroundExperiment) }
            }
            if (admitted != true) {
                if (admitted == false) {
                    HdStatus(stringResource(R.string.hc_lab_unavailable),failed=true)
                    TextButton({ opened=false }) { Text(stringResource(R.string.hc_lab_cancel)) }
                }
                return@HdCard
            }
            LaunchedEffect(controller) { controller.refresh() }
            controller.failure?.let {
                HdError(it.text(configuration.locales[0].language=="zh"))
                if(controller.projection==null) HdButton(stringResource(R.string.hc_lab_refresh),!controller.busy,controller::refresh)
            }
            if(controller.busy) HdStatus(stringResource(R.string.local_loading))
            controller.projection?.let { view ->
                if(view.api!=null) Text(stringResource(R.string.hc_lab_device,view.api,view.extension ?: 0))
                else HdStatus(stringResource(R.string.hc_lab_caregiver))
                val pending=controller.pending
                if(pending!=null) {
                    Text(stringResource(R.string.hc_lab_scope,stringResource(kindName(pending))))
                    HdButton(stringResource(R.string.hc_lab_allow),!controller.busy){controller.decide(true)}
                    HdButton(stringResource(R.string.hc_lab_deny),!controller.busy){controller.decide(false)}
                    TextButton(controller::cancel,enabled=!controller.busy){Text(stringResource(R.string.hc_lab_cancel))}
                }
                HcKind.entries.forEach { kind ->
                    val access=view.types.getValue(kind)
                    val name=stringResource(kindName(kind))
                    Text(stringResource(R.string.hc_lab_status,name,stringResource(accessName(access))))
                    if(pending==null) when(access) {
                        HcAccess.NEEDS_PERMISSION,HcAccess.DENIED,HcAccess.REVOKED ->
                            HdButton(stringResource(R.string.hc_lab_review,name),!controller.busy){controller.begin(kind)}
                        HcAccess.READY -> {
                            HdButton(stringResource(R.string.hc_lab_history,name),!controller.busy){controller.history(kind)}
                            TextButton({ controller.revoke(kind) },enabled=!controller.busy){Text(stringResource(R.string.hc_lab_revoke,name))}
                        }
                        else -> Unit
                    }
                }
                controller.window?.let { plan ->
                    if(!controller.busy && controller.progress==null) HdStatus(stringResource(if(plan.historyGap) R.string.hc_lab_gap else R.string.hc_lab_window))
                    Text(stringResource(R.string.hc_lab_effective,plan.effectiveFrom?.toString() ?: "—",plan.until.toString()),
                        style=MaterialTheme.typography.bodySmall)
                }
                if(controller.window!=null && controller.scanKind!=null && pending==null) {
                    val result=controller.progress
                    val kind=controller.scanKind
                    val read=when(kind) {
                        HcKind.SLEEP -> R.string.hc_sleep_read
                        HcKind.STEPS -> R.string.hc_steps_read
                        else -> R.string.hc_read
                    }
                    HdButton(stringResource(if(result!=null) R.string.hc_check else read),!controller.busy) {
                        controller.scan(false)
                    }
                    if(result!=null) {
                        val pages=when(kind) {
                            HcKind.SLEEP -> if(result.gap) R.string.hc_sleep_pages else R.string.hc_sleep_pages_full
                            HcKind.STEPS -> if(result.gap) R.string.hc_steps_pages else R.string.hc_steps_pages_full
                            else -> if(result.gap) R.string.hc_pages else R.string.hc_pages_full
                        }
                        val rescan=when(kind) {
                            HcKind.SLEEP -> R.string.hc_sleep_rescan
                            HcKind.STEPS -> R.string.hc_steps_rescan
                            else -> R.string.hc_rescan
                        }
                        HdStatus(stringResource(pages,result.pages))
                        Text(stringResource(R.string.hc_counts,result.active,result.deleted))
                        Text(stringResource(R.string.hc_review,result.review))
                        if(kind==HcKind.STEPS) {
                            Text(stringResource(R.string.hc_steps_incomplete,result.stepIncompleteSources))
                            Text(stringResource(R.string.hc_steps_zero,result.stepZero))
                            Text(stringResource(R.string.hc_steps_missing,result.stepMissing))
                            Text(stringResource(R.string.hc_steps_absent,result.stepNoRecord))
                            if(result.stepToday!=null) HdStatus(stringResource(R.string.hc_steps_today,result.stepToday!!))
                            else Text(stringResource(R.string.hc_steps_today_unknown))
                            if(result.stepTransientConflict) HdStatus(stringResource(R.string.hc_steps_ambiguous),failed=true)
                            Text(stringResource(R.string.hc_steps_sources),style=MaterialTheme.typography.bodySmall)
                        }
                        if(result.rebuilt) Text(stringResource(R.string.hc_rebuilt))
                        HdButton(stringResource(rescan),!controller.busy){controller.scan(true)}
                    }
                }
                if(view.api!=null && pending==null) {
                    HdStatus(stringResource(R.string.hc_lab_scenario))
                    HdButton(stringResource(R.string.hc_lab_missing),!controller.busy){controller.scenario(HcScenario.MISSING)}
                    HdButton(stringResource(R.string.hc_lab_needs_update),!controller.busy){controller.scenario(HcScenario.UPDATE)}
                    HdButton(stringResource(R.string.hc_lab_partial),!controller.busy){controller.scenario(HcScenario.WEIGHT_ONLY)}
                    HdButton(stringResource(R.string.hc_lab_all),!controller.busy){controller.scenario(HcScenario.ALL)}
                }
            }
            TextButton({controller.dispose();opened=false}) { Text(stringResource(R.string.hc_lab_close)) }
        }
    }
}
