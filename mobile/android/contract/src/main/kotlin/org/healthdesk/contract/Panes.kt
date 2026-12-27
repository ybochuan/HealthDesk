package org.healthdesk.contract

data class Pane(val x: Int, val y: Int, val width: Int, val height: Int)
data class Hinge(val vertical: Boolean, val start: Int, val end: Int)

/** Physical pixels in window coordinates. A separating fold may have zero width. */
fun panes(width: Int, height: Int, hinge: Hinge?, gap: Int): List<Pane> {
    require(width >= 0 && height >= 0 && gap >= 0)
    if (hinge == null) return listOf(Pane(0, 0, width, height))
    val limit = if (hinge.vertical) width else height
    if (hinge.start !in 0..limit || hinge.end !in hinge.start..limit) return emptyList()
    val before = (hinge.start - gap).coerceAtLeast(0)
    val after = (hinge.end + gap).coerceAtMost(limit)
    return if (hinge.vertical) listOf(
        Pane(0, 0, before, height), Pane(after, 0, width - after, height)
    ) else listOf(Pane(0, 0, width, before), Pane(0, after, width, height - after))
}
