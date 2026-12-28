package org.healthdesk.contract

import org.junit.Test
import org.junit.Assert.*

class PairRecoveryTest {
    @Test fun recoveryIsBoundedByOriginalChallengeAndOnce() {
        val first=PairRecoveryWindow(1000,300,3000,301000)
        assertTrue(first.available(62999))
        assertFalse(first.available(63000))
        assertFalse(first.consume(63000))
        val short=PairRecoveryWindow(1000,20,3000,301000)
        assertFalse(short.consume(21000))
        val window=PairRecoveryWindow(1000,300,3000,18000)
        assertTrue(window.consume(17999))
        assertFalse(window.consume(17999))
        assertFalse(window.available(17999))
    }

    @Test fun noRecoveryAfterInvalidationOrBackwardsMonotonicTime() {
        val closed=PairRecoveryWindow(500,10,700,12000)
        closed.invalidate()
        assertFalse(closed.consume(701))
        val backwards=PairRecoveryWindow(500,10,700,12000)
        assertFalse(backwards.consume(699))
        assertFalse(backwards.consume(701))
    }
}