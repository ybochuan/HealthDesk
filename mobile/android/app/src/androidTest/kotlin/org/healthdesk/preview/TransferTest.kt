package org.healthdesk.preview

import android.app.Activity
import android.content.ContextWrapper
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.activity.result.contract.ActivityResultContracts
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.util.UUID
import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.TimeUnit
import org.junit.Assert.*
import org.junit.Test

class TransferTest {
    private val device = InstrumentationRegistry.getInstrumentation().targetContext
    private val password = "synthetic-only-合成".toByteArray()
    private val sandbox = object : ContextWrapper(device) {
        val folder = File(device.noBackupFilesDir, "test-${UUID.randomUUID()}").apply { check(mkdir()) }
        override fun getNoBackupFilesDir() = folder
    }

    @Test fun pickerBoundary() {
        val transfer = LocalTransfer(sandbox)
        val name = "HealthDesk-${UUID.randomUUID()}.hdmb"
        val authority = "com.android.externalstorage.documents"
        val doc = "primary:Download/HealthDesk/$name"
        val valid = DocumentsContract.buildDocumentUri(authority, doc)
        assertEquals(doc, transfer.checkDocument(valid))
        for (bad in listOf(
            DocumentsContract.buildDocumentUri("cloud.example", doc),
            DocumentsContract.buildTreeDocumentUri(authority, doc),
            DocumentsContract.buildDocumentUri(authority, doc.replace("primary:", "removable:")),
            DocumentsContract.buildDocumentUri(authority, doc.replace("Download/", "Pictures/")),
            DocumentsContract.buildDocumentUri(authority, doc.replace(name, "../$name")),
            DocumentsContract.buildDocumentUri(authority, doc.replace(name, "other/$name")),
            Uri.parse("file:///Download/HealthDesk/$name"), Uri.parse("$valid?x=y"))) {
            assertTrue(runCatching { transfer.checkDocument(bad) }.isFailure)
        }
        assertTrue(runCatching { transfer.stage(Intent().setData(valid), password) }.isFailure)
        assertFalse(MemberStore.exists(sandbox, Slot.A))
    }

    @Test fun primaryVolumeRoundTrip() {
        // Explicit opt-in for actual synthetic Downloads writes on a disposable emulator.
        val args = InstrumentationRegistry.getArguments()
        val mode = args.getString("transfer") ?: "private"
        val transfer = LocalTransfer(sandbox)
        if (mode == "receive") {
            val results = ArrayBlockingQueue<Intent>(1)
            ActivityScenario.launch(MainActivity::class.java).use { scenario ->
                scenario.onActivity { activity ->
                    val choice = activity.activityResultRegistry.register("synthetic-choice",
                        ActivityResultContracts.StartActivityForResult()) { result ->
                        if (result.resultCode == Activity.RESULT_OK) result.data?.let { results.offer(it) }
                        else results.offer(Intent())
                    }
                    choice.launch(transfer.picker())
                }
                val chosen = checkNotNull(results.poll(30, TimeUnit.SECONDS))
                assertTrue(runCatching { transfer.stage(chosen, "wrong".toByteArray()) }.isFailure)
                assertFalse(MemberStore.exists(sandbox, Slot.B))
                assertTrue(sandbox.folder.list()!!.isEmpty())
                val staged = transfer.stage(chosen, password)
                assertFalse(MemberStore.exists(sandbox, Slot.B))
                assertTrue(sandbox.folder.list()!!.isEmpty())
                val restored = staged.confirm(sandbox, password, Slot.B, {}) { it() }.use {
                    it.verifyEmptyScope()
                    it.spaceId
                }
                assertTrue(runCatching { staged.confirm(sandbox, password, Slot.A, {}) { it() }.close() }.isFailure)
                assertFalse(MemberStore.exists(sandbox, Slot.A))
                MemberStore.open(sandbox, Slot.B, false, {}) { fail() }.use {
                    assertEquals(restored, it.spaceId)
                    assertNotEquals(staged.id.toString(), it.spaceId)
                }
            }
            return
        }
        val id = MemberStore.open(sandbox, Slot.A, true, {}) { it() }.use {
            Snapshot(sandbox).create(it, password, {}) { publish -> publish() }
        }
        assertEquals(LocalTransfer.State.UNKNOWN, transfer.reconcile(id, password))
        if (mode == "private") {
            val wire = Snapshot(sandbox).verifiedWire(id, password)
            assertEquals(id.toString(), Hdmb.verify(wire, password))
            return
        }
        check(mode == "send")
        transfer.export(id, password, {}) { it() }
        assertEquals(LocalTransfer.State.PUBLISHED, LocalTransfer(sandbox).reconcile(id, password))
        assertTrue(runCatching { transfer.export(id, password, {}) { it() } }.isFailure)
        device.noBackupFilesDir.resolve("synthetic-transfer").writeText(id.toString())
    }
}
