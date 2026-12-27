package org.healthdesk.contract

import org.junit.Assert.*
import org.junit.Test

class FailureTest {
    @Test fun closedCatalog() {
        assertEquals(104, catalog.size)
        catalog.forEach { (code, item) ->
            assertEquals(item, Failure.local(code).definition)
            assertTrue(item.en.isNotBlank() && item.zh.isNotBlank())
        }
        for (error in listOf(Failure.r0("user-sentinel"), Failure.r3("session.locked"),
            Failure.local("user-sentinel"))) {
            assertEquals("app.unexpected", error.definition.code)
            assertTrue(error.diagnostic().matches(Regex("v1 app[.]unexpected [a-f0-9-]{36}")))
            assertFalse(error.text(true).contains("sentinel"))
        }
        assertEquals("input.invalid", Failure.r0("TIME").definition.code)
        assertEquals("device.scopeDenied", Failure.r3("device.scopeDenied").definition.code)
    }

    @Test fun unsignedGeneration() {
        for (value in listOf(1L, 2147483647L, 2147483648L, 4294967295L))
            assertEquals(value, parseGeneration(value.toString()))
        for (bad in listOf("4294967296","0","-1","1.0","01","\"1\"","1e0","+1"," 1"))
            assertThrows(IllegalArgumentException::class.java) { parseGeneration(bad) }
        assertThrows(IllegalArgumentException::class.java) { nextGeneration(4294967295) }
        assertEquals(2147483648L, nextGeneration(2147483647))
    }
}
