package org.healthdesk.preview

import java.security.MessageDigest

internal class HomeRepository(
    private val dao: HomeTables.Access,
    private val space: String,
    private val cards: HomeCards
) {
    fun read() = HomePreferences(layout(), draft())

    fun begin(): HomeDraft {
        val layout = layout()
        return draft() ?: HomeDraft(newId(), 1, layout.revision, newId(), layout.items).also(::writeDraft)
    }

    fun edit(next: HomeDraft): HomeDraft {
        val stored = draft() ?: refuse("record.stateConflict")
        if (stored.id != next.id || next.version != stored.version + 1 ||
            stored.expectedRevision != next.expectedRevision) refuse("record.revisionConflict")
        if (!cards.changeable(stored.items, next.items)) refuse("input.invalid")
        writeDraft(next)
        return next
    }

    fun discard(expected: HomeDraft) {
        if (draft() != expected) refuse("record.revisionConflict")
        clear("draft")
    }

    fun save(request: HomeDraft): Long {
        val digest = digest(request)
        dao.receipt(request.operation)?.let {
            if (it.spaceId != space || it.digest != digest) refuse("operation.conflict")
            return it.revision
        }
        val prior = layout()
        if (prior.revision != request.expectedRevision || draft() != request) refuse("record.revisionConflict")
        if (!cards.changeable(prior.items, request.items)) refuse("input.invalid")
        val revision = Math.incrementExact(prior.revision)
        put("committed", revision, 0, "", "", request.items)
        dao.insertReceipt(HomeTables.Receipt().apply {
            operationId = request.operation
            spaceId = space
            this.digest = digest
            this.revision = revision
        })
        clear("draft")
        return revision
    }

    private fun layout(): HomeLayout {
        val head = header("committed")
        return if (head == null) HomeLayout(0, cards.defaults())
        else HomeLayout(head.revision, items("committed"))
    }

    private fun draft(): HomeDraft? = header("draft")?.let {
        HomeDraft(it.draftId, it.revision, it.expectedRevision, it.operationId, items("draft"))
    }

    private fun header(lane: String) = dao.layout(lane)?.also {
        if (it.spaceId != space || it.layoutVersion != 1 || it.revision <= 0)
            refuse("restore.schemaUnsupported")
    }

    private fun items(lane: String): List<CardItem> {
        val rows = dao.items(lane)
        val result = rows.mapIndexed { index, row ->
            val id = CardId.entries.find { it.name == row.cardId } ?: refuse("restore.schemaUnsupported")
            val density = CardDensity.entries.find { it.name == row.density } ?: refuse("restore.schemaUnsupported")
            if (row.position != index) refuse("restore.schemaUnsupported")
            CardItem(id, row.visible, row.pinned, density)
        }
        if (!validItems(result)) refuse("restore.schemaUnsupported")
        return result
    }

    private fun writeDraft(draft: HomeDraft) =
        put("draft", draft.version, draft.expectedRevision, draft.id, draft.operation, draft.items)

    private fun put(lane: String, revision: Long, expected: Long, id: String, operation: String,
                    items: List<CardItem>) {
        clear(lane)
        dao.insertLayout(HomeTables.Layout().also {
            it.lane = lane
            it.spaceId = space
            it.layoutVersion = 1
            it.revision = revision
            it.expectedRevision = expected
            it.draftId = id
            it.operationId = operation
        })
        dao.insertItems(items.mapIndexed { position, item ->
            HomeTables.Item().also {
                it.lane = lane
                it.cardId = item.id.name
                it.position = position
                it.visible = item.visible
                it.pinned = item.pinned
                it.density = item.density.name
            }
        })
    }

    private fun clear(lane: String) {
        dao.clearItems(lane)
        dao.clearLayout(lane)
    }

    private fun digest(request: HomeDraft): String {
        val payload = buildString {
            append("layout/1|").append(space).append('|').append(request.id).append('|')
                .append(request.version).append('|').append(request.expectedRevision)
            request.items.forEach { append("|${it.id.name},${it.visible},${it.pinned},${it.density.name}") }
        }
        return MessageDigest.getInstance("SHA-256").digest(payload.toByteArray(Charsets.UTF_8))
            .joinToString("") { "%02x".format(it) }
    }
}
