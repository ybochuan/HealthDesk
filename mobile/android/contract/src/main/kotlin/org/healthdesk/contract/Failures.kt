package org.healthdesk.contract

import java.util.UUID

/** No public payload constructor or caller-supplied trace. */
class Failure private constructor(val definition: ErrorDefinition) {
    private val trace = UUID.randomUUID()
    fun text(chinese: Boolean) = if (chinese) definition.zh else definition.en
    fun diagnostic() = "v1 ${definition.code} $trace"

    companion object {
        fun local(code: String) = Failure(catalog[code] ?: catalog.getValue("app.unexpected"))
        fun r0(code: String) = local(when (code) {
            "JSON", "SCHEMA", "DUPLICATE_KEY", "DUPLICATE_ID", "INTERVAL", "STAGES", "SOURCE", "DAY", "TIME" -> "input.invalid"
            else -> "app.unexpected"
        })
        // Display only. HTTP alone never establishes a terminal batch receipt.
        fun http(status: Int) = local(when (status) {
            401 -> "device.bindingDenied"
            403 -> "device.scopeDenied"
            else -> "app.unexpected"
        })
        fun r3(code: String) = local(when (code) {
            "device.bindingDenied", "device.scopeDenied", "device.pairExpired",
            "device.pairRateLimited" -> code
            else -> "app.unexpected"
        })
    }
}

fun parseGeneration(raw: String): Long {
    require(raw.length in 1..10 && raw.first() != '0' && raw.all { it in '0'..'9' })
    return raw.toLong().also { require(it <= 4294967295L) }
}

fun nextGeneration(value: Long): Long {
    require(value in 1..4294967294L)
    return value + 1
}
