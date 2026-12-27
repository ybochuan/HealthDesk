package org.healthdesk.preview

import android.content.ContextWrapper
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.io.IOException
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

/** Run with a freshly authenticated synthetic device credential. No substitute keys. */
class TransactionTest {
    private val app = InstrumentationRegistry.getInstrumentation().targetContext
    private fun isolated() = object : ContextWrapper(app) {
        val dir = File(app.noBackupFilesDir, UUID.randomUUID().toString()).apply { check(mkdir()) }
        override fun getNoBackupFilesDir() = dir
    }
    private fun rejected(action: () -> Unit) = assertTrue(runCatching(action).isFailure)

    @Test fun interruptAndReconcile() {
        for (step in MemberStore.Step.entries) {
            val context = isolated()
            var reached = false
            rejected {
                MemberStore.open(context, Slot.A, true, {
                    if (it == step) {
                        reached = true
                        throw IOException()
                    }
                }) { it() }.close()
            }
            assertTrue(step.name, reached)
            val published = step == MemberStore.Step.PUBLISHED
            assertEquals(published, MemberStore.exists(context, Slot.A))
            MemberStore.open(context, Slot.A, !published, {}) { it() }.use { member ->
                rejected { MemberStore.open(context, Slot.A, true, {}) { it() }.close() }
                MemberStore.open(context, Slot.A, false, {}) { fail() }.use {
                    assertEquals(member.spaceId, it.spaceId)
                }
            }
        }
    }

    @Test fun snapshotAndRestore() {
        val context = isolated()
        val backup = Snapshot(context)
        val password = "synthetic-only-合成".toByteArray()
        MemberStore.open(context, Slot.A, true, {}) { it() }.use { source ->
            val original = backup.create(source, password, {}) { it() }
            for (step in Snapshot.Step.entries) {
                var reached = false
                rejected {
                    backup.create(source, password, {
                        if (it == step) {
                            reached = true
                            throw IOException()
                        }
                    }) { it() }
                }
                assertTrue(reached)
                Snapshot(context).reconcile(original, password)
            }
            rejected { backup.restore(original, password, Slot.A, {}) { it() }.close() }
            rejected { backup.restore(original, "bad".toByteArray(), Slot.B, {}) { it() }.close() }
            assertFalse(MemberStore.exists(context, Slot.B))
            backup.restore(original, password, Slot.B, {}) { it() }.use {
                assertNotEquals(source.spaceId, it.spaceId)
                it.verifyEmptyScope()
            }
        }
    }
}
