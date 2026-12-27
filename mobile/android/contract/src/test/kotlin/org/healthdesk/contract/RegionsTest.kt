package org.healthdesk.contract

import org.junit.Assert.*
import org.junit.Test

class RegionsTest {
    @Test fun resizeAndOcclusion() {
        repeat(20) {
            for (w in listOf(599,600,839,840,960,1200)) {
                val safe = Pane(20, 30, w - 40, 700)
                assertEquals(listOf(safe), regions(safe, emptyList(), 12))
                val split = regions(safe, listOf(Hinge(true,w/2,w/2), Hinge(false,360,370)),12)
                assertEquals(4, split.size)
                split.forEach {
                    assertTrue(it.x >= w/2+12 || it.x+it.width <= w/2-12)
                    assertTrue(it.y >= 382 || it.y+it.height <= 348)
                    assertTrue(it.x >= 20 && it.y >= 30 && it.y+it.height <= 730)
                }
                assertTrue(regions(safe, listOf(Hinge(true,12,5)),12).isEmpty())
            }
        }
    }
}
