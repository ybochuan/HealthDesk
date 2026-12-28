package org.healthdesk.preview.transport.r3

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.*
import java.security.cert.CertificateFactory
import java.security.cert.X509Certificate
import java.security.spec.ECGenParameterSpec

internal fun hash(bytes: ByteArray): String =
    MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }

internal fun certificate(bytes: ByteArray): X509Certificate {
    require(bytes.size in 1..4096)
    val cert = CertificateFactory.getInstance("X.509").generateCertificate(bytes.inputStream()) as X509Certificate
    require(cert.encoded.contentEquals(bytes))
    cert.checkValidity()
    return cert
}

// One version, fixed field order, no escapes or optional fields. The expected digest
// comes from the separate face-to-face confirmation, never from the scanned string.
internal class Invite private constructor(
    val receiver: String, val port: Int, val root: String, val server: String, val challenge: String,
    val expires: Long, val scope: String
) {
    companion object {
        fun read(raw: String, confirmed: String, now: Long): Invite {
            require(raw.length in 1..512 && raw.all { it.code in 33..126 } && hash(raw.toByteArray()) == confirmed)
            val f = raw.split('|')
            require(f.size == 9 && f[0] == "1" && f[1].matches(Regex("[a-f0-9]{32}([a-f0-9]{32})?")))
            require(f[2] == "10.0.2.2" && f[3].matches(Regex("[1-9][0-9]{0,4}")) && f[3].toInt() in 1..65535)
            require(listOf(4,5,8).all { f[it].matches(Regex("[a-f0-9]{64}")) })
            require(f[6].matches(Regex("[a-f0-9]{32}")) && f[7].matches(Regex("[1-9][0-9]{0,9}")))
            require(now >= 0 && f[7].toLong() - now in 1L..300L)
            return Invite(f[1], f[3].toInt(), f[4], f[5], f[6], f[7].toLong(), f[8])
        }
    }
}

/** Locally approved projection (the lab supplies synthetic approval; this is not a UI consent).
 * No desktop member ID, display name, credential, or health value is shared in this commitment. */
internal data class ApprovedWeight(
    val receiver:String, val slot:String, val mode:String, val instance:String,
    val from:String, val until:String, val peer:String
) {
    fun digestFor(i:Invite):String {
        require(receiver==i.receiver && slot.matches(Regex("[0-9a-f]{32}")) &&
            instance.matches(Regex("[0-9a-f]{32}")) && peer.matches(Regex("[0-9a-f]{64}")) &&
            mode in setOf("self","delegate"))
        require(java.time.Instant.parse(from)<java.time.Instant.parse(until))
        val fields=listOf("m4-scope-1", "10.0.2.2", i.port.toString(), i.server,
            receiver, i.challenge, i.expires.toString(), slot, peer, mode, "manual",
            "android.manual.weight", instance, "weight", from, until, "once")
        return hash(fields.joinToString("|").toByteArray(Charsets.US_ASCII))
    }
    fun requireMatch(i:Invite) { require(digestFor(i)==i.scope) }
}

internal class Device private constructor(val label: String, val privateKey: PrivateKey, val publicKey: PublicKey) {
    private fun sign(bytes: ByteArray) = Signature.getInstance("SHA256withECDSA").run {
        initSign(privateKey)
        update(bytes)
        sign()
    }

    fun prove(message: ByteArray): ByteArray {
        require(message.size < 256 && message.decodeToString().matches(
            Regex("M4[|]$label[|][0-9a-f]{64}[|][0-9a-f]{64}[|][0-9a-f]{32}")))
        return sign(message)
    }

    // Fixed PKCS#10 profile: version 0, empty subject, P-256 SPKI, no attributes.
    fun csr(): ByteArray {
        fun der(tag: Int, value: ByteArray): ByteArray {
            require(value.size < 256)
            val length = if (value.size < 128) byteArrayOf(value.size.toByte())
                else byteArrayOf(0x81.toByte(), value.size.toByte())
            return byteArrayOf(tag.toByte()) + length + value
        }
        val info = der(0x30, byteArrayOf(2,1,0,0x30,0) + publicKey.encoded + byteArrayOf(0xa0.toByte(),0))
        val algorithm = der(0x30, byteArrayOf(6,8,42,0x86.toByte(),72,0xce.toByte(),61,4,3,2))
        return der(0x30, info + algorithm + der(3, byteArrayOf(0) + sign(info)))
    }

    fun verify(root: X509Certificate, leaf: X509Certificate, trustedRoot: String) {
        require(hash(root.encoded) == trustedRoot && root.basicConstraints >= 0 && root.keyUsage[5])
        root.checkValidity()
        root.verify(root.publicKey)
        leaf.checkValidity()
        leaf.verify(root.publicKey)
        require(leaf.issuerX500Principal == root.subjectX500Principal && leaf.basicConstraints == -1 &&
            leaf.publicKey.encoded.contentEquals(publicKey.encoded) && leaf.keyUsage[0] &&
            leaf.extendedKeyUsage == listOf("1.3.6.1.5.5.7.3.2") &&
            leaf.subjectAlternativeNames.single() == listOf(2, "slot-"+label.lowercase()+".invalid"))
    }

    companion object {
        private fun alias(label:String, run:String):String {
            require(label in setOf("A","B") && run.matches(Regex("[0-9a-f]{32}")))
            return "m4-lab-$run-$label"
        }
        fun drop(label:String, run:String) { store().deleteEntry(alias(label,run)) }
        private fun store() = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        fun create(label: String, run: String): Device {
            require(label == "A" || label == "B")
            val alias = alias(label,run)
            check(!store().containsAlias(alias))
            val spec = KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_SIGN)
                .setAlgorithmParameterSpec(ECGenParameterSpec("secp256r1"))
                // Conscrypt uses the standard prehashed ECDSA callback for TLS 1.3
                // CertificateVerify. The enrollment proof still signs with SHA256withECDSA.
                // Only this debug-only, per-run, non-exportable key is provisioned.
                .setDigests(KeyProperties.DIGEST_SHA256, KeyProperties.DIGEST_NONE).build()
            KeyPairGenerator.getInstance("EC", "AndroidKeyStore").apply { initialize(spec) }.generateKeyPair()
            return open(label,run)
        }
        fun open(label: String, run: String): Device {
            require(label == "A" || label == "B")
            val alias = alias(label,run)
            val keys = store()
            return Device(label, keys.getKey(alias,null) as PrivateKey, keys.getCertificate(alias).publicKey)
        }
    }
}
