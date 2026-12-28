package org.healthdesk.preview

import com.sun.jna.Library
import com.sun.jna.Native
import java.nio.ByteBuffer
import java.security.SecureRandom
import java.time.Instant
import java.time.format.DateTimeFormatterBuilder
import java.util.UUID

/** HDMB/1 preview, deliberately limited to the registered empty M0 object.
 * No business records, file paths, device identity, database keys or grants. */
internal object Hdmb {
    private interface Sodium : Library {
        fun sodium_init(): Int
        fun crypto_pwhash(key: ByteArray, size: Long, password: ByteArray, length: Long,
            salt: ByteArray, ops: Long, memory: Long, alg: Int): Int
        fun crypto_secretstream_xchacha20poly1305_statebytes(): Long
        fun crypto_secretstream_xchacha20poly1305_init_push(state: ByteArray, header: ByteArray, key: ByteArray): Int
        fun crypto_secretstream_xchacha20poly1305_init_pull(state: ByteArray, header: ByteArray, key: ByteArray): Int
        fun crypto_secretstream_xchacha20poly1305_push(state: ByteArray, cipher: ByteArray, written: LongArray,
            plain: ByteArray, length: Long, aad: ByteArray, size: Long, tag: Byte): Int
        fun crypto_secretstream_xchacha20poly1305_pull(state: ByteArray, plain: ByteArray, written: LongArray,
            tag: ByteArray, cipher: ByteArray, length: Long, aad: ByteArray, size: Long): Int
    }

    private val lib = Native.load("sodium", Sodium::class.java).also { check(it.sodium_init() >= 0) }
    private val body = """{"schemaVersion":1,"records":[]}""".toByteArray()
    private val timestamp = DateTimeFormatterBuilder().appendInstant(3).toFormatter()
    private fun manifest(id: String, utc: Instant) = """{"createdUtc":"${timestamp.format(utc)}","objects":[{"id":"one","length":32,"sha256":"ade24c5da04e74b5cb1b521ae3faf64b466b3ab5ce4b5252c565351d3b9e9f5d","type":"fixture","version":1}],"schemaVersion":1,"scope":"single-space-fixture","snapshotId":"$id"}""".toByteArray()
    private val fixed = ByteBuffer.allocate(16).put("HDMB".toByteArray()).putShort(1).putShort(1)
        .putInt(3).putInt(67108864).array()
    private fun objects(id: String, utc: Instant): List<ByteArray> {
        require(id.matches(Regex("[a-z0-9-]{1,36}")))
        val metadata = manifest(id, utc)
        return listOf(int(metadata.size) + metadata, body)
    }
    private fun int(value: Int) = ByteBuffer.allocate(4).putInt(value).array()
    private fun aad(header: ByteArray, index: Int, length: Int) =
        header + ByteBuffer.allocate(12).putLong(index.toLong()).putInt(length).array()

    private fun <T> withKey(password: ByteArray, salt: ByteArray, action: (ByteArray, ByteArray) -> T): T {
        require(password.isNotEmpty())
        val key = ByteArray(32)
        val state = ByteArray(lib.crypto_secretstream_xchacha20poly1305_statebytes().toInt())
        try {
            check(lib.crypto_pwhash(key, 32, password, password.size.toLong(), salt, 3, 67108864, 2) == 0)
            return action(key, state)
        } finally {
            state.fill(0)
            key.fill(0)
        }
    }

    fun seal(password: ByteArray, id: String, utc: Instant): ByteArray {
        val objects = objects(id, utc)
        val salt = ByteArray(16).also(SecureRandom()::nextBytes)
        return withKey(password, salt) { key, state ->
            val stream = ByteArray(24)
            check(lib.crypto_secretstream_xchacha20poly1305_init_push(state, stream, key) == 0)
            val header = fixed + salt + stream
            var wire = header
            objects.forEachIndexed { i, plain ->
                val cipher = ByteArray(plain.size + 17)
                val ad = aad(header, i, cipher.size)
                val written = LongArray(1)
                check(lib.crypto_secretstream_xchacha20poly1305_push(state, cipher, written,
                    plain, plain.size.toLong(), ad, ad.size.toLong(), if (i == 0) 0 else 3) == 0)
                check(written[0] == cipher.size.toLong())
                wire += int(cipher.size) + cipher
            }
            wire
        }
    }

    fun verify(wire: ByteArray, password: ByteArray, expected: UUID? = null): String {
        // The only supported logical object is the empty fixture. Require canonical
        // metadata byte-for-byte after authentication, including key order and shape.
        require(wire.size in 99..4096)

        val header = wire.copyOf(56)
        require(header.copyOf(16).contentEquals(fixed))
        return withKey(password, header.copyOfRange(16, 32)) { key, state ->
            var verifiedId: String? = null
            check(lib.crypto_secretstream_xchacha20poly1305_init_pull(state,
                header.copyOfRange(32, 56), key) == 0)
            val input = ByteBuffer.wrap(wire).apply { position(56) }
            repeat(2) { i ->
                val length = input.int
                require(length in 18..input.remaining())
                val cipher = ByteArray(length).also { input.get(it) }
                val ad = aad(header, i, length)
                val plain = ByteArray(length - 17)
                val tag = ByteArray(1)
                val written = LongArray(1)
                check(lib.crypto_secretstream_xchacha20poly1305_pull(state, plain, written, tag,
                    cipher, length.toLong(), ad, ad.size.toLong()) == 0)
                check(written[0] == plain.size.toLong())
                if (i == 0) {
                    val metadata = plain.decodeToString(4, plain.size, throwOnInvalidSequence = true)
                    val id = metadata.substringAfter("\"snapshotId\":\"").substringBefore('"')
                    val created = metadata.substringAfter("\"createdUtc\":\"").substringBefore('"')
                    if (expected != null) check(id == expected.toString())
                    check(plain.contentEquals(objects(id, Instant.parse(created)).first()))
                    verifiedId = id
                } else check(plain.contentEquals(body))
                check(tag[0].toInt() == if (i == 0) 0 else 3)
            }
            check(!input.hasRemaining())
            checkNotNull(verifiedId)
        }
    }
}
