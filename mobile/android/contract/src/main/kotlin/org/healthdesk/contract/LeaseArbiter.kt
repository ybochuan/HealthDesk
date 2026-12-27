package org.healthdesk.contract

/** Pure ordering primitive. Each app instance keeps its arbiter private.
 * Identity (never the public slot value) authorizes transitions. */
class LeaseArbiter<S>(private val clock: () -> Long) {
    class Request<S> internal constructor(val slot: S, val create: Boolean, val epoch: Long)
    private enum class Stage { PROMPT, OPENING, PUBLISHED, ACTIVE }
    private var current: Request<S>? = null
    private var stage = Stage.PROMPT
    private var deadline = 0L
    private var last = 0L
    private var epoch = 0L

    @Synchronized fun begin(slot: S, create: Boolean): Request<S> {
        check(current == null)
        val now = clock()
        check(now >= last)
        last = now
        deadline = Math.addExact(now, 90_000L)
        stage = Stage.PROMPT
        epoch = Math.incrementExact(epoch)
        return Request(slot, create, epoch).also { current = it }
    }

    @Synchronized fun revoke(ticket: Request<S>) {
        if (current === ticket) current = null
    }

    @Synchronized fun live(ticket: Request<S>): Boolean {
        if (current !== ticket) return false
        val now = clock()
        if (now < last || now >= deadline) {
            current = null
            return false
        }
        last = now
        return true
    }

    @Synchronized fun approve(ticket: Request<S>): Boolean {
        if (!live(ticket) || stage != Stage.PROMPT) return false
        stage = Stage.OPENING
        return true
    }

    /** Only the no-replace filesystem publication belongs in this critical section. */
    @Synchronized fun publish(ticket: Request<S>, foreground: () -> Boolean, commit: () -> Unit) {
        check(ticket.create && stage == Stage.OPENING && foreground() && live(ticket))
        stage = Stage.PUBLISHED
        try { commit() } catch (e: Throwable) {
            current = null
            throw e
        }
    }

    @Synchronized fun deliver(ticket: Request<S>): Boolean {
        if (!live(ticket) || stage != (if (ticket.create) Stage.PUBLISHED else Stage.OPENING)) return false
        deadline = Math.addExact(last, 900_000L)
        stage = Stage.ACTIVE
        return true
    }

    @Synchronized fun active(ticket: Request<S>): Boolean = live(ticket) && stage == Stage.ACTIVE

    /** The short local transaction and revocation have one ordering. */
    @Synchronized fun <T> commit(ticket: Request<S>, foreground: () -> Boolean, write: () -> T): T {
        check(active(ticket) && foreground())
        return write()
    }

    @Synchronized fun touch(ticket: Request<S>): Boolean {
        if (!live(ticket) || stage != Stage.ACTIVE) return false
        deadline = Math.addExact(last, 900_000L)
        return true
    }
}
