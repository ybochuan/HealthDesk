package org.healthdesk.contract

import org.junit.Assert.*
import org.junit.Test

class PanesTest {
    @Test fun flatAndBook() {
        assertEquals(listOf(Pane(0, 0, 360, 800)), panes(360, 800, null, 12))
        assertEquals(listOf(Pane(0, 0, 423, 600), Pane(461, 0, 423, 600)),
            panes(884, 600, Hinge(true, 435, 449), 12))
    }

    @Test fun tabletopAndResize() {
        assertEquals(listOf(Pane(0, 0, 400, 388), Pane(0, 412, 400, 388)),
            panes(400, 800, Hinge(false, 400, 400), 12))
        assertTrue(panes(320, 700, Hinge(true, 380, 380), 12).isEmpty())
    }
}
