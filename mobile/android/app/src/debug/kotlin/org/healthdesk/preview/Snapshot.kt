package org.healthdesk.preview

import android.content.Context
import android.system.Os
import android.system.OsConstants
import java.io.File
import java.io.FileOutputStream
import java.security.MessageDigest
import java.util.UUID

/** Private preview only. A local snapshot never implies exported or transferred. */
internal class Snapshot(private val context: Context) {
    enum class Step { INTENT, WRITTEN, VERIFIED, PUBLISHED }
    private val root = context.noBackupFilesDir
    private fun sync(directory: File) {
        val fd = Os.open(directory.path, OsConstants.O_RDONLY, 0)
        try { Os.fsync(fd) } finally { Os.close(fd) }
    }

    private fun durable(file: File, bytes: ByteArray) {
        check(file.createNewFile())
        FileOutputStream(file).use { it.write(bytes); it.fd.sync() }
        sync(file.parentFile!!)
    }

    private fun read(dir: File, id: UUID, password: ByteArray): ByteArray {
        val file = File(dir, "snapshot.hdmb")
        check(file.isFile && file.length() in 57..4096)
        check(dir.canonicalFile.parentFile == root.canonicalFile && !java.nio.file.Files.isSymbolicLink(dir.toPath()))
        check(!java.nio.file.Files.isSymbolicLink(file.toPath()))
        val bytes = file.inputStream().use { it.readNBytes(4097) }
        check(bytes.size <= 4096)
        val marker = File(dir, "intent")
        val expected = id.toString().toByteArray() + MessageDigest.getInstance("SHA-256").digest(bytes)
        check(!java.nio.file.Files.isSymbolicLink(marker.toPath()))
        check(marker.length() == expected.size.toLong() && marker.readBytes().contentEquals(expected))
        Hdmb.verify(bytes, password, id)
        return bytes
    }

    fun verifiedWire(id: UUID, password: ByteArray): ByteArray {
        val target = File(root, "backup-$id")
        val receipt = File(target, "verified")
        check(receipt.isFile && receipt.length() == 0L && !java.nio.file.Files.isSymbolicLink(receipt.toPath()))
        return read(target, id, password)
    }

    @Synchronized
    fun create(member: OpenMember, password: ByteArray, progress: (Step) -> Unit,
               publish: (() -> Unit) -> Unit): UUID {
        member.verifyEmptyScope()
        val id = UUID.randomUUID()
        val pending = File(root, "pending-backup-$id")
        val target = File(root, "backup-$id")
        check(root.usableSpace > 2 * 1024 * 1024 && pending.mkdir())
        sync(root)
        val wire = Hdmb.seal(password, id.toString(), java.time.Instant.now())
        durable(File(pending, "intent"), id.toString().toByteArray() +
            MessageDigest.getInstance("SHA-256").digest(wire))
        progress(Step.INTENT)
        durable(File(pending, "snapshot.hdmb"), wire)
        progress(Step.WRITTEN)
        read(pending, id, password)
        progress(Step.VERIFIED)
        publish {
            check(!target.exists())
            Os.rename(pending.path, target.path)
        }
        check(target.isDirectory && !pending.exists())
        sync(root)
        progress(Step.PUBLISHED)
        reconcile(id, password)
        return id
    }

    fun reconcile(id: UUID, password: ByteArray) {
        val target = File(root, "backup-$id")
        read(target, id, password)
        val receipt = File(target, "verified")
        if (!receipt.exists()) {
            check(receipt.createNewFile())
            sync(target)
        }
        check(receipt.isFile && receipt.length() == 0L && !java.nio.file.Files.isSymbolicLink(receipt.toPath()))
    }

    fun restore(id: UUID, password: ByteArray, destination: Slot,
                checkpoint: (MemberStore.Step) -> Unit, publish: (() -> Unit) -> Unit): OpenMember {
        reconcile(id, password)
        return MemberStore.open(context, destination, true, checkpoint, publish)
    }
}
