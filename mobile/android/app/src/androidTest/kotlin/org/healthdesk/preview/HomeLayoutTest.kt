package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.security.SecureRandom
import org.junit.Assert.*
import org.junit.Test

class HomeLayoutTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext

    @Test fun allThirteenRegisteredIdsAndAvailability() {
        val ids = "weight bp pulse glucose temp heartRate sleep steps activity bodySize water today recentMedication".split(" ")
        assertEquals(ids, CardId.entries.map { it.name })
        val catalog = HomeCards(CardId.entries.toSet())
        val baseline = CardId.entries.map { CardItem(it) }
        assertEquals(ids, catalog.shown(baseline).map { it.id.name })
        assertEquals(listOf(CardId.weight), HomeCards(setOf(CardId.weight)).shown(baseline).map { it.id })
        val enabled = if (context.packageName.endsWith(".m6"))
            listOf(CardId.weight,CardId.bp,CardId.pulse,CardId.glucose,CardId.temp,CardId.sleep,CardId.activity,CardId.bodySize) else listOf(CardId.weight)
        assertEquals(enabled, deliveredCards.shown(baseline).map { it.id })
        assertEquals(listOf(CardId.weight),deliveredCards.defaults().map { it.id })
        assertEquals(listOf(CardId.weight, CardId.today, CardId.steps, CardId.sleep), catalog.defaults().map { it.id })
        val pinned = catalog.togglePin(baseline, CardId.pulse)
        assertEquals(CardId.pulse, pinned.first().id)
        assertFalse(catalog.canMove(pinned, CardId.pulse, 1))
        val moved = catalog.move(pinned, CardId.heartRate, -1)
        assertEquals(CardId.heartRate, moved[moved.indexOfFirst { it.id == CardId.temp } - 1].id)
        val compact = catalog.toggleDensity(moved, CardId.heartRate)
        val hidden = catalog.toggleVisible(compact, CardId.heartRate)
        assertEquals(compact, catalog.toggleVisible(hidden, CardId.heartRate))
        assertTrue(validItems(hidden))
        assertFalse(validItems(hidden + hidden.first()))
        assertFalse(HomeCards(setOf(CardId.weight)).changeable(baseline, baseline.filterNot { it.id == CardId.bp }))
        assertFalse(deliveredCards.changeable(baseline, baseline.filterNot { it.id == CardId.heartRate }))
        assertTrue(deliveredCards.changeable(baseline, deliveredCards.defaultPreview(baseline)))
    }

    @Test fun encryptedEmptyDraftReplayConflictsAndIsolation() {
        System.loadLibrary("sqlcipher")
        val ids = Slot.entries.associateWith { newId() }
        val keys = Slot.entries.associateWith { ByteArray(32).also(SecureRandom()::nextBytes) }
        fun open(slot: Slot, create: Boolean) = MemberStore.attach(context,
            context.noBackupFilesDir.resolve(ids.getValue(slot)).path, slot, ids.getValue(slot),
            keys.getValue(slot).copyOf(), create)
        val emptyDraft: HomeDraft
        open(Slot.A, true).use { a ->
            val defaults = a.readHome { read() }
            assertEquals(listOf(CardItem(CardId.weight)), defaults.layout.items)
            assertNull(defaults.draft)
            val first = a.writeHome({ true }) { begin() }
            assertEquals(first, a.writeHome({ true }) { begin() })
            val duplicate = first.copy(version = first.version + 1, operation = newId(),
                items = first.items + first.items)
            reject("input.invalid") { a.writeHome({ true }) { edit(duplicate) } }
            emptyDraft = a.writeHome({ true }) {
                edit(first.copy(version = first.version + 1, operation = newId(),
                    items = deliveredCards.toggleVisible(first.items, CardId.weight)))
            }
            assertEquals(defaults.layout, a.readHome { read() }.layout)
            reject("session.locked") { a.writeHome({ false }) { save(emptyDraft) } }
            assertEquals(emptyDraft, a.readHome { read() }.draft)
            reject("restore.schemaUnsupported") { a.verifyEmptyScope() }
        }
        open(Slot.B, true).use { b ->
            assertEquals(listOf(CardItem(CardId.weight)), b.readHome { read() }.layout.items)
            assertNull(b.readHome { read() }.draft)
            reject("record.revisionConflict") { b.writeHome({ true }) { save(emptyDraft) } }
        }
        open(Slot.A, false).use { a ->
            assertEquals(emptyDraft, a.readHome { read() }.draft)
            val next = a.writeHome({ true }) { save(emptyDraft) }
            assertEquals(1L, next)
            assertEquals(next, a.writeHome({ true }) { save(emptyDraft) })
            assertNull(a.readHome { read() }.draft)
            reject("operation.conflict") {
                a.writeHome({ true }) { save(emptyDraft.copy(items = emptyList())) }
            }
            reject("record.revisionConflict") {
                a.writeHome({ true }) { save(emptyDraft.copy(operation = newId())) }
            }
            val later = a.writeHome({ true }) { begin() }
            a.writeHome({ true }) { discard(later) }
            assertTrue(deliveredCards.shown(a.readHome { read() }.layout.items).isEmpty())
        }
        open(Slot.B, false).use { b ->
            assertEquals(1, deliveredCards.shown(b.readHome { read() }.layout.items).size)
        }
        open(Slot.A, false).use { a ->
            assertEquals(1L, a.readHome { read() }.layout.revision)
            assertTrue(deliveredCards.shown(a.readHome { read() }.layout.items).isEmpty())
        }
    }

    private fun reject(code: String, block: () -> Unit) {
        assertEquals(code, (runCatching(block).exceptionOrNull() as? LocalFailure)?.failure?.definition?.code)
    }
}
