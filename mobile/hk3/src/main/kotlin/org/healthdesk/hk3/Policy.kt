package org.healthdesk.hk3

import java.text.Normalizer

enum class Pack(val profile: String, val digest: String) {
    SAMPLE("synthetic", "ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a"),
    BASE("engineering", "c4496e67c2348126ccda8020243a6a1cdbdb0ebc67b051b8f29a89d5d81de901")
}

fun term(input: String): String? {
    if (input.length > 128 || input.any { it.isISOControl() || it.category == CharCategory.FORMAT }) return null
    return Normalizer.normalize(input, Normalizer.Form.NFKC).trim().lowercase()
        .takeIf { it.length <= 128 && it.any(Char::isLetterOrDigit) }
}

// Both pinned local fixtures are version 1. A version withdrawal blocks BOTH hashes.
class Policy {
    private val blocked = mutableSetOf<Pack>()
    private var current = Pack.SAMPLE
    fun selected() = current.takeUnless { it in blocked }
    fun withdraw(pack: Pack) { blocked.add(pack) }
    fun withdrawVersion(version: Int) {
        if (version == 1) blocked.addAll(Pack.entries)
    }
    fun fallback(pack: Pack): Boolean {
        if (pack != Pack.BASE || pack in blocked) return false
        current = pack
        return true
    }
}
