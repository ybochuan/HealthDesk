package org.healthdesk.hk3

import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.*
import org.junit.Test

class CatalogTest {
    private val ctx = InstrumentationRegistry.getInstrumentation().targetContext
    @Test fun exactDesktopFixture() {
        val data = loadBook(ctx, Pack.SAMPLE)
        assertEquals(34, data.entries.size)
        assertEquals(8, data.domains.size)
        assertEquals(34, data.sources.size)
        assertEquals(33, data.entries.count { it.kind == "metric" })
        assertEquals(setOf("temp","urine-sg"), data.entries.filter { it.sections.isEmpty() }.map { it.id }.toSet())
        assertEquals(89, data.entries.sumOf { it.sections.size })
        assertTrue(data.entries.none { it.lookup.contains("腋温") })
        for (q in listOf("ＢＰ","xueya","血压")) assertTrue(data.find(q).any { it.id == "bp" })
        assertEquals(listOf("demo-privacy"), data.find("样例").map { it.id })
        assertTrue(data.find(" ").isEmpty())
        assertTrue(data.find("%").isEmpty())
        assertTrue(data.find("bp","unknown").isEmpty())
        val base = loadBook(ctx, Pack.BASE)
        assertEquals(data.entries.filter { it.kind == "metric" }, base.entries)
        assertTrue(base.find("样例").isEmpty())
    }

    @Test fun corruptAndWrongVariant() {
        val bytes = ctx.assets.open("synthetic.sqlite").use { it.readBytes() }
        assertThrows(IllegalArgumentException::class.java) { verify(bytes, Pack.BASE) }
        bytes[60] = (bytes[60].toInt() xor 1).toByte()
        assertThrows(IllegalArgumentException::class.java) { verify(bytes, Pack.SAMPLE) }
        assertThrows(IllegalArgumentException::class.java) { verify(byteArrayOf(), Pack.SAMPLE) }
    }
}
