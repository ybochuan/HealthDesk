package org.healthdesk.contract

import java.math.BigDecimal

// Only the R3 subset is accepted: no booleans, no arbitrary nesting, no
// implicit conversions. Keep numeric tokens separate from quoted values.
internal class R3Number(val raw: String)
internal fun invalidWire(): Nothing = throw IllegalArgumentException("input.invalid")
internal inline fun <T> wireChecked(block: () -> T): T =
    try { block() } catch (_: Exception) { invalidWire() }

internal fun Any?.fields(vararg keys: String): Map<*, *> {
    val map = this as? Map<*, *> ?: invalidWire()
    require(map.keys == keys.toSet())
    return map
}

internal fun Any?.text() = this as? String ?: invalidWire()
internal fun Any?.num() = (this as? R3Number)?.raw ?: invalidWire()
internal fun Any?.integer(): Long {
    val decimal = BigDecimal(num())
    if (decimal.signum() == 0) return 0
    require(decimal.precision().toLong() - decimal.scale() in 1..16)
    return decimal.longValueExact().also { require(it in -9007199254740991L..9007199254740991L) }
}

internal class R3Json(bytes: ByteArray) {
    private val input = bytes.decodeToString(throwOnInvalidSequence = true)
    private var pos = 0
    private var remaining = 2400

    fun read(): Any? = value(0).also { spaces(); require(pos == input.length) }

    private fun spaces() {
        while (pos < input.length && input[pos] in " \n\r\t") pos++
    }

    private fun take(c: Char): Boolean {
        if (input.getOrNull(pos) != c) return false
        pos++
        return true
    }

    private fun string(): String {
        require(take('"'))
        return buildString {
            while (!take('"')) {
                require(length < 256)
                val c = input[pos++]
                require(c >= ' ')
                if (c != '\\') append(c)
                else when (val escaped = input[pos++]) {
                    '"','/','\\' -> append(escaped)
                    'b' -> append('\b')
                    't' -> append('\t')
                    'n' -> append('\n')
                    'f' -> append('\u000c')
                    'r' -> append('\r')
                    'u' -> {
                        val h = input.substring(pos,pos+4)
                        require(h.all { it in "0123456789abcdefABCDEF" })
                        append(h.toInt(16).toChar())
                        pos += 4
                    }
                    else -> invalidWire()
                }
            }
        }.also { it.encodeToByteArray(throwOnInvalidSequence = true) }
    }

    private fun value(depth: Int): Any? {
        require(depth <= 6 && --remaining >= 0)
        spaces()
        if (take('{')) {
            val map = mutableMapOf<String, Any?>()
            do {
                spaces()
                val key = string()
                spaces()
                require(map.size < 8 && key !in map && take(':'))
                map[key] = value(depth + 1)
                spaces()
            } while (take(','))
            require(take('}'))
            return map
        }
        if (take('[')) {
            val list = mutableListOf<Any?>()
            do {
                require(list.size < 100)
                list.add(value(depth + 1))
                spaces()
            } while (take(','))
            require(take(']'))
            return list
        }
        if (input[pos] == '"') return string()
        if (input.startsWith("null",pos)) {
            pos += 4
            return null
        }
        val start = pos
        while (pos < input.length && input[pos] in "-0123456789.eE+") {
            require(pos - start < 96)
            pos++
        }
        val raw = input.substring(start,pos)
        require(raw.matches(NUMBER))
        return R3Number(raw)
    }

    private companion object {
        val NUMBER = Regex("-?(0|[1-9][0-9]*)([.][0-9]+)?([eE][+-]?[0-9]+)?")
    }
}
