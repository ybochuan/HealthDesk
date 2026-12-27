package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import org.healthdesk.preview.transport.r3.*
import org.junit.Test
import java.io.File

class EnrollmentTest {
    private val dir = InstrumentationRegistry.getInstrumentation().targetContext.filesDir
    private fun file(name: String) = File(dir, name)

    @Test fun enroll() {
        val message = file("challenge").readBytes()
        val parts = message.decodeToString().split('|')
        val device = Device.create(parts[1],file("run").readText())
        check(device.privateKey.encoded == null)
        file("csr").writeBytes(device.csr())
        file("proof").writeBytes(device.prove(message))
        file("pin").writeText(hash(device.publicKey.encoded))
    }

    @Test fun dropLocalFixture() {
        val run=file("run").readText()
        for (label in listOf("A","B")) Device.drop(label,run)
        for (name in listOf("run","root.der","leaf.der","challenge","csr","proof","pin","label","offer","confirmed","verified"))
            file(name).let { check(!it.exists() || it.delete()) }
    }

    @Test fun rejectAlteredQr() {
        val id = "a".repeat(32)
        val pin = "b".repeat(64)
        val raw = "1|$id|10.0.2.2|5050|$pin|$pin|$id|1200|$pin"
        val expected = hash(raw.toByteArray())
        val qr = Invite.read(raw, expected, 1000)
        check(qr.port == 5050)
        for (bad in listOf(raw + "|name", raw.replace("5050", "5051"), raw.replace("10.0.2.2", "127.0.0.1"),
            raw.replace("1200","1301"), raw.replace("1|","2|"),raw.dropLast(1)+"c")) {
            check(runCatching { Invite.read(bad, expected, 1000) }.isFailure)
        }
        check(runCatching { Invite.read(raw, expected, 1200) }.isFailure)
        check(runCatching { Invite.read(raw, expected, 899) }.isFailure)
    }
}
