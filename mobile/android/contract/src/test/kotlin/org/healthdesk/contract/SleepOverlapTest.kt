package org.healthdesk.contract

import java.time.Instant
import org.junit.Assert.*
import org.junit.Test

class SleepOverlapTest {
    @Test fun intervalsTouchContainAndNest() {
        fun at(n:Int)=Instant.EPOCH.plusMillis(n.toLong())
        fun hits(a:Int,b:Int,c:Int,d:Int)=SleepRules.overlaps(at(a),at(b),at(c),at(d))
        assertFalse(hits(0,4,4,8));assertFalse(hits(4,8,0,4))
        assertTrue(hits(0,4,0,4));assertTrue(hits(1,2,0,4));assertTrue(hits(0,4,3,8))
        assertThrows(IllegalArgumentException::class.java){ hits(4,4,3,8) }
    }
}
