package org.healthdesk.preview

import android.content.ContextWrapper
import android.os.Process
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.io.FileOutputStream
import java.security.KeyStore
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

private class Sandbox(name: String) : ContextWrapper(InstrumentationRegistry.getInstrumentation().targetContext) {
    private val dir = File(baseContext.noBackupFilesDir, "case-$name")
    init { check(dir.mkdir() || dir.isDirectory) }
    override fun getNoBackupFilesDir() = dir
}

class RecoveryTest {
    private val pass = "synthetic-only-合成".toByteArray()

    @Test fun missingKeyAndForeignObjects() {
        val ctx = Sandbox(UUID.randomUUID().toString())
        val root = ctx.noBackupFilesDir
        val foreign = root.resolve("pending-unrecognized").apply { writeText("fixture") }
        val id = MemberStore.open(ctx, Slot.A, true, {}) { it() }.use { it.spaceId }
        val database = root.resolve("attempt-A-$id/member.db")
        val before = database.readBytes()
        val alias = "hd.m1.wrap.A.$id"
        val keys = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        check(keys.containsAlias(alias))
        keys.deleteEntry(alias)
        for (create in listOf(false, true)) {
            assertTrue(runCatching { MemberStore.open(ctx, Slot.A, create, {}) { it() }.close() }.isFailure)
            assertArrayEquals(before, database.readBytes())
            assertFalse(keys.containsAlias(alias))
        }
        assertEquals(setOf(Slot.A) to true, MemberStore.inventory(ctx))
        assertEquals("fixture", foreign.readText())
    }

    /** Simulated preflight shortage; never fill a device or the Windows host. */
    @Test fun lowSpacePreservesPublishedSnapshot() {
        val ctx = Sandbox(UUID.randomUUID().toString())
        val root = ctx.noBackupFilesDir
        val snapshot = Snapshot(ctx)
        MemberStore.open(ctx, Slot.A, true, {}) { it() }.use { member ->
            val original = snapshot.create(member, pass, {}) { it() }
            val wire = root.resolve("backup-$original/snapshot.hdmb")
            val before = wire.readBytes()
            val files = root.list()!!.toSet()
            val shortage = object : ContextWrapper(ctx) {
                override fun getNoBackupFilesDir(): File = object : File(root.path) {
                    override fun getUsableSpace(): Long = 2L * 1024 * 1024
                }
            }
            var published = false
            var checkpoint = false
            val rejected = runCatching {
                Snapshot(shortage).create(member, pass, { checkpoint = true }) {
                    published = true
                    it()
                }
            }
            assertTrue(rejected.isFailure)
            assertFalse(checkpoint)
            assertFalse(published)
            assertEquals(files, root.list()!!.toSet())
            assertArrayEquals(before, wire.readBytes())
            snapshot.reconcile(original, pass)
            member.verifyEmptyScope()
        }
    }

    /** External driver gives every destructive interruption a fresh, test-private UUID.
     * The normal suite runs a successful publish/reopen instead. */
    @Test fun restart() {
        val args = InstrumentationRegistry.getArguments()
        val id = args.getString("caseId")?.let { UUID.fromString(it) } ?: UUID.randomUUID()
        val phase = args.getString("checkpoint") ?: "normal"
        // This separately packaged physical lab never publishes to shared media.
        check(InstrumentationRegistry.getInstrumentation().targetContext.packageName != "org.healthdesk.preview.p5device.m6" || !phase.startsWith("media-"))
        val verify = args.getString("verify") == "yes"
        val ctx = Sandbox(id.toString())
        val dir = ctx.noBackupFilesDir
        val marker = File(dir, "reached")
        val receipt = File(dir, "original")
        val snapshot = Snapshot(ctx)
        fun stop(point: String) {
            if (point != phase) return
            check(marker.createNewFile())
            FileOutputStream(marker).use { it.write(point.toByteArray()); it.fd.sync() }
            Process.killProcess(Process.myPid())
            error("unreachable")
        }
        if (verify) {
            assertEquals(phase, marker.readText())
            val published = !phase.startsWith("space-") || phase == "space-PUBLISHED"
            assertEquals(published, MemberStore.exists(ctx, Slot.A))
            if (phase.startsWith("backup-")) {
                val original = UUID.fromString(receipt.readText())
                snapshot.reconcile(original, pass)
                val targets = dir.listFiles()!!.filter { it.name.startsWith("backup-") }
                assertEquals(if (phase == "backup-PUBLISHED") 2 else 1, targets.size)
                for (target in targets) snapshot.reconcile(UUID.fromString(target.name.removePrefix("backup-")), pass)
            }
            if (phase.startsWith("media-")) {
                val original = UUID.fromString(receipt.readText())
                val expected = when (LocalTransfer.Step.valueOf(phase.removePrefix("media-"))) {
                    LocalTransfer.Step.INTENT, LocalTransfer.Step.INSERTED -> LocalTransfer.State.UNKNOWN
                    LocalTransfer.Step.BOUND, LocalTransfer.Step.SYNCED, LocalTransfer.Step.VERIFIED ->
                        LocalTransfer.State.PENDING
                    LocalTransfer.Step.VISIBLE, LocalTransfer.Step.RECEIPT -> LocalTransfer.State.PUBLISHED
                }
                repeat(2) { assertEquals(expected, LocalTransfer(ctx).reconcile(original, pass)) }
                var attempted = false
                val duplicate = runCatching {
                    LocalTransfer(ctx).export(original, pass, { attempted = true }) { it() }
                }
                assertTrue(duplicate.isFailure)
                assertFalse(attempted)
                assertEquals(expected, LocalTransfer(ctx).reconcile(original, pass))
            }
            MemberStore.open(ctx, Slot.A, !published, {}) { it() }.use { it.verifyEmptyScope() }
            assertEquals(setOf(Slot.A), MemberStore.inventory(ctx).first)
            return
        }
        check(!MemberStore.exists(ctx, Slot.A))
        MemberStore.open(ctx, Slot.A, true, { stop("space-$it") }) { it() }.use { member ->
            if (phase.startsWith("backup-") || phase.startsWith("media-")) {
                val original = snapshot.create(member, pass, {}) { it() }
                FileOutputStream(receipt).use { it.write(original.toString().toByteArray()); it.fd.sync() }
                if (phase.startsWith("media-")) {
                    LocalTransfer(ctx).export(original, pass, { stop("media-$it") }) { it() }
                } else snapshot.create(member, pass, { stop("backup-$it") }) { it() }
            }
        }
        assertEquals("normal", phase)
        MemberStore.open(ctx, Slot.A, false, {}) { fail() }.use { it.verifyEmptyScope() }
    }
}
