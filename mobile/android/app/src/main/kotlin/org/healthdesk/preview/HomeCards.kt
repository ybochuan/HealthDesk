package org.healthdesk.preview

internal enum class CardId {
    weight, bp, pulse, glucose, temp, heartRate, sleep, steps, activity, bodySize, water, today, recentMedication
}

internal enum class CardDensity { COMPACT, FULL }
internal data class CardItem(
    val id: CardId, val visible: Boolean = true, val pinned: Boolean = false,
    val density: CardDensity = CardDensity.FULL
)

internal data class HomeLayout(val revision: Long, val items: List<CardItem>)
internal data class HomeDraft(
    val id: String, val version: Long, val expectedRevision: Long, val operation: String,
    val items: List<CardItem>
)

internal data class HomePreferences(val layout: HomeLayout, val draft: HomeDraft?)

/** A registry ID by itself grants neither permission to read a domain nor access to a card. */
internal class HomeCards(val available: Set<CardId>,private val optIn:Set<CardId> = emptySet()) {
    fun defaults() = listOf(CardId.weight, CardId.today, CardId.steps, CardId.sleep)
        .filter { it in available && it !in optIn }.map { CardItem(it) }

    fun shown(items: List<CardItem>) = items.filter { it.visible && it.id in available }

    fun changeable(current: List<CardItem>, next: List<CardItem>): Boolean {
        if (!validItems(next)) return false
        return current.filter { it.id !in available } == next.filter { it.id !in available }
    }

    fun defaultPreview(items: List<CardItem>) =
        (defaults() + items.filter { it.id !in available }).sortedByDescending { it.pinned }

    fun toggleVisible(items: List<CardItem>, id: CardId): List<CardItem> {
        if (id !in available) return items
        return if (items.none { it.id == id }) items + CardItem(id)
        else items.map { if (it.id == id) it.copy(visible = !it.visible) else it }
    }

    fun togglePin(items: List<CardItem>, id: CardId) =
        items.map { if (it.id == id && id in available) it.copy(pinned = !it.pinned) else it }
            .sortedByDescending { it.pinned }

    fun toggleDensity(items: List<CardItem>, id: CardId) = items.map {
        if (it.id != id || id !in available) it
        else it.copy(density = if (it.density == CardDensity.COMPACT) CardDensity.FULL else CardDensity.COMPACT)
    }

    fun canMove(items: List<CardItem>, id: CardId, delta: Int): Boolean = neighbor(items, id, delta) != null

    fun move(items: List<CardItem>, id: CardId, delta: Int): List<CardItem> {
        val neighbor = neighbor(items, id, delta) ?: return items
        val first = items.indexOfFirst { it.id == id }
        val second = items.indexOf(neighbor)
        return items.toMutableList().also { it[first] = neighbor; it[second] = items[first] }
    }

    private fun neighbor(items: List<CardItem>, id: CardId, delta: Int): CardItem? {
        if (delta != -1 && delta != 1) return null
        val card = shown(items).find { it.id == id } ?: return null
        val group = shown(items).filter { it.pinned == card.pinned }
        return group.getOrNull(group.indexOf(card) + delta)
    }
}

internal fun validItems(items: List<CardItem>): Boolean =
    items.size <= CardId.entries.size && items.map { it.id }.distinct().size == items.size &&
        items == items.sortedByDescending { it.pinned }

internal val deliveredCards = HomeCards(setOf(CardId.weight) + measurementCards, optIn=measurementCards)
