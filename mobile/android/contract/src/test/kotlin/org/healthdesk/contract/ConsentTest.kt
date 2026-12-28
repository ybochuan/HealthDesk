package org.healthdesk.contract

import org.junit.Test
import org.junit.Assert.*
import kotlin.concurrent.thread

class ConsentTest {
    @Test fun exactStageEpochAndIdentityCanOnlyAuthorizeOnce() {
        val c = OneShotConsent()
        val p = c.preview(7L, "scope A")
        assertFalse(c.consume(p, 8L, "scope A"))
        assertFalse(c.consume(p, 7L, "scope B"))
        assertTrue(c.consume(p, 7L, "scope A"))
        assertFalse(c.consume(p, 7L, "scope A"))
        val frozen = c.preview(7L, "binding/gen/batch/digest")
        c.invalidate()
        assertFalse(c.consume(frozen, 7L, "binding/gen/batch/digest"))
        assertThrows(IllegalStateException::class.java) { c.preview(7L, "new") }
    }

    @Test fun replacementAndSimultaneousConfirmCannotReplayOldPreview() {
        val consent = OneShotConsent()
        val previous = consent.preview(2L, "old")
        val next = consent.preview(2L, "new")
        assertFalse(consent.consume(previous, 2L, "old"))
        val hits = java.util.concurrent.atomic.AtomicInteger()
        List(12) { thread { if(consent.consume(next, 2L, "new")) hits.incrementAndGet() } }
            .forEach { it.join() }
        assertEquals(1, hits.get())
    }
}