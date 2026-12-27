package org.healthdesk.contract

/** Clip the window once, then subdivide in physical window coordinates. */
fun regions(safe: Pane, folds: List<Hinge>, gap: Int): List<Pane> {
    require(gap >= 0)
    if (safe.width <= 0 || safe.height <= 0 || folds.size > 8) return emptyList()
    var parts = listOf(safe)
    for (fold in folds) {
        if (fold.start < 0 || fold.end < fold.start) return emptyList()
        parts = parts.flatMap { p ->
            val start = if (fold.vertical) p.x else p.y
            val limit = start + if (fold.vertical) p.width else p.height
            val a = (fold.start - gap).coerceIn(start, limit)
            val b = (fold.end.toLong() + gap).coerceIn(start.toLong(), limit.toLong()).toInt()
            if (fold.vertical) listOf(p.copy(width = a - start), p.copy(x = b, width = limit - b))
            else listOf(p.copy(height = a - start), p.copy(y = b, height = limit - b))
        }.filter { it.width > 0 && it.height > 0 }
    }
    return parts
}
