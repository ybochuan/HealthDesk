package org.healthdesk.contract

import java.security.MessageDigest
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatterBuilder

private val token = Regex("[A-Za-z0-9][A-Za-z0-9:._-]{0,95}")
private val decimal = Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")
private val utcMillis = DateTimeFormatterBuilder().appendInstant(3).toFormatter()
private val zones by lazy { ZoneId.getAvailableZoneIds() }

class ManualWeight(
    val externalId: String, val revision: Long, val utc: String, val offsetMin: Int,
    val zone: String, val value: String?, val unit: String = "kg", val app: String = "org.healthdesk.preview"
) {
    init {
        wireChecked {
            require(externalId.matches(token) && app.matches(token) && revision in 1..9007199254740991L)
            require((value == null || value.matches(decimal)) && unit in setOf("kg","g"))
            require(utc.length == 24 && offsetMin in -840..840 && zone.length in 1..100 && zone in zones)
            val instant = Instant.parse(utc)
            require(utcMillis.format(instant) == utc && !utc.startsWith("0000"))
            val local = instant.atZone(ZoneId.of(zone))
            require(local.year in 1..9999 && local.offset.totalSeconds == offsetMin * 60)
        }
    }

    // All interpolated strings are constrained to JSON-safe ASCII by construction.
    internal fun canonical(): String {
        val reading = value?.let { "\"$it\"" } ?: "null"
        return """{"identity":{"external_id":"$externalId"},"op":"upsert","origin":{"app":"$app","device":null},"payload":{"at":{"offset_min":$offsetMin,"utc":"$utc","zone":"$zone"},"kind":"weight","unit":"$unit","value":$reading},"revision":$revision}"""
    }
}

/** The M4 sender never includes a device name, member, notes or a desktop grant in R0. */
class ManualBatch private constructor(val batchId: String, val instance: String, private val canonical: ByteArray) {
    val digest = MessageDigest.getInstance("SHA-256").digest(canonical).joinToString("") { "%02x".format(it) }
    fun bytes(): ByteArray = canonical.copyOf()

    companion object {
        const val LIMIT = 2 * 1024 * 1024

        fun create(batchId: String, instance: String, events: List<ManualWeight>): ManualBatch {
            require(batchId.matches(token) && instance.matches(token) && events.size in 1..100)
            val snapshot = events.toList()
            require(snapshot.size in 1..100 && snapshot.map { it.externalId }.toSet().size == snapshot.size)
            val body = snapshot.joinToString(",") { it.canonical() }
            val bytes = """{"batch_id":"$batchId","events":[$body],"schema_version":1,"source":{"channel":"device_bridge","instance":"$instance","namespace":"android.manual.weight"}}""".toByteArray()
            require(bytes.size <= LIMIT)
            return ManualBatch(batchId,instance,bytes)
        }

        fun parse(bytes: ByteArray): ManualBatch = wireChecked {
            require(bytes.size in 1..LIMIT)
            val root = R3Json(bytes).read().fields("batch_id","schema_version","source","events")
            require(root["schema_version"].integer() == 1L)
            val source = root["source"].fields("channel","namespace","instance")
            require(source["channel"] == "device_bridge" && source["namespace"] == "android.manual.weight")
            val events = root["events"] as? List<*> ?: invalidWire()
            create(root["batch_id"].text(),source["instance"].text(),events.map(::event))
        }

        private fun event(value: Any?): ManualWeight {
            val e = value.fields("identity","op","origin","payload","revision")
            val id = e["identity"].fields("external_id")
            val origin = e["origin"].fields("app","device")
            val p = e["payload"].fields("kind","at","unit","value")
            require(e["op"] == "upsert" && origin["device"] == null && p["kind"] == "weight")
            val at = p["at"].fields("utc","offset_min","zone")
            val offset = at["offset_min"].integer()
            require(offset in -840..840)
            return ManualWeight(id["external_id"].text(),e["revision"].integer(),at["utc"].text(),
                offset.toInt(),at["zone"].text(),p["value"]?.text(),p["unit"].text(),origin["app"].text())
        }
    }
}
