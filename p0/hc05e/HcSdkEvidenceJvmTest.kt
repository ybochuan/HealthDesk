package org.healthdesk.preview
import java.time.Instant
import org.junit.Test
import org.junit.Assert.*
class HcSdkEvidenceTest {
    private val from=Instant.parse("2026-11-01T04:00:00Z")
    private val today=Instant.parse("2026-11-02T05:00:00Z")
    private val until=today.plusSeconds(600)
    @Test fun closingDayIntersection() {
        val late=sdkStepIndex(today.minusSeconds(600),until,from,until,today)!!
        assertEquals(today.minusSeconds(600).toEpochMilli(),late.start)
        assertEquals(today.toEpochMilli(),late.end)
        assertFalse(late.keepRaw)
    }
    @Test fun openingDayIntersection() {
        val early=sdkStepIndex(from.minusSeconds(60),from.plusSeconds(60),from,until,today)!!
        assertEquals(from.toEpochMilli(),early.start)
        assertEquals(from.plusSeconds(60).toEpochMilli(),early.end)
        assertFalse(early.keepRaw)
    }
    @Test fun wholeAndOutside() {
        assertNull(sdkStepIndex(today,until,from,until,today))
        assertNull(sdkStepIndex(from.minusSeconds(60),from,from,until,today))
        assertNull(sdkStepIndex(today.minusSeconds(1),today.minusSeconds(2),from,until,today))
        assertTrue(sdkStepIndex(from,today,from,until,today)!!.keepRaw)
        assertNull(sdkStepIndex(from.plusNanos(100),from.plusNanos(900_000),from,until,today))
    }
    @Test fun actualUntilBounds() {
        val end=today.minusSeconds(10)
        val p=sdkStepIndex(from,today,from,end,today)!!
        assertEquals(end.toEpochMilli(),p.end)
        assertFalse(p.keepRaw)
    }
    @Test fun compareOnlyClientIdentity() {
        assertNull(sdkComparableVersion(null,42))
        assertNull(sdkComparableVersion(" ",42))
        assertNull(sdkComparableVersion("x",0))
        assertNull(sdkComparableVersion("x",-1))
        assertEquals(42L,sdkComparableVersion("x",42))
    }
}
