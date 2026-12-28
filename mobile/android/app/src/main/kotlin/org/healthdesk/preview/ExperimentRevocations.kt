package org.healthdesk.preview

/**
 * One revocation slot for all experiments. Legacy M4/M5 registration and disposal
 * semantics are unchanged when no exclusive claim exists. An exclusive claim can
 * never replace an existing owner, and only its exact token can release it.
 */
internal class ExperimentRevocations {
    internal class Claim internal constructor()
    private class Entry(val claim: Claim?, val revoke: () -> Unit)
    private val monitor = Any()
    private var active: Entry? = null
    private var retiring = false
    private var failed = false

    fun legacy(revoke: (() -> Unit)?): Boolean = synchronized(monitor) {
        if (retiring || failed || active?.claim != null) false
        else {
            active = revoke?.let { Entry(null, it) }
            true
        }
    }

    fun claim(revoke: () -> Unit): Claim? = synchronized(monitor) {
        if (active != null || retiring || failed) null
        else Claim().also { active = Entry(it, revoke) }
    }

    /** A foreground entry is either owned by an exact token or disposed before
     * it can do work. Never run cleanup under the slot lock. */
    fun claimOrDispose(admitted: Boolean, revoke: () -> Unit): Claim? {
        val token = if (admitted) claim(revoke) else null
        if (token == null) {
            try { revoke() }
            catch (_: Exception) { synchronized(monitor) { failed = true } }
        }
        return token
    }

    private fun retire(expected: Claim?, exact: Boolean): Boolean {
        val entry = synchronized(monitor) {
            val current = active ?: return false
            if (exact && current.claim !== expected) return false
            active = null
            retiring = true
            current
        }
        // Never hold the slot lock across external cleanup. Other callers can
        // observe retirement immediately, but cannot acquire another experiment.
        var completed = false
        try {
            entry.revoke()
            completed = true
        } catch (_: Exception) {
            // Cleanup failure must not prevent the member lock from finishing.
            // This slot remains unavailable rather than granting new authority.
        } finally {
            synchronized(monitor) {
                retiring = false
                if (!completed) failed = true
            }
        }
        return true
    }

    fun cancel() = retire(null, false)
    fun release(claim: Claim) = retire(claim, true)
}
