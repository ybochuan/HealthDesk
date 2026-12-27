package org.healthdesk.contract

// Avoid generated toString/copy/component functions on all credential-bearing objects.
sealed class R3Call {
    class Start(val challenge: String, val slotId: String) : R3Call()
    class Complete(val pairingId: String, val bindingId: String, val generation: Long) : R3Call()
    class Renew(val bindingId: String, val generation: Long) : R3Call()
    class Upload(val key: ReceiptKey, val bearer: String, val batch: ManualBatch) : R3Call()
    class Lookup(val key: ReceiptKey, val bearer: String) : R3Call()
}

sealed class R3Reply {
    class Started(val pairingId: String, val bindingId: String, val generation: Long, val expiresInSeconds: Long) : R3Reply()
    class Pending(val pairingId: String) : R3Reply()
    class Credential(val bindingId: String, val generation: Long, val credential: String, val expiresInSeconds: Long) : R3Reply()
    class Receipt(val key: ReceiptKey, val state: ReceiptState) : R3Reply()
    class Failure(val http: Int, val error: String, val traceId: String, val generation: Long?, val retryAfter: Long?) : R3Reply()
}

/** Emulator experiment only. Caller owns the authenticated channel and must bound reads before decoding. */
object R3Codec {
    const val MAX_RESPONSE = 8192 + 2048
    private val hexId = Regex("[0-9a-f]{32}")
    private val secret = Regex("[0-9a-f]{64}")
    private val reasons = mapOf(200 to "OK", 202 to "Accepted", 400 to "Bad Request",
        401 to "Unauthorized", 403 to "Forbidden", 404 to "Not Found", 409 to "Conflict",
        413 to "Content Too Large", 429 to "Too Many Requests", 503 to "Service Unavailable")
    private val errors = mapOf(400 to "r3.badRequest", 401 to "r3.unauthorized", 403 to "r3.forbidden",
        404 to "r3.notFound", 409 to "r3.conflict", 413 to "r3.tooLarge", 429 to "r3.rateLimited", 503 to "r3.unavailable")

    private fun validate(call: R3Call) {
        when (call) {
            is R3Call.Start -> require(call.challenge.matches(hexId) && call.slotId.matches(hexId))
            is R3Call.Complete -> require(call.pairingId.matches(hexId) && call.bindingId.matches(hexId) && call.generation == 1L)
            is R3Call.Renew -> require(call.bindingId.matches(hexId) && call.generation in 1..4294967295L)
            is R3Call.Upload -> require(call.bearer.matches(secret) && call.key.batch == call.batch.batchId && call.key.digest == call.batch.digest)
            is R3Call.Lookup -> require(call.bearer.matches(secret))
        }
    }

    fun request(port: Int, call: R3Call): ByteArray {
        require(port in 1..65535)
        validate(call)
        val (path,body) = when (call) {
            is R3Call.Start -> "pair/start" to """{"challenge":"${call.challenge}","slot_id":"${call.slotId}"}""".toByteArray()
            is R3Call.Complete -> "pair/complete" to """{"pairing_id":"${call.pairingId}"}""".toByteArray()
            is R3Call.Renew -> "device/renew" to """{"binding_id":"${call.bindingId}","generation":${call.generation}}""".toByteArray()
            is R3Call.Upload -> "ingest/batches" to call.batch.bytes()
            is R3Call.Lookup -> "ingest/receipt" to """{"batch_id":"${call.key.batch}","digest":"${call.key.digest}"}""".toByteArray()
        }
        require(body.size <= if (call is R3Call.Upload) ManualBatch.LIMIT else 2048)
        fun auth(key: ReceiptKey, bearer: String) =
            "Authorization: Bearer $bearer\r\nX-HD-Binding: ${key.binding}\r\nX-HD-Generation: ${key.generation}\r\n"
        val extra = when (call) {
            is R3Call.Upload -> auth(call.key,call.bearer)
            is R3Call.Lookup -> auth(call.key,call.bearer)
            else -> ""
        }
        val head = ("POST /api/v1/$path HTTP/1.1\r\nHost: 10.0.2.2:$port\r\n" +
            "Content-Type: application/json\r\nContent-Length: ${body.size}\r\nConnection: close\r\n$extra\r\n").toByteArray()
        require(head.size <= 8192)
        return head + body
    }

    fun response(call: R3Call, bytes: ByteArray): R3Reply = wireChecked {
        validate(call)
        require(bytes.size in 1..MAX_RESPONSE)
        val end = bytes.toString(Charsets.ISO_8859_1).indexOf("\r\n\r\n")
        require(end in 1..8188)
        val lines = String(bytes,0,end,Charsets.US_ASCII).split("\r\n")
        val code = reasons.entries.single { lines.first() == "HTTP/1.1 ${it.key} ${it.value}" }.key
        val size = bytes.size - end - 4
        require(size in 1..2048)
        val headers = mutableMapOf("content-type" to "application/json", "content-length" to size.toString(),
            "cache-control" to "no-store", "connection" to "close")
        if (code == 429) headers["retry-after"] = "60"
        for (line in lines.drop(1)) {
            val name = line.substringBefore(": ")
            require(name.all { it in 'a'..'z' || it in 'A'..'Z' || it == '-' })
            require(headers.remove(name.lowercase()) == line.substringAfter(": "))
        }
        require(headers.isEmpty())
        val json = R3Json(bytes.copyOfRange(end+4,bytes.size)).read()
        if (code in errors) failure(call,code,json)
        else when (call) {
            is R3Call.Start -> {
                val m = json.fields("pairingId","bindingId","generation","expiresInSeconds")
                require(code == 202 && m["generation"].num() == "1")
                R3Reply.Started(m["pairingId"].id(),m["bindingId"].id(),1,m.ttl(300))
            }
            is R3Call.Complete -> if (code == 202) {
                val m = json.fields("status","pairingId")
                require(m["status"] == "pending" && m["pairingId"] == call.pairingId)
                R3Reply.Pending(call.pairingId)
            } else credential(json,call.bindingId,call.generation)
            is R3Call.Renew -> {
                require(code == 200)
                credential(json,call.bindingId,call.generation)
            }
            is R3Call.Upload -> receipt(json,code,call.key)
            is R3Call.Lookup -> receipt(json,code,call.key)
        }
    }

    private fun Any?.id() = text().also { require(it.matches(hexId)) }
    private fun Map<*,*>.ttl(max: Long) = parseGeneration(get("expiresInSeconds").num()).also { require(it <= max) }

    private fun credential(json: Any?, binding: String, generation: Long): R3Reply {
        val m = json.fields("bindingId","generation","credential","expiresInSeconds")
        require(m["bindingId"] == binding && parseGeneration(m["generation"].num()) == generation)
        val token = m["credential"].text()
        require(token.matches(secret))
        return R3Reply.Credential(binding,generation,token,m.ttl(900))
    }

    private fun receipt(json: Any?, code: Int, key: ReceiptKey): R3Reply {
        val m = json.fields("batchId","digest","status")
        require(m["batchId"] == key.batch && m["digest"] == key.digest)
        val state = key.resolve(ReceiptState.UNKNOWN,key,key,true,code,m["status"].text())
        require(state != ReceiptState.UNKNOWN)
        return R3Reply.Receipt(key,state)
    }

    private fun failure(call: R3Call, code: Int, json: Any?): R3Reply {
        val keys = mutableListOf("version","error","traceId")
        if (code == 429) keys += "retryAfter"
        if (code == 409 && call is R3Call.Renew && json is Map<*,*> && "generation" in json) keys += "generation"
        val m = json.fields(*keys.toTypedArray())
        require(m["version"].num() == "1" && m["error"] == errors.getValue(code))
        val hint = if ("generation" in m) {
            require(call is R3Call.Renew)
            val n = parseGeneration(m["generation"].num())
            require(n > call.generation && n % 2 == 1L && call.generation % 2 == 1L)
            n
        } else null
        if (code == 429) require(m["retryAfter"].num() == "60")
        return R3Reply.Failure(code,errors.getValue(code),m["traceId"].id(),hint,if (code == 429) 60L else null)
    }
}
