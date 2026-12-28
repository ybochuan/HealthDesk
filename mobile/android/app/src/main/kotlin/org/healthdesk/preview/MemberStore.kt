package org.healthdesk.preview

import android.content.Context
import android.system.Os
import android.system.OsConstants
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import androidx.room.Room
import androidx.room.RoomDatabase
import net.zetetic.database.Logger
import net.zetetic.database.LogTarget
import java.io.Closeable
import java.io.File
import java.io.FileOutputStream
import java.security.KeyStore
import java.security.SecureRandom
import java.util.UUID
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Slot names are local opaque selectors. Desktop identities are never imported. */
internal enum class Slot { A, B }

internal class OpenMember(
    val slot: Slot,
    val spaceId: String,
    private val database: MemberDatabase,
    private val key: ByteArray,
    private val clock: () -> Pair<Int,Long>
) : Closeable {
    val measurements by lazy { measurementStore(database, spaceId, slot) }
    val sourceStore by lazy { memberSourceStore(database, spaceId, slot) }
    private val weights by lazy {
        WeightRepository(database.weight(), spaceId,
            if (slot == Slot.A) WeightSource.SELF_MANUAL else WeightSource.CAREGIVER_MANUAL)
    }

    fun <T> readWeight(read: WeightRepository.() -> T): T = weights.read()

    fun <T> writeWeight(stillAllowed: () -> Boolean, write: WeightRepository.() -> T): T =
        transaction(stillAllowed) { weights.write() }

    fun outbox(grant: WeightGrant, live: () -> Boolean) = outbox(grant, clock, live)

    internal fun outbox(grant: WeightGrant, time: () -> Pair<Int,Long>, live: () -> Boolean): WeightOutbox {
        check(grant.space == spaceId && grant.slot == slot && live())
        return WeightOutbox(database, weights, grant, time, live)
    }

    /** Local metadata only: no body, key material or network. Unresolved rows
     * remain visible without any valid current invitation. Older v4 entries do
     * not inherit a new approval. */
    fun originalTransfers(scope: String?, live: () -> Boolean): List<PreviousTransfer> {
        check(live() && (scope==null || scope.matches(Regex("[0-9a-f]{64}"))))
        val rows=database.outbox().current(spaceId,scope ?: "")
        check(rows.size<=100)
        val (boot,now)=clock()
        check(boot>=0 && now>=0)
        return rows.map {
            check(it.spaceId == spaceId && it.slot == slot.name)
            val state = DeliveryState.valueOf(it.state)
            val grant = WeightGrant(spaceId, slot, it.slotId, it.binding, it.generation,
                java.time.Instant.parse(it.scopeStart), java.time.Instant.parse(it.scopeEnd), it.once,
                if(it.scopeDigest.isEmpty()) spaceId else sourceInstance(spaceId), it.scopeDigest,
                it.anchor.takeIf(String::isNotEmpty)?.let(WeightAnchor::parse))
            PreviousTransfer(grant, org.healthdesk.contract.ReceiptKey(it.binding, it.generation, it.batchId, it.digest),
                if (state == DeliveryState.IN_FLIGHT || it.task.isNotEmpty()) DeliveryState.UNKNOWN else state, it.paused,
                database.outbox().cooling(it.binding,boot,now))
        }.also { check(live()) }
    }

    /** An unmatched unresolved row blocks a new approval, never hides the
     * local original from inspection or safe pre-send cancellation. */
    fun previousTransfers(scope: String, live: () -> Boolean): List<PreviousTransfer> =
        originalTransfers(scope,live).also { rows ->
            check(rows.all { it.grant.scopeDigest==scope })
        }

    private val layout by lazy { HomeRepository(database.home(), spaceId, deliveredCards) }

    fun <T> readHome(read: HomeRepository.() -> T): T = read(layout)

    fun <T> writeHome(stillAllowed: () -> Boolean, write: HomeRepository.() -> T): T =
        transaction(stillAllowed) { write(layout) }

    private fun <T> transaction(stillAllowed: () -> Boolean, write: () -> T): T =
        database.runInTransaction(java.util.concurrent.Callable {
            val result = write()
            if (!stillAllowed()) refuse("session.locked")
            result
        })

    fun verifyEmptyScope() {
        check(database.isOpen)
        database.members().verify(spaceId, false)
        database.openHelper.readableDatabase.query(
            "SELECT name FROM sqlite_master WHERE type='table'"
        ).use { cursor ->
            while (cursor.moveToNext()) {
                if (cursor.getString(0) !in setOf("android_metadata", "member", "room_master_table",
                        "weight_record", "weight_revision", "weight_draft",
                        "home_layout", "home_layout_item", "home_layout_receipt", "weight_outbox")) refuse("restore.schemaUnsupported")
            }
        }
        if (database.weight().occupancy() != 0 || database.home().occupancy() != 0 || database.outbox().count() != 0)
            refuse("restore.schemaUnsupported")
    }

    override fun close() {
        try { database.close() } finally { key.fill(0) }
    }
}

internal object MemberStore {
    init {
        // The default target includes paths and exception text even on a failed open.
        Logger.setTarget(object : LogTarget {
            override fun isLoggable(tag: String?, priority: Int) = false
            override fun log(priority: Int, tag: String?, message: String?, error: Throwable?) = Unit
        })
    }

    private const val MODE = "AES/GCM/NoPadding"
    private const val PREFIX = "hd.m1.wrap."
    private val random = SecureRandom()

    private fun published(context: Context, slot: Slot) =
        File(context.noBackupFilesDir, "space-$slot.v2")

    fun exists(context: Context, slot: Slot) = published(context, slot).exists() ||
        File(context.noBackupFilesDir, "space-$slot.v1").exists() ||
        context.getDatabasePath("member-$slot.db").exists()

    /** Never adopt an incomplete directory as a member or remove an unknown artifact. */
    @Synchronized
    fun inventory(context: Context): Pair<Set<Slot>, Boolean> {
        val root = context.noBackupFilesDir
        val slots = Slot.entries.filter { exists(context, it) }.toSet()
        val files = checkNotNull(root.listFiles())
        val active = slots.mapNotNull { slot ->
            val manifest = File(published(context, slot), "manifest")
            if (!manifest.isFile || manifest.length() != 96L) null
            else "attempt-$slot-" + String(manifest.readBytes(), 0, 36, Charsets.US_ASCII)
        }
        return slots to files.any { file ->
            file.name.startsWith("pending-") ||
                (file.name.startsWith("attempt-") && file.name !in active)
        }
    }

    private fun syncDir(dir: File) {
        val fd = Os.open(dir.path, OsConstants.O_RDONLY, 0)
        try { Os.fsync(fd) } finally { Os.close(fd) }
    }

    private fun write(file: File, bytes: ByteArray) {
        check(file.createNewFile())
        FileOutputStream(file).use { it.write(bytes); it.fd.sync() }
        syncDir(file.parentFile!!)
    }

    private fun newKey(alias: String): SecretKey {
        val spec = KeyGenParameterSpec.Builder(alias,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setKeySize(256).setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setUserAuthenticationRequired(true)
            .setUserAuthenticationParameters(30, KeyProperties.AUTH_DEVICE_CREDENTIAL)
            .build()
        return KeyGenerator.getInstance("AES", "AndroidKeyStore").apply { init(spec) }.generateKey()
    }

    enum class Step { INTENT, KEY, WRAPPED, BEFORE_ROOM, VERIFIED, PUBLISHED }

    // Each attempt owns a fresh directory. A directory rename publishes the immutable envelope
    // without replacing an existing slot. Unpublished objects are never selected by scan.
    @Synchronized
    fun open(context: Context, slot: Slot, create: Boolean,
             checkpoint: (Step) -> Unit,
             publish: (() -> Unit) -> Unit): OpenMember {
        System.loadLibrary("sqlcipher")
        val keys = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        val root = context.noBackupFilesDir
        val pointer = published(context, slot)
        val manifest = File(pointer, "manifest")
        check(!java.nio.file.Files.isSymbolicLink(pointer.toPath()) &&
            !java.nio.file.Files.isSymbolicLink(manifest.toPath()))
        check(!File(root, "space-$slot.v1").exists() && !context.getDatabasePath("member-$slot.db").exists())
        check(!keys.containsAlias(PREFIX + slot.name))
        val id = if (create) {
            check(!pointer.exists())
            UUID.randomUUID().toString()
        } else {
            check(manifest.isFile && manifest.length() == 96L)
            String(manifest.readBytes(), 0, 36, Charsets.US_ASCII).also {
                check(UUID.fromString(it).toString() == it)
            }
        }
        val dir = File(root, "attempt-$slot-$id")
        val db = File(dir, "member.db")
        val pending = File(root, "pending-$slot-$id")
        val header = if (create) File(pending, "manifest") else manifest
        val intent = File(dir, "intent")
        check(!java.nio.file.Files.isSymbolicLink(dir.toPath()) &&
            !java.nio.file.Files.isSymbolicLink(intent.toPath()))
        val marker = "v2:$slot:$id".toByteArray()
        val alias = "$PREFIX$slot.$id"
        val cipher = Cipher.getInstance(MODE)
        if (create) {
            check(!keys.containsAlias(alias) && dir.mkdir() && pending.mkdir())
            syncDir(root)
            write(intent, marker)
            checkpoint(Step.INTENT)
            val wrapping = newKey(alias)
            checkpoint(Step.KEY)
            cipher.init(Cipher.ENCRYPT_MODE, wrapping)
            cipher.updateAAD(marker)
            check(cipher.iv.size == 12)
            val key = ByteArray(32).also(random::nextBytes)
            try {
                write(header, id.toByteArray() + cipher.iv + cipher.doFinal(key))
            } finally { key.fill(0) }
            checkpoint(Step.WRAPPED)
            check(!db.exists())
        } else {
            check(db.isFile && db.length() > 0)
        }
        check(intent.length() == marker.size.toLong() && intent.readBytes().contentEquals(marker))
        check(header.length() == 96L)
        val bytes = header.readBytes()
        check(String(bytes, 0, 36, Charsets.US_ASCII) == id)
        cipher.init(Cipher.DECRYPT_MODE, keys.getKey(alias, null) as SecretKey,
            GCMParameterSpec(128, bytes, 36, 12))
        cipher.updateAAD(marker)
        checkpoint(Step.BEFORE_ROOM)
        val pass = cipher.doFinal(bytes, 48, 48)
        val opened = attach(context, db.absolutePath, slot, id, pass, create)
        try {
            if (create) {
                checkpoint(Step.VERIFIED)
                syncDir(dir)
                // Single-process worker plus @Synchronized. An existing published directory
                // always contains a manifest and cannot be replaced by rename(2).
                publish {
                    check(!pointer.exists())
                    Os.rename(pending.path, pointer.path)
                }
                check(!pending.exists() && manifest.isFile && manifest.length() == 96L)
                check(bytes.contentEquals(manifest.readBytes()))
                syncDir(root)
                checkpoint(Step.PUBLISHED)
            }
            // Missing completion after process death is repaired only after full verification.
            val done = File(dir, "published")
            check(!java.nio.file.Files.isSymbolicLink(done.toPath()))
            if (!done.exists()) {
                check(done.createNewFile())
                syncDir(dir)
            }
            check(done.isFile && done.length() == 0L)
            return opened
        } catch (failure: Throwable) {
            opened.close()
            throw failure
        }
    }

    internal fun attach(context: Context, name: String, slot: Slot, id: String,
                        pass: ByteArray, create: Boolean): OpenMember {
        var handle: MemberDatabase? = null
        try {
            check(pass.size == 32)
            val root = context.noBackupFilesDir
            val file = File(name)
            // Android can alias the app data root. Only that OS-provided prefix may resolve.
            val path = file.toPath()
            check(path.normalize() == path && path.startsWith(root.toPath()))
            val suffix = root.toPath().relativize(path)
            check(root.canonicalFile.toPath().resolve(suffix) == file.canonicalFile.toPath())
            check(!java.nio.file.Files.isSymbolicLink(path))
            check(if (create) !file.exists() else file.isFile && file.length() > 0)
            val database = Room.databaseBuilder(context, MemberDatabase::class.java, name)
                .openHelperFactory { config -> PreservingHelper(config, pass, create) }
                .addMigrations(weightMigration, homeMigration, outboxMigration, approvalMigration, anchorMigration)
                .setJournalMode(RoomDatabase.JournalMode.TRUNCATE)
                .build()
            handle = database
            database.openHelper.writableDatabase.query("PRAGMA cipher_version").use {
                check(it.moveToFirst() && it.getString(0).isNotBlank())
            }
            database.members().verify(id, create)
            if (!create) database.outbox().recover(id)
            return OpenMember(slot, id, database, pass) {
                Pair(android.provider.Settings.Global.getInt(context.contentResolver,
                    android.provider.Settings.Global.BOOT_COUNT), android.os.SystemClock.elapsedRealtime())
            }
        } catch (failure: Throwable) {
            try { handle?.close() } finally { pass.fill(0) }
            throw failure
        }
    }
}
