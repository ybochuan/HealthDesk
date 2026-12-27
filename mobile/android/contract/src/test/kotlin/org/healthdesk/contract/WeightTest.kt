package org.healthdesk.contract

import java.time.Instant
import org.junit.Assert.*
import org.junit.Test

class WeightTest {
    private fun sample(value: String = "60125.00", id: String = "record-01", revision: Long = 1) =
        ScaleFixture("demo-01", "weight-01", id, revision, value, "g", Instant.parse("2026-02-12T01:02:03Z"))

    @Test fun golden() {
        assertEquals("ef4402a63101216bec3462114bdf58c068c4861a6c981d87182b919eb91598b6", sample().digest())
        assertNotEquals(sample().digest(), sample("60125.0").digest())
        assertFalse(sample().canonical().contains("member"))
    }

    @Test fun strict() {
        for (v in listOf("01", "1e0", "0.", "-1", "1.2345678901", "NaN"))
            assertThrows(IllegalArgumentException::class.java) { sample(v) }
        assertThrows(IllegalArgumentException::class.java) { sample(id = "invalid\"") }
        assertThrows(IllegalArgumentException::class.java) { sample(revision = 9007199254740992L) }
    }

    @Test fun receipt() {
        val k = ReceiptKey("a".repeat(32), 1, "weight-01", sample().digest())
        fun check(other: ReceiptKey?, code: Int, status: String, live: Boolean = true) =
            k.resolve(ReceiptState.UNKNOWN, other, k, live, code, status)
        assertEquals(ReceiptState.PENDING, check(k, 202, "pending"))
        assertEquals(ReceiptState.REJECTED, check(k, 200, "rejected"))
        assertEquals(ReceiptState.COMMITTED, check(k, 200, "committed"))
        for (x in listOf(null, k.copy(generation = 3), k.copy(batch = "other"),
            k.copy(binding = "b".repeat(32)), k.copy(digest = sample("60").digest())))
            assertEquals(ReceiptState.UNKNOWN, check(x, 200, "committed"))
        assertEquals(ReceiptState.UNKNOWN, check(k, 202, "committed"))
        assertEquals(ReceiptState.UNKNOWN, check(k, 200, "committed", false))
        assertEquals(ReceiptState.COMMITTED, k.resolve(ReceiptState.COMMITTED, k, k, true, 202, "pending"))
    }
}
