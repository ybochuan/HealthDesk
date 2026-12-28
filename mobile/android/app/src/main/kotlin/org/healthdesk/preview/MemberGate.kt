package org.healthdesk.preview

import android.app.KeyguardManager
import android.content.*
import android.hardware.biometrics.BiometricManager.Authenticators.DEVICE_CREDENTIAL
import android.hardware.biometrics.BiometricPrompt
import android.os.*
import androidx.activity.ComponentActivity
import androidx.compose.runtime.*
import androidx.lifecycle.Lifecycle
import org.healthdesk.contract.CredentialWindow
import org.healthdesk.contract.Failure
import org.healthdesk.contract.LeaseArbiter
import java.time.LocalDate
import java.util.concurrent.Executors

private typealias Ticket = LeaseArbiter.Request<Slot>

/** One process, one device operator. Slots are managed subjects, never device bindings. */
internal class MemberGate(private val activity: ComponentActivity) {
    private companion object {
        val worker = Executors.newSingleThreadExecutor()
        val authority = LeaseArbiter<Slot>(SystemClock::elapsedRealtime)
        var owner: MemberGate? = null // main thread only
    }
    private val main = Handler(Looper.getMainLooper())
    private val keyguard = activity.getSystemService(KeyguardManager::class.java)
    private val power = activity.getSystemService(PowerManager::class.java)
    private var ticket: Ticket? = null
    private var cancellation: CancellationSignal? = null
    private var approvalTime: Long? = null
    private var inventoryVersion = 0L
    private val returnDeadline = Runnable { if (approvalTime != null && !foreground) lock() }
    private var opened: OpenMember? = null
    private var top = false
    private var focused = false
    @Volatile private var foreground = false
    var foregroundReady by mutableStateOf(false)
        private set

    // Main-thread only: the native top-resumed and focus callbacks must agree
    // with the actual window focus and the completed lifecycle transition.
    private fun nativeForeground() = CredentialWindow(
        focused, activity.hasWindowFocus(), top,
        activity.lifecycle.currentState == Lifecycle.State.RESUMED
    ).eligible

    private fun updateForeground(value: Boolean) {
        foreground = value
        foregroundReady = value
    }
    private val timeout = Runnable { lock() }
    private val screen = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            if (intent.action == Intent.ACTION_SCREEN_OFF) lock()
        }
    }
    var active by mutableStateOf<Slot?>(null)
        private set
    var busy by mutableStateOf(false)
        private set
    var error by mutableStateOf<Failure?>(null)
        private set
    var capabilities by mutableStateOf(probe())
        private set
    var existing by mutableStateOf<Set<Slot>>(emptySet())
        private set
    var ready by mutableStateOf(false)
        private set
    var interrupted by mutableStateOf(false)
        private set
    private var destroyed = false
    private val experiments = ExperimentRevocations()
    var experimentOpen by mutableStateOf(false)
        private set
    var experimentGeneration by mutableLongStateOf(0L)
        private set
    fun cancelExperiment() {
        if (experiments.cancel()) {
            experimentOpen = false
            experimentGeneration++
        }
    }

    // M4/M5 foreground entry must either own a token or dispose before work.
    // Delegated member access remains governed by each existing experiment.
    internal fun claimForegroundExperiment(epoch: Long, revoke: () -> Unit): ExperimentRevocations.Claim? {
        val request = ticket
        val admitted = request != null && request.epoch == epoch && active != null &&
            foreground && deviceReady() && authority.active(request)
        return experiments.claimOrDispose(admitted, revoke)?.also { experimentOpen = true }
    }

    internal fun releaseForegroundExperiment(claim: ExperimentRevocations.Claim) {
        // Composable-owned disposal must not invalidate its own remember key.
        // External cancellation still advances experimentGeneration.
        if (experiments.release(claim)) experimentOpen = false
    }

    // Main-thread only. The experimental UI cannot steal an existing slot or
    // clear a newer owner, nor use a delegate member as the system source.
    internal fun claimM7Experiment(epoch: Long, revoke: () -> Unit): ExperimentRevocations.Claim? {
        val request = ticket ?: return null
        if (request.epoch != epoch || active != Slot.A || !foreground || !deviceReady() || !authority.active(request)) return null
        return experiments.claim(revoke)?.also { experimentOpen = true }
    }

    internal fun releaseM7Experiment(claim: ExperimentRevocations.Claim) {
        if (experiments.release(claim)) {
            experimentOpen = false
            experimentGeneration++
        }
    }

    // The experiment module receives this only through the current member worker.
    // Local DB mutations use commit; sockets must never use commit.
    internal abstract class ExperimentLease {
        abstract fun live(): Boolean
        abstract fun <T> commit(work: () -> T): T
    }
    fun <T> experiment(epoch: Long, work: (OpenMember, ExperimentLease) -> T, deliver: (Result<T>) -> Unit) =
        scoped(epoch, { member, request ->
            val access = object : ExperimentLease() {
                override fun live() = foreground && deviceReady() && authority.active(request)
                override fun <T> commit(work: () -> T): T =
                    authority.commit(request, { foreground && deviceReady() }, work)
            }
            work(member, access)
        }, deliver)

    private fun probe() = DeviceFacts(keyguard.isDeviceSecure, System.currentTimeMillis())
    fun refresh() {
        val facts = probe()
        if (facts.secure != capabilities.secure) lock()
        capabilities = facts
    }

    private fun reload() {
        val version = ++inventoryVersion
        val context = activity.applicationContext
        worker.execute {
            val inventory = runCatching { MemberStore.inventory(context) }
            main.post {
                if (!destroyed && version == inventoryVersion) inventory.fold({ (slots, incomplete) ->
                    existing = slots
                    interrupted = incomplete
                    ready = true
                }, {
                    ready = false
                    error = Failure.local("storage.failed")
                })
            }
        }
    }

    fun register() {
        activity.registerReceiver(screen, IntentFilter(Intent.ACTION_SCREEN_OFF), Context.RECEIVER_NOT_EXPORTED)
        reload()
    }

    private fun deviceReady() = power.isInteractive && keyguard.isDeviceSecure && !keyguard.isDeviceLocked

    fun authenticate(slot: Slot) {
        if (!ready || busy || active != null) return
        if (!nativeForeground()) return pause()
        // A late native callback can leave the cache closed. Refresh inventory
        // as usual; require a fresh click rather than replaying this request.
        if (!foreground) return resume()
        refresh()
        if (!deviceReady()) {
            error = Failure.local("session.locked")
            return
        }
        owner?.lock()
        owner = this
        val request = authority.begin(slot, slot !in existing)
        ticket = request
        error = null
        busy = true
        main.postDelayed(timeout, 90_000)
        val signal = CancellationSignal()
        cancellation = signal
        try {
            BiometricPrompt.Builder(activity).setTitle(activity.getString(R.string.unlock))
                .setAllowedAuthenticators(DEVICE_CREDENTIAL).build()
                .authenticate(signal, activity.mainExecutor, object : BiometricPrompt.AuthenticationCallback() {
                    override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                        if (owner !== this@MemberGate || ticket !== request || cancellation !== signal || approvalTime != null) return
                        if (result.authenticationType != BiometricPrompt.AUTHENTICATION_RESULT_TYPE_DEVICE_CREDENTIAL ||
                            !authority.live(request)) return lock()
                        approvalTime = SystemClock.elapsedRealtime()
                        // The credential window may send success just before restoring focus.
                        // Do not retain approval until a later, unrelated foreground visit.
                        main.postDelayed(returnDeadline, 1500L)
                        resume()
                    }
                    override fun onAuthenticationError(code: Int, message: CharSequence) {
                        if (owner !== this@MemberGate || ticket !== request || cancellation !== signal || approvalTime != null) return
                        lock()
                        if (code != BiometricPrompt.BIOMETRIC_ERROR_USER_CANCELED &&
                            code != BiometricPrompt.BIOMETRIC_ERROR_CANCELED) error = Failure.local("session.locked")
                    }
                })
        } catch (_: RuntimeException) {
            lock()
            error = Failure.local("app.unexpected")
        }
    }

    fun focus(value: Boolean) { focused = value; resume() }
    fun top(value: Boolean) { top = value; resume() }
    fun leave() {
        updateForeground(false)
        lock()
    }

    fun pause() {
        updateForeground(false)
        if (cancellation == null) lock()
        // Only the system credential request may survive loss of top focus.
        // It has no open space, cannot publish and is bounded by the original deadline.
    }

    fun resume() {
        val regained = !foreground
        updateForeground(nativeForeground())
        if (!foreground) return pause()
        refresh()
        if (owner != null && owner !== this) owner?.lock()
        if (regained && ticket == null) {
            ready = false
            reload()
        }
        val request = ticket ?: return
        if (!deviceReady() || !authority.live(request)) return lock()
        val approvedAt = approvalTime ?: return
        if (SystemClock.elapsedRealtime() - approvedAt !in 0L until 1500L) return lock()
        main.removeCallbacks(returnDeadline)
        approvalTime = null
        cancellation = null
        if (!authority.approve(request)) return lock()
        val context = activity.applicationContext
        worker.execute {
            val member = runCatching {
                check(foreground && deviceReady() && authority.live(request))
                MemberStore.open(context, request.slot, request.create, {
                    check(foreground && deviceReady() && authority.live(request))
                }) { commit ->
                    authority.publish(request, { foreground && deviceReady() }, commit)
                }
            }.getOrNull()
            main.post {
                if (ticket !== request || !foreground || !deviceReady() || member == null ||
                    !authority.deliver(request)) {
                    worker.execute { member?.close() }
                    if (ticket === request) {
                        lock()
                        if (member == null) error = Failure.local("storage.failed")
                    }
                } else {
                    opened = member
                    existing = existing + request.slot
                    reload()
                    busy = false
                    active = request.slot
                    schedule()
                }
            }
        }
    }

    val dailyEpoch get() = checkNotNull(ticket).epoch
    fun readDraft(epoch: Long, deliver: (Result<WeightDraft?>) -> Unit) = readWeight(epoch, { draft() }, deliver)

    fun beginDraft(epoch: Long, record: String?, unit: WeightUnit, day: LocalDate?, deliver: (Result<WeightDraft>) -> Unit) =
        writeWeight(epoch, { beginDraft(record, unit, day) }, deliver)

    fun persistDraft(epoch: Long, draft: WeightDraft, deliver: (Result<WeightDraft>) -> Unit) =
        writeWeight(epoch, { saveDraft(draft) }, deliver)

    fun discardDraft(epoch: Long, draft: WeightDraft, deliver: (Result<Unit>) -> Unit) =
        writeWeight(epoch, { discard(draft) }, deliver)

    fun weightRows(epoch: Long, from: LocalDate, through: LocalDate, voids: Boolean, deliver: (Result<List<WeightVersion>>) -> Unit) =
        readWeight(epoch, { rows(from, through, voids) }, deliver)

    fun weightHistory(epoch: Long, record: String, deliver: (Result<List<WeightVersion>>) -> Unit) =
        readWeight(epoch, { history(record) }, deliver)

    fun changeWeight(epoch: Long, command: WeightChange, deliver: (Result<WeightVersion>) -> Unit) =
        writeWeight(epoch, { change(command) }, deliver)

    fun readHome(epoch: Long, deliver: (Result<HomePreferences>) -> Unit) =
        scoped(epoch, { member, _ -> member.readHome { read() } }, deliver)

    fun beginHome(epoch: Long, deliver: (Result<HomeDraft>) -> Unit) =
        writeHome(epoch, { begin() }, deliver)

    fun editHome(epoch: Long, draft: HomeDraft, deliver: (Result<HomeDraft>) -> Unit) =
        writeHome(epoch, { edit(draft) }, deliver)

    fun discardHome(epoch: Long, draft: HomeDraft, deliver: (Result<HomePreferences>) -> Unit) =
        writeHome(epoch, { discard(draft); read() }, deliver)

    fun saveHome(epoch: Long, draft: HomeDraft, deliver: (Result<HomePreferences>) -> Unit) =
        writeHome(epoch, { save(draft); read() }, deliver)

    private fun <T> writeHome(epoch: Long, write: HomeRepository.() -> T, deliver: (Result<T>) -> Unit) =
        authorizedWrite(epoch, { member, live -> member.writeHome(live, write) }, deliver)

    private fun <T> readWeight(epoch: Long, read: WeightRepository.() -> T, deliver: (Result<T>) -> Unit) =
        scoped(epoch, { member, _ -> member.readWeight(read) }, deliver)

    private fun <T> writeWeight(epoch: Long, write: WeightRepository.() -> T, deliver: (Result<T>) -> Unit) =
        authorizedWrite(epoch, { member, live -> member.writeWeight(live, write) }, deliver)

    private fun <T> authorizedWrite(epoch: Long, write: (OpenMember, () -> Boolean) -> T,
                                    deliver: (Result<T>) -> Unit) =
        scoped(epoch, { member, request ->
            val foregroundAllowed = { foreground && deviceReady() }
            authority.commit(request, foregroundAllowed) {
                write(member) { foregroundAllowed() && authority.active(request) }
            }
        }, deliver)

    private fun <T> scoped(epoch: Long, work: (OpenMember, Ticket) -> T, deliver: (Result<T>) -> Unit) {
        val request = ticket?.takeIf { it.epoch == epoch } ?: return
        val member = opened ?: return
        if (!foreground || !deviceReady() || !authority.active(request)) return lock()
        worker.execute {
            if (!foreground || !deviceReady() || !authority.active(request)) return@execute
            val result = try {
                Result.success(work(member, request))
            } catch (failure: LocalFailure) {
                Result.failure(failure)
            } catch (_: Exception) {
                Result.failure(LocalFailure(Failure.local("storage.failed")))
            }
            main.post {
                if (ticket !== request || owner !== this || opened !== member) return@post
                if (!foreground || !deviceReady() || !authority.active(request)) return@post lock()
                deliver(result)
            }
        }
    }

    fun touch() {
        val current = ticket
        if (current == null) {
            // A tap can return focus to the split-screen pane. Re-evaluate
            // without opening a member, extending a lease or launching a prompt.
            if (!foreground && nativeForeground()) resume()
            return
        }
        if (active == null) return
        if (!foreground || !deviceReady() || !authority.touch(current)) lock() else schedule()
    }

    private fun schedule() {
        main.removeCallbacks(timeout)
        main.postDelayed(timeout, 900_000)
    }

    fun lock() {
        cancelExperiment()
        if (active != null) {
            activity.window.decorView.alpha = 0f
            activity.window.decorView.importantForAccessibility =
                android.view.View.IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        }
        ticket?.let(authority::revoke)
        ticket = null
        if (owner === this) owner = null
        if (busy && cancellation == null && !destroyed) {
            ready = false
            reload()
        }
        val signal = cancellation
        cancellation = null
        main.removeCallbacks(returnDeadline)
        approvalTime = null
        busy = false
        active = null
        main.removeCallbacks(timeout)
        signal?.cancel()
        val prior = opened
        opened = null
        if (prior != null) worker.execute { prior.close() }
    }

    fun destroy() {
        destroyed = true
        lock()
        activity.unregisterReceiver(screen)
    }
}
