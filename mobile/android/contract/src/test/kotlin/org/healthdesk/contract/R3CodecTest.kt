package org.healthdesk.contract

import org.junit.Assert.*
import org.junit.Test
import java.io.File

class R3CodecTest {
    private val id = "a".repeat(32)
    private val bearer = "c".repeat(64)
    private val event = ManualWeight("morning", 1, "2026-12-24T04:00:00.000Z", 480, "Asia/Shanghai", "62.4000")
    private val batch = ManualBatch.create("batch", "device", listOf(event))
    private val key = ReceiptKey(id, 4294967295L, batch.batchId, batch.digest)
    private val lookup = R3Call.Lookup(key, bearer)
    private fun rejects(f: () -> Unit) { assertThrows(IllegalArgumentException::class.java) { f() } }
    private fun wire(body: String, status: String = "200 OK", extra: String = "") =
        "HTTP/1.1 $status\r\nContent-Type: application/json\r\nContent-Length: ${body.toByteArray().size}\r\nCache-Control: no-store\r\nConnection: close\r\n$extra\r\n$body".toByteArray()

    @Test fun desktopGolden() {
        val raw = File("../../../p1/core/src/ingest_contract/m3.json").readBytes()
        val m3 = ManualBatch.parse(raw)
        assertEquals("d1fbb55d8fb81ede871e1d90448272f4b9a3e21a9157f9a3ca06424e0d0bcbec", m3.digest)
        assertEquals(m3.digest, ManualBatch.parse(m3.bytes()).digest)
        val text = batch.bytes().decodeToString()
        assertNotEquals(batch.digest, ManualBatch.parse(text.replace("62.4000","62.4").toByteArray()).digest)
        assertEquals(batch.digest, ManualBatch.parse(text.replace("morning","morn\\u0069ng").toByteArray()).digest)
        val copy = batch.bytes()
        copy.fill(0)
        assertEquals(text, batch.bytes().decodeToString())
    }

    @Test fun boundedBodyAndCount() {
        for (size in 2097151..2097153) {
            val padded = batch.bytes().decodeToString().padEnd(size).toByteArray()
            if (size > 2097152) rejects { ManualBatch.parse(padded) }
            else assertEquals(batch.digest, ManualBatch.parse(padded).digest)
        }
        fun many(n: Int) = (1..n).map { ManualWeight("e$it",1,event.utc,480,event.zone,null) }
        val hundred = ManualBatch.create("batch","device",many(100))
        assertEquals(hundred.digest, ManualBatch.parse(hundred.bytes()).digest)
        rejects { ManualBatch.create("batch","device",many(101)) }
        rejects { ManualBatch.create("batch","device",emptyList()) }
        rejects { ManualBatch.create("batch","device",listOf(event,event)) }
    }

    @Test fun invalidManual() {
        val text = batch.bytes().decodeToString()
        val field = "\"revision\":1"
        for (bad in listOf("$field,\"\\u0072evision\":2", "$field,\"note\":null",
            "\"revision\":0", "\"revision\":9007199254740992", "\"revision\":1.00000000000000001",
            "\"revision\":\"1\"", "\"revision\":01", "\"revision\":null")) {
            rejects { ManualBatch.parse(text.replace(field,bad).toByteArray()) }
        }
        for ((a,b) in listOf("480" to "0", "Asia/Shanghai" to "asia/shanghai",
            "62.4000" to "01", "04:00" to "24:00", "device_bridge" to "file",
            "android.manual.weight" to "fixture.scale", "morning" to "\\uD800")) {
            rejects { ManualBatch.parse(text.replace(a,b).toByteArray()) }
        }
        rejects { ManualBatch.parse(batch.bytes() + 0x80.toByte()) }
        rejects { ManualBatch.parse(batch.bytes() + batch.bytes()) }
    }

    @Test fun postRoutes() {
        val calls = listOf(R3Call.Start(id,id), R3Call.Complete(id,id,1), R3Call.Renew(id,key.generation),
            R3Call.Upload(key,bearer,batch), lookup)
        val paths = listOf("pair/start","pair/complete","device/renew","ingest/batches","ingest/receipt")
        calls.forEachIndexed { i, call ->
            val raw = R3Codec.request(54321,call).decodeToString()
            val h = raw.substringBefore("\r\n\r\n")
            val body = raw.substringAfter("\r\n\r\n")
            assertTrue(h.startsWith("POST /api/v1/${paths[i]} HTTP/1.1\r\n"))
            assertTrue(h.contains("Host: 10.0.2.2:54321"))
            assertTrue(h.contains("Content-Length: ${body.toByteArray().size}"))
            assertEquals(i >= 3,h.contains("Authorization: Bearer $bearer"))
            assertEquals(i >= 3,h.contains("X-HD-Generation: 4294967295"))
            if (i == 3) assertArrayEquals(batch.bytes(),body.toByteArray())
        }
        rejects { R3Codec.request(0,lookup) }
        rejects { R3Codec.request(80,R3Call.Lookup(key,bearer+"\r\n")) }
        rejects { R3Codec.request(80,R3Call.Upload(key.copy(batch="other"),bearer,batch)) }
    }

    @Test fun credentialsAndGeneration() {
        val start = """{"pairingId":"$id","bindingId":"$id","generation":1,"expiresInSeconds":299}"""
        assertTrue(R3Codec.response(R3Call.Start(id,id),wire(start,"202 Accepted")) is R3Reply.Started)
        val complete = R3Call.Complete(id,id,1)
        assertTrue(R3Codec.response(complete,wire("""{"pairingId":"$id","status":"pending"}""","202 Accepted")) is R3Reply.Pending)
        val renew = R3Call.Renew(id,key.generation)
        fun token(n: String) = wire("""{"generation":$n,"bindingId":"$id","expiresInSeconds":900,"credential":"$bearer"}""")
        assertTrue(R3Codec.response(complete,token("1")) is R3Reply.Credential)
        assertEquals(key.generation,(R3Codec.response(renew,token("4294967295")) as R3Reply.Credential).generation)
        for (bad in listOf("0","1","-1","4294967296","4294967295.0","\"4294967295\"","04294967295","4294967295e0"))
            rejects { R3Codec.response(renew,token(bad)) }
        for (bad in listOf(-1L,0L,4294967296L)) rejects { R3Codec.request(80,R3Call.Renew(id,bad)) }
    }

    @Test fun receiptStrictFraming() {
        val ok = """{"batchId":"batch","digest":"${key.digest}","status":"committed"}"""
        val raw = wire(ok)
        assertEquals(ReceiptState.COMMITTED,(R3Codec.response(lookup,raw) as R3Reply.Receipt).state)
        for (bad in listOf(raw + 0,raw.copyOf(raw.size-1),wire(ok,"202 Accepted"),wire(ok.replace("batch\"","other\"")),
            wire(ok.replace("committed","pending")),wire(ok.replace("}",",\"status\":\"committed\"}")),
            wire(ok.replace("}",",\"extra\":1}")),wire(ok,"302 Found"),wire(ok,extra="Content-Length: 1\r\n"),
            wire(ok,extra="Transfer-Encoding: chunked\r\n"),wire(ok,extra="Content-Encoding: gzip\r\n"),
            wire(ok,extra="X: " + "x".repeat(8192) + "\r\n"))) rejects { R3Codec.response(lookup,bad) }
    }

    @Test fun errorEnvelope() {
        val conflict = """{"version":1,"error":"r3.conflict","traceId":"$id","generation":4294967295}"""
        val raw = wire(conflict,"409 Conflict")
        assertEquals(key.generation,(R3Codec.response(R3Call.Renew(id,1),raw) as R3Reply.Failure).generation)
        rejects { R3Codec.response(lookup,raw) }
        rejects { R3Codec.response(R3Call.Renew(id,key.generation),raw) }
        val retry = """{"version":1,"error":"r3.rateLimited","traceId":"$id","retryAfter":60}"""
        assertEquals(60L,(R3Codec.response(lookup,wire(retry,"429 Too Many Requests","Retry-After: 60\r\n")) as R3Reply.Failure).retryAfter)
        rejects { R3Codec.response(lookup,wire(retry,"429 Too Many Requests")) }
    }

    @Test fun exactNormalizationAndUtf8Boundary() {
        val zero = ManualBatch.create("zero","source",listOf(ManualWeight("a",1,event.utc,0,"UTC","0.00")))
        val text = zero.bytes().decodeToString()
        val changed = text.replace("offset_min\":0","offset_min\":-0").replace("revision\":1","revision\":10e-1")
        assertArrayEquals(zero.bytes(),ManualBatch.parse(changed.toByteArray()).bytes())
        val literal = """{"device":"合成📱\n\""}"""
        val escaped = """{"device":"\u5408\u6210\uD83D\uDCF1\n\""}"""
        assertEquals(R3Json(literal.toByteArray()).read(),R3Json(escaped.toByteArray()).read())
        // Non-ASCII device labels never leave the phone under the M4 manual profile.
        rejects { ManualBatch.parse(text.replace("\"device\":null","\"device\":\"合成📱\"").toByteArray()) }
        rejects { ManualBatch.parse(text.replace("\"a\"","\"成员\"").toByteArray()) }
        rejects { ManualBatch.parse(text.replace("\"a\"","\"a\\\"\"").toByteArray()) }
        rejects { ManualBatch.parse(text.replace("offset_min\":0","offset_min\":4294967296").toByteArray()) }
        rejects { ManualBatch.parse(text.replace("revision\":1","revision\":1e999999999").toByteArray()) }
        rejects { ManualBatch.parse("[".repeat(20000).toByteArray()) }
    }

    @Test fun exactStatusesAndErrors() {
        val upload = R3Call.Upload(key,bearer,batch)
        for ((status, http) in listOf("pending" to "202 Accepted","committed" to "200 OK","rejected" to "200 OK")) {
            val raw = wire("""{"batchId":"batch","status":"$status","digest":"${key.digest}"}""",http)
            for (call in listOf(upload,lookup)) {
                val receipt = R3Codec.response(call,raw) as R3Reply.Receipt
                assertEquals(key,receipt.key)
                assertEquals(status,receipt.state.name.lowercase())
            }
        }
        for ((status, name) in listOf("400 Bad Request" to "badRequest","401 Unauthorized" to "unauthorized",
            "403 Forbidden" to "forbidden","404 Not Found" to "notFound","409 Conflict" to "conflict",
            "413 Content Too Large" to "tooLarge","503 Service Unavailable" to "unavailable")) {
            val body = """{"version":1,"traceId":"$id","error":"r3.$name"}"""
            val result = R3Codec.response(lookup,wire(body,status)) as R3Reply.Failure
            assertEquals("r3.$name",result.error)
            rejects { R3Codec.response(lookup,wire(body.replace("r3.$name","r3.unknown"),status)) }
        }
    }

    @Test fun receiptEnvelopeLimitsAndNoSecretDiagnostics() {
        val json = """{"batchId":"batch","digest":"${key.digest}","status":"committed"}"""
        assertTrue(R3Codec.response(lookup,wire(json.padEnd(2048))) is R3Reply.Receipt)
        rejects { R3Codec.response(lookup,wire(json.padEnd(2049))) }
        val raw = wire(json).decodeToString()
        for (bad in listOf(raw.replace("Connection","connection: close\r\nConnection"),
            raw.replace("Content-Length: ","Content-Length: 0"),raw.replace("HTTP/1.1","HTTP/1.0"),
            raw.replace("\r\n","\n"),raw.replace("no-store","public"),
            raw.replace("application/json","application/json; charset=utf-8"))) {
            rejects { R3Codec.response(lookup,bad.toByteArray()) }
        }
        assertFalse(lookup.toString().contains(bearer))
        val failure = assertThrows(IllegalArgumentException::class.java) {
            R3Codec.response(lookup,wire("""{"status":"$bearer"}"""))
        }
        assertFalse(failure.stackTraceToString().contains(bearer))
    }

}
