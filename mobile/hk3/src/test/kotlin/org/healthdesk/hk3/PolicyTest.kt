package org.healthdesk.hk3

import org.junit.Assert.*
import org.junit.Test

class PolicyTest {
    @Test fun literalOnly() {
        assertEquals("bp", term(" ＢＰ "))
        for (bad in listOf("", "  ", "%", "_", "*", "\u0000bp", "x".repeat(129))) assertNull(term(bad))
    }
    @Test fun withdrawalAndFallback() {
        val policy = Policy()
        assertEquals(Pack.SAMPLE, policy.selected())
        policy.withdraw(Pack.SAMPLE)
        assertNull(policy.selected())
        assertFalse(policy.fallback(Pack.SAMPLE))
        assertTrue(policy.fallback(Pack.BASE))
        assertEquals(Pack.BASE, policy.selected())
        policy.withdrawVersion(1)
        assertNull(policy.selected())
        assertFalse(policy.fallback(Pack.BASE))
    }
    @Test fun revokedBeforeSelection() {
        val policy = Policy()
        policy.withdraw(Pack.BASE)
        assertEquals(Pack.SAMPLE, policy.selected())
        assertFalse(policy.fallback(Pack.BASE))
    }
}
