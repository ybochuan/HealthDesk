package org.healthdesk.preview

import android.app.KeyguardManager
import android.content.*
import android.hardware.biometrics.BiometricManager.Authenticators.DEVICE_CREDENTIAL
import android.hardware.biometrics.BiometricPrompt
import android.os.*
import androidx.activity.ComponentActivity
import androidx.compose.runtime.*
import androidx.lifecycle.Lifecycle
import org.healthdesk.contract.Failure
import org.healthdesk.contract.LeaseArbiter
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
        if (!ready || busy || active != null || !foreground) return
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
        foreground = false
        lock()
    }

    fun pause() {
        foreground = false
        if (cancellation == null) lock()
        // Only the system credential request may survive loss of top focus.
        // It has no open space, cannot publish and is bounded by the original deadline.
    }

    fun resume() {
        val regained = !foreground
        foreground = focused && top && activity.lifecycle.currentState == Lifecycle.State.RESUMED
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

    fun touch() {
        val current = ticket ?: return
        if (active == null) return
        if (!foreground || !deviceReady() || !authority.touch(current)) lock() else schedule()
    }

    private fun schedule() {
        main.removeCallbacks(timeout)
        main.postDelayed(timeout, 900_000)
    }

    fun lock() {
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
