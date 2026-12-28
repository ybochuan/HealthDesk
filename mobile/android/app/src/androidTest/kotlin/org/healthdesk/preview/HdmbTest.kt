package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.*
import org.junit.Test

class HdmbTest {
    @Test fun exactFixtureAndDamage() {
        val password = "synthetic-only-合成".toByteArray()
        val env = InstrumentationRegistry.getInstrumentation()
        val wire = Hdmb.seal(password, "m0-synthetic", java.time.Instant.parse("2026-12-26T00:00:00.000Z"))
        Hdmb.verify(wire, password)
        val reference = env.context.assets.open("m0.b64").bufferedReader().use { it.readText().trim() }
        Hdmb.verify(java.util.Base64.getDecoder().decode(reference), password)
        assertFalse(wire.contentEquals(Hdmb.seal(password, "m0-synthetic", java.time.Instant.parse("2026-12-26T00:00:00.000Z"))))
        assertTrue(runCatching { Hdmb.verify(wire, "wrong".toByteArray()) }.isFailure)
        val split = 60 + java.nio.ByteBuffer.wrap(wire).getInt(56)
        val first = wire.copyOfRange(56, split)
        val last = wire.copyOfRange(split, wire.size)
        val header = wire.copyOf(56)
        for (bad in listOf(header + last, header + first, header + last + first, header + first + first + last,
            wire + 1.toByte(), wire.copyOf(wire.size-1),
            wire.clone().apply { this[5] = 2 }, wire.clone().apply { this[14] = 1 },
            wire.clone().apply { this[lastIndex] = (last().toInt() xor 1).toByte() })) {
            assertTrue(runCatching { Hdmb.verify(bad, password) }.isFailure)
        }
        // Test-only encrypted bytes for reverse verification by the frozen Python reader.
        env.targetContext.noBackupFilesDir.resolve("interop.b64")
            .writeText(java.util.Base64.getEncoder().encodeToString(wire))
    }
}
