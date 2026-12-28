package org.healthdesk.preview

import android.content.pm.ApplicationInfo
import android.system.Os
import android.system.OsConstants
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.*
import org.junit.Test
import java.security.SecureRandom
import java.util.UUID

class StorageTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext

    @Test fun cipherRoundTripAndIsolation() {
        System.loadLibrary("sqlcipher")
        val page = Os.sysconf(OsConstants._SC_PAGESIZE)
        assertTrue(page == 4096L || page == 16384L)
        assertEquals(0, context.applicationInfo.flags and ApplicationInfo.FLAG_ALLOW_BACKUP)
        val id = "SYNTHETIC-" + UUID.randomUUID()
        val file = context.noBackupFilesDir.resolve("$id.db")
        val key = ByteArray(32).also(SecureRandom()::nextBytes)
        fun open(create: Boolean, expected: String, bytes: ByteArray) =
            MemberStore.attach(context, file.absolutePath, Slot.A, expected, bytes, create)
        val outside = context.cacheDir.resolve("outside-" + UUID.randomUUID())
        assertTrue(runCatching {
            MemberStore.attach(context, outside.absolutePath, Slot.A, id, key.copyOf(), true).close()
        }.isFailure)
        assertFalse(outside.exists())
        val link = context.noBackupFilesDir.resolve("link-" + UUID.randomUUID())
        Os.symlink(outside.path, link.path)
        assertTrue(runCatching {
            MemberStore.attach(context, link.absolutePath, Slot.A, id, key.copyOf(), true).close()
        }.isFailure)
        assertFalse(outside.exists())
        val copy = key.copyOf()
        open(true, id, copy).use { assertEquals(id, it.spaceId) }
        assertTrue(copy.all { it == 0.toByte() })
        open(false, id, key.copyOf()).close()
        assertTrue(runCatching { open(false, "other", key.copyOf()).close() }.isFailure)
        assertTrue(runCatching { open(false, id, ByteArray(32)).close() }.isFailure)
        val retained = key.copyOf()
        open(false, id, key).close()
        val damaged = context.noBackupFilesDir.resolve("damaged-" + UUID.randomUUID())
        val broken = file.readBytes().apply { this[32] = (this[32].toInt() xor 1).toByte() }
        damaged.writeBytes(broken)
        assertTrue(runCatching {
            MemberStore.attach(context, damaged.absolutePath, Slot.A, id, retained, false).close()
        }.isFailure)
        assertArrayEquals(broken, damaged.readBytes())
        assertTrue(file.isFile)
        file.parentFile!!.listFiles()!!.filter { it.name.startsWith(file.name) }.forEach {
            assertFalse(String(it.readBytes(), Charsets.ISO_8859_1).contains(id))
        }
    }
}
