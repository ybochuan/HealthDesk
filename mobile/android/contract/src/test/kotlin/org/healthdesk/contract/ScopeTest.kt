package org.healthdesk.contract

import org.junit.Assert.*
import org.junit.Test

class ScopeTest {
    private val owner = SpaceLease("person-a", "slot-a", 1, Mode.SELF)
    private val source = ReadScope(owner, Capture.SYSTEM, "hc-a")

    @Test fun revokedRead() {
        assertTrue(source.accepts(source, true, owner.space))
        assertFalse(source.accepts(null, true, owner.space))
        assertFalse(source.accepts(source, false, owner.space))
        assertFalse(source.accepts(source, true, "person-b"))
        for (changed in listOf(owner.copy(epoch = 2), owner.copy(slot = "slot-b"),
            owner.copy(space = "person-b"), owner.copy(mode = Mode.DELEGATE))) {
            assertFalse(source.accepts(source.copy(lease = changed), true, owner.space))
        }
        assertFalse(source.accepts(source.copy(sourceInstance = "hc-b"), true, owner.space))
    }

    @Test fun delegateManualOnly() {
        val delegate = source.copy(lease = SpaceLease("b", "b1", 2, Mode.DELEGATE))
        assertFalse(delegate.accepts(delegate, true, "b"))
        val manual = delegate.copy(capture = Capture.MANUAL, sourceInstance = "manual-b")
        assertTrue(manual.accepts(manual, false, null))
        assertFalse(manual.accepts(manual.copy(lease = owner), false, null))
    }
}
