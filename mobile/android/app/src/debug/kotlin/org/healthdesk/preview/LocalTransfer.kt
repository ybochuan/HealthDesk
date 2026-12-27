package org.healthdesk.preview

import android.content.ContentResolver
import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Environment
import android.os.ParcelFileDescriptor
import android.os.storage.StorageManager
import android.provider.DocumentsContract
import android.provider.MediaStore
import android.provider.MediaStore.MediaColumns as Col
import android.system.Os
import android.system.OsConstants
import java.io.File
import java.io.FileOutputStream
import java.nio.file.Files
import java.security.MessageDigest
import java.util.UUID

/** Debug-only, no exported entry point. The preview supports only empty HDMB snapshots.
 * Only the instrumentation harness supplies a publication decision. */
internal class LocalTransfer(private val context: Context) {
    enum class Step { INTENT, INSERTED, BOUND, SYNCED, VERIFIED, VISIBLE, RECEIPT }
    enum class State { UNKNOWN, PENDING, PUBLISHED }
    private val resolver = context.contentResolver
    private val root = context.noBackupFilesDir
    private val collection = MediaStore.Downloads.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)
    private val path = Environment.DIRECTORY_DOWNLOADS + "/HealthDesk/"
    private val documents = "com.android.externalstorage.documents"

    private fun primary() {
        val volume = context.getSystemService(StorageManager::class.java).primaryStorageVolume
        check(volume.isPrimary && volume.isEmulated && !volume.isRemovable &&
            volume.state == Environment.MEDIA_MOUNTED &&
            volume.mediaStoreVolumeName == MediaStore.VOLUME_EXTERNAL_PRIMARY)
    }

    private fun systemProvider(authority: String) {
        primary()
        val provider = checkNotNull(context.packageManager.resolveContentProvider(authority,
            PackageManager.ComponentInfoFlags.of(0)))
        check(provider.enabled && provider.exported &&
            provider.applicationInfo.flags and ApplicationInfo.FLAG_SYSTEM != 0 &&
            authority in provider.authority.split(';'))
    }

    private fun descriptor(uri: Uri, write: Boolean): ParcelFileDescriptor {
        val handle = checkNotNull(resolver.openFileDescriptor(uri, if (write) "rw" else "r"))
        try {
            val fd = handle.fileDescriptor
            val stat = Os.fstat(fd)
            check(OsConstants.S_ISREG(stat.st_mode) && Os.lseek(fd, 0, OsConstants.SEEK_SET) == 0L)
            if (write) check(stat.st_size == 0L) else check(stat.st_size in 99..4096)
            return handle
        } catch (e: Throwable) {
            handle.close()
            throw e
        }
    }

    private fun read(uri: Uri): ByteArray {
        val handle = descriptor(uri, false)
        val bytes = ParcelFileDescriptor.AutoCloseInputStream(handle).use { it.readNBytes(4097) }
        check(bytes.size in 99..4096)
        return bytes
    }

    private fun sync(dir: File) {
        val fd = Os.open(dir.path, OsConstants.O_RDONLY, 0)
        try { Os.fsync(fd) } finally { Os.close(fd) }
    }

    private fun persist(file: File, bytes: ByteArray) {
        check(file.createNewFile())
        FileOutputStream(file).use { it.write(bytes); it.fd.sync() }
        sync(checkNotNull(file.parentFile))
    }

    private fun name(id: UUID) = "HealthDesk-$id.hdmb"
    private fun digest(wire: ByteArray) = MessageDigest.getInstance("SHA-256").digest(wire)
    private fun ledger(id: UUID) = File(root, "transfer-$id")
    private fun validate(uri: Uri, id: UUID): Boolean {
        systemProvider(MediaStore.AUTHORITY)
        val row = ContentUris.parseId(uri)
        check(row > 0 && uri == ContentUris.withAppendedId(collection, row))
        val fields = arrayOf(Col._ID, Col.VOLUME_NAME, Col.RELATIVE_PATH, Col.OWNER_PACKAGE_NAME,
            Col.DISPLAY_NAME, Col.IS_PENDING, Col.IS_TRASHED)
        return checkNotNull(resolver.query(uri, fields, null, null, null)).use { c ->
            check(c.count == 1 && c.moveToFirst() && fields.indices.none { c.isNull(it) })
            check(c.getLong(0) == row && c.getString(1) == MediaStore.VOLUME_EXTERNAL_PRIMARY)
            check(c.getString(2) == path && c.getString(3) == context.packageName)
            check(c.getString(4) == name(id) && c.getInt(5) in 0..1 && c.getInt(6) == 0)
            c.getInt(5) == 1
        }
    }

    fun export(id: UUID, password: ByteArray, progress: (Step) -> Unit, publish: (() -> Unit) -> Unit): Uri {
        val wire = Snapshot(context).verifiedWire(id, password)
        systemProvider(MediaStore.AUTHORITY)
        val dir = ledger(id)
        check(dir.mkdir()) // one export transaction per snapshot, no blind reinsert
        sync(root)
        persist(File(dir, "intent"), digest(wire))
        progress(Step.INTENT)
        val uri = checkNotNull(resolver.insert(collection, ContentValues().apply {
            put(Col.IS_PENDING, 1)
            put(Col.RELATIVE_PATH, path)
            put(Col.DISPLAY_NAME, name(id))
            put(Col.MIME_TYPE, "application/octet-stream")
        }))
        progress(Step.INSERTED)
        check(validate(uri, id))
        persist(File(dir, "uri"), uri.toString().toByteArray())
        progress(Step.BOUND)
        ParcelFileDescriptor.AutoCloseOutputStream(descriptor(uri, true)).use {
            it.write(wire)
            it.flush()
            it.fd.sync()
        }
        progress(Step.SYNCED)
        check(validate(uri, id))
        val copy = read(uri)
        check(copy.contentEquals(wire))
        Hdmb.verify(copy, password, id)
        progress(Step.VERIFIED)
        check(validate(uri, id))
        publish {
            check(resolver.update(uri, ContentValues().apply { put(Col.IS_PENDING, 0) },
                "${Col.IS_PENDING} = 1 AND ${Col.OWNER_PACKAGE_NAME} = ? AND ${Col.DISPLAY_NAME} = ?",
                arrayOf(context.packageName, name(id))) == 1)
        }
        progress(Step.VISIBLE)
        check(reconcile(id, password) == State.PUBLISHED)
        progress(Step.RECEIPT)
        return uri
    }

    /** Negative or indeterminate outcomes never publish or issue a replacement URI. */
    @Synchronized
    fun reconcile(id: UUID, password: ByteArray): State {
        val dir = ledger(id)
        val intent = File(dir, "intent")
        val binding = File(dir, "uri")
        if (!dir.isDirectory || Files.isSymbolicLink(dir.toPath()) || !binding.isFile) return State.UNKNOWN
        check(listOf(intent, binding).none { Files.isSymbolicLink(it.toPath()) })
        check(binding.length() in 1..256 && intent.length() == 32L)
        val wire = Snapshot(context).verifiedWire(id, password)
        check(intent.readBytes().contentEquals(digest(wire)))
        val uri = Uri.parse(binding.readText())
        val receipt = File(dir, "published")
        if (validate(uri, id)) return if (receipt.exists()) State.UNKNOWN else State.PENDING
        val copy = read(uri)
        check(copy.contentEquals(wire))
        Hdmb.verify(copy, password, id)
        check(!validate(uri, id))
        if (!receipt.exists()) persist(receipt, digest(copy))
        check(!Files.isSymbolicLink(receipt.toPath()) && receipt.length() == 32L &&
            receipt.readBytes().contentEquals(digest(copy)))
        return State.PUBLISHED
    }

    fun picker(): Intent {
        systemProvider(documents)
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE)
            .setType("application/octet-stream").putExtra(Intent.EXTRA_LOCAL_ONLY, true)
            .putExtra(DocumentsContract.EXTRA_INITIAL_URI,
                DocumentsContract.buildDocumentUri(documents, "primary:" + path.dropLast(1)))
        val activity = checkNotNull(context.packageManager.resolveActivity(intent,
            PackageManager.ResolveInfoFlags.of(PackageManager.MATCH_SYSTEM_ONLY.toLong()))).activityInfo
        check(activity.applicationInfo.flags and ApplicationInfo.FLAG_SYSTEM != 0)
        return intent.setClassName(activity.packageName, activity.name)
    }

    fun checkDocument(uri: Uri): String {
        require(uri.scheme == ContentResolver.SCHEME_CONTENT && uri.authority == documents &&
            uri.query == null && uri.fragment == null && !DocumentsContract.isTreeUri(uri))
        val doc = DocumentsContract.getDocumentId(uri)
        require(uri == DocumentsContract.buildDocumentUri(documents, doc))
        val prefix = "primary:$path"
        require(doc.startsWith(prefix))
        val file = doc.removePrefix(prefix)
        require(file.matches(Regex("HealthDesk-[a-f0-9-]{36}[.]hdmb")))
        require(name(UUID.fromString(file.substring(11, 47))) == file)
        return doc
    }

    /** Called only with the result of one explicit system choice. Stage just the bounded ciphertext. */
    fun stage(result: Intent, password: ByteArray): Staged {
        require(result.clipData == null && result.flags and Intent.FLAG_GRANT_READ_URI_PERMISSION != 0)
        val uri = requireNotNull(result.data)
        val doc = checkDocument(uri)
        systemProvider(documents)
        check(DocumentsContract.isDocumentUri(context, uri))
        val fields = arrayOf(DocumentsContract.Document.COLUMN_DOCUMENT_ID, Col.DISPLAY_NAME,
            Col.SIZE, DocumentsContract.Document.COLUMN_FLAGS, Col.MIME_TYPE)
        val size = checkNotNull(resolver.query(uri, fields, null, null, null)).use { c ->
            check(c.count == 1 && c.moveToFirst() && fields.indices.none { c.isNull(it) })
            check(c.getString(0) == doc && c.getString(1) == doc.substringAfterLast('/'))
            check(c.getInt(3) and DocumentsContract.Document.FLAG_VIRTUAL_DOCUMENT == 0)
            check(c.getString(4) != DocumentsContract.Document.MIME_TYPE_DIR)
            c.getLong(2).also { check(it in 99..4096) }
        }
        val bytes = read(uri)
        check(bytes.size.toLong() == size)
        // Keep the staged ciphertext private and unnamed. Closing the descriptor on error
        // or process death also drops the staging file without sweeping other attempts.
        val temporary = File(root, "import-${UUID.randomUUID()}")
        val fd = Os.open(temporary.path, OsConstants.O_RDWR or OsConstants.O_CREAT or
            OsConstants.O_EXCL or OsConstants.O_CLOEXEC or OsConstants.O_NOFOLLOW, 0x180)
        val copy = try {
            Os.remove(temporary.path)
            check(Os.write(fd, bytes, 0, bytes.size) == bytes.size)
            Os.fsync(fd)
            check(Os.lseek(fd, 0, OsConstants.SEEK_SET) == 0L)
            ByteArray(bytes.size).also { check(Os.read(fd, it, 0, it.size) == it.size) }
        } finally { Os.close(fd) }
        check(copy.contentEquals(bytes))
        val id = UUID.fromString(Hdmb.verify(copy, password))
        check(name(id) == doc.substringAfterLast('/'))
        return Staged(root, id, copy)
    }

    class Staged internal constructor(private val root: File, val id: UUID, private val bytes: ByteArray) {
        private var consumed = false
        @Synchronized fun confirm(context: Context, password: ByteArray, slot: Slot,
                                  checkLive: (MemberStore.Step) -> Unit,
                                  publish: (() -> Unit) -> Unit): OpenMember {
            check(!consumed && root == context.noBackupFilesDir)
            consumed = true
            try { Hdmb.verify(bytes, password, id) } finally { bytes.fill(0) }
            return MemberStore.open(context, slot, true, checkLive, publish)
        }
    }
}
