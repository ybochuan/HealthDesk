package org.healthdesk.preview

import android.os.SystemClock
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.res.stringResource
import org.healthdesk.ble.NativeFixtureSession
import org.healthdesk.preview.design.*
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference

/** Isolated synthetic screen only. No Android Bluetooth object, permission or member data access. */
@Composable
internal fun M7NativeEntry(gate: MemberGate) {
    if (gate.active != Slot.A) return
    val epoch = gate.dailyEpoch
    val state = remember(epoch, gate.experimentGeneration) { M7NativeController(gate, epoch) }
    DisposableEffect(state) { onDispose { state.close() } }
    HdCard {
        Text(stringResource(R.string.m7_fixture_title))
        Text(stringResource(R.string.m7_fixture_boundary))
        when (state.status) {
            M7NativeController.Status.READY -> Unit
            M7NativeController.Status.RUNNING -> HdStatus(stringResource(R.string.m7_fixture_running))
            M7NativeController.Status.REVIEWED -> HdStatus(stringResource(R.string.m7_fixture_reviewed))
            M7NativeController.Status.REJECTED -> HdStatus(stringResource(R.string.m7_fixture_rejected), failed = true)
        }
        if (!state.claimed) {
            HdButton(stringResource(R.string.m7_fixture_start), !gate.experimentOpen && !gate.busy) { state.start() }
        } else HdButton(stringResource(R.string.m7_fixture_exit)) { state.close() }
    }
}

internal class M7NativeController(private val gate: MemberGate, private val epoch: Long) : AutoCloseable {
    enum class Status { READY, RUNNING, REVIEWED, REJECTED }
    private val closed = AtomicBoolean(false)
    private val session = AtomicReference<NativeFixtureSession?>()
    private var claim: ExperimentRevocations.Claim? = null // Main thread only.
    var status by mutableStateOf(Status.READY)
        private set
    var claimed by mutableStateOf(false)
        private set

    fun start() {
        if (closed.get() || claim != null) return
        val token = gate.claimM7Experiment(epoch, ::dispose)
        if (token == null) { status = Status.REJECTED; return }
        claim = token
        claimed = true
        status = Status.RUNNING
        gate.experiment(epoch, { member, lease ->
            // Only the existing gate's local role and lease are consumed. Do not
            // access member.spaceId, stores, records or actual device services.
            val live = { !closed.get() && lease.live() }
            val s = NativeFixtureSession.open(member.slot == Slot.A, epoch, live, SystemClock::elapsedRealtime)
                ?: return@experiment NativeFixtureSession.Result.REJECTED
            if (!session.compareAndSet(null, s)) {
                s.close()
                return@experiment NativeFixtureSession.Result.REJECTED
            }
            try {
                if (closed.get()) NativeFixtureSession.Result.REJECTED else s.runOnce()
            } finally {
                session.compareAndSet(s, null)
                s.close()
            }
        }) { result ->
            if (!closed.get()) status =
                if (result.getOrNull() == NativeFixtureSession.Result.REVIEWED) Status.REVIEWED else Status.REJECTED
        }
    }

    // Called by MemberGate on any existing cancellation path. Never releases a
    // replacement claim, and closes a worker-owned session without waiting.
    private fun dispose() {
        closed.set(true)
        session.getAndSet(null)?.close()
        claim = null
        claimed = false
        status = Status.READY
    }

    override fun close() {
        val current = claim
        if (current != null) gate.releaseM7Experiment(current)
        dispose()
    }
}
