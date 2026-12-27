package org.healthdesk.preview

import android.content.ContextWrapper
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.security.SecureRandom
import java.time.LocalDate
import java.util.UUID
import net.zetetic.database.sqlcipher.SQLiteDatabase
import org.junit.Assert.*
import org.junit.Test

/** Cross-milestone assertions on synthetic isolated stores, never the operator's open spaces. */
class M1M2IntegrationTest {
    private val app = InstrumentationRegistry.getInstrumentation().targetContext
    private val day = LocalDate.parse("2026-12-22")
    private val password = "synthetic integration fixture".toByteArray()

    private fun isolated() = object : ContextWrapper(app) {
        private val dir = File(app.noBackupFilesDir, "m1-m2-${UUID.randomUUID()}").apply { check(mkdir()) }
        override fun getNoBackupFilesDir() = dir
    }

    private fun reject(code: String, operation: () -> Unit) {
        val error = runCatching(operation).exceptionOrNull() as? LocalFailure
        assertEquals(code, error?.failure?.definition?.code)
    }

    private fun OpenMember.weightDraft(original: String): WeightDraft = writeWeight({ true }) {
        val base = beginDraft(null, WeightUnit.g, day)
        saveDraft(base.copy(version = base.version + 1, operation = newId(),
            fields = WeightFields(original, WeightUnit.g, day.toString(), "09:12", "Asia/Shanghai", 480)))
    }

    private fun WeightDraft.add() = WeightChange(operation, record, parent, WeightAction.ADD, this)

    @Test fun oldEmptySnapshotNeverSilentlyOmitsNewDomainsOrOverwritesSource() {
        val ctx = isolated()
        val backup = Snapshot(ctx)
        MemberStore.open(ctx, Slot.A, true, {}) { it() }.use { a ->
            val old = backup.create(a, password, {}) { it() }
            val oldWire = backup.verifiedWire(old, password)
            fun refuseSnapshot() {
                val before = ctx.noBackupFilesDir.list()!!.toSet()
                reject("restore.schemaUnsupported") {
                    backup.create(a, password, { fail("unsupported domain reached snapshot checkpoint") }) {
                        fail("unsupported domain reached publication")
                    }
                }
                assertEquals(before, ctx.noBackupFilesDir.list()!!.toSet())
                assertArrayEquals(oldWire, backup.verifiedWire(old, password))
            }
            // Each domain independently blocks the old empty-only pack.
            val scratch = a.weightDraft("71500.1")
            refuseSnapshot()
            a.writeWeight({ true }) { discard(scratch) }
            a.verifyEmptyScope()
            val config = a.writeHome({ true }) { begin() }
            refuseSnapshot()
            a.writeHome({ true }) { discard(config) }
            a.verifyEmptyScope()
            val stored = a.weightDraft("71500.2")
            val fact = a.writeWeight({ true }) { change(stored.add()) }
            refuseSnapshot()
            val initial = a.writeHome({ true }) { begin() }
            val changed = a.writeHome({ true }) {
                edit(initial.copy(version = initial.version + 1, operation = newId(), items =
                    deliveredCards.toggleVisible(initial.items, CardId.weight)))
            }
            a.writeHome({ true }) { save(changed) }
            refuseSnapshot()
            assertTrue(runCatching { backup.restore(old, password, Slot.A, {}) { it() }.close() }.isFailure)
            backup.restore(old, password, Slot.B, {}) { it() }.use { b ->
                assertNotEquals(a.spaceId, b.spaceId)
                b.verifyEmptyScope()
                assertEquals(WeightSource.SELF_MANUAL, fact.source)
                assertTrue(b.readWeight { history(fact.record) }.isEmpty())
                reject("record.stateConflict") { b.writeWeight({ true }) { change(stored.add()) } }
                reject("record.revisionConflict") { b.writeHome({ true }) { save(changed) } }
                val care = b.weightDraft("72500.3")
                val result = b.writeWeight({ true }) { change(care.add()) }
                assertEquals(WeightSource.CAREGIVER_MANUAL, result.source)
                assertEquals("72500.3", b.readWeight { rows(day, day, false).single().reading.original })
            }
            assertEquals(listOf(fact), a.readWeight { rows(day, day, false) })
            assertTrue(a.readHome { read().layout.items }.none { it.visible })
            assertArrayEquals(oldWire, backup.verifiedWire(old, password))
        }
    }

    @Test fun revokedAfterDomainMutationRollsBackBothDomainsAndAllowsExactRetry() {
        val ctx = isolated()
        MemberStore.open(ctx, Slot.A, true, {}) { it() }.use { a ->
            val draft = a.weightDraft("73600.4")
            var allowed = true
            var attempted: WeightVersion? = null
            reject("session.locked") {
                a.writeWeight({ allowed }) {
                    change(draft.add()).also { attempted = it; allowed = false }
                }
            }
            assertNotNull(attempted)
            assertEquals(draft, a.readWeight { draft() })
            assertTrue(a.readWeight { rows(day, day, true) }.isEmpty())
            assertTrue(a.readWeight { history(draft.record) }.isEmpty())
            val accepted = a.writeWeight({ true }) { change(draft.add()) }
            assertNotEquals(attempted!!.revision, accepted.revision)
            assertEquals(accepted, a.writeWeight({ true }) { change(draft.add()) })
            val baseline = a.readHome { read().layout }
            val initial = a.writeHome({ true }) { begin() }
            val config = a.writeHome({ true }) {
                edit(initial.copy(version = initial.version + 1, operation = newId(), items =
                    deliveredCards.togglePin(initial.items, CardId.weight)))
            }
            var saved: Long? = null
            allowed = true
            reject("session.locked") {
                a.writeHome({ allowed }) { save(config).also { saved = it; allowed = false } }
            }
            assertEquals(1L, saved)
            assertEquals(baseline, a.readHome { read().layout })
            assertEquals(config, a.readHome { read().draft })
            assertEquals(1L, a.writeHome({ true }) { save(config) })
            assertEquals(1L, a.writeHome({ true }) { save(config) })
            assertNull(a.readHome { read().draft })
            assertEquals(listOf(accepted), a.readWeight { rows(day, day, false) })
        }
        MemberStore.open(ctx, Slot.A, false, {}) { it() }.use { a ->
            assertEquals("73600.4", a.readWeight { rows(day, day, false).single().reading.original })
            assertTrue(a.readHome { read().layout.items.single().pinned })
            assertEquals(1L, a.readHome { read().layout.revision })
        }
    }

    @Test fun v2NonemptyWeightsAndDraftSurviveV3HomeMigration() {
        System.loadLibrary("sqlcipher")
        val ctx = isolated()
        val file = File(ctx.noBackupFilesDir, "legacy-v2.db")
        val key = ByteArray(32).also(SecureRandom()::nextBytes)
        val space = newId(); val record = newId(); val revision = newId(); val operation = newId()
        val draftId = newId(); val draftOperation = newId()
        val original = WeightFields("74123.4", WeightUnit.g, day.toString(), "09:12", "Asia/Shanghai", 480)
        val instant = original.reading().instantMinute
        SQLiteDatabase.openDatabase(file.path, key.copyOf(), null, SQLiteDatabase.CREATE_IF_NECESSARY, null).use { raw ->
            raw.execSQL("CREATE TABLE member (singleton INTEGER NOT NULL PRIMARY KEY, spaceId TEXT NOT NULL, createdAt INTEGER NOT NULL, revision INTEGER NOT NULL)")
            raw.execSQL("INSERT INTO member VALUES(1, ?, 42, 7)", arrayOf(space))
            raw.execSQL("CREATE TABLE room_master_table (id INTEGER PRIMARY KEY, identity_hash TEXT)")
            raw.execSQL("INSERT INTO room_master_table VALUES(42, 'd673749613e2a32d59eab3608cb55fb1')")
            weightMigration.migrate(raw)
            raw.execSQL("INSERT INTO weight_record VALUES(?, ?, ?, 1)", arrayOf(record, space, revision))
            raw.execSQL("INSERT INTO weight_revision VALUES(?,?,?,NULL,?,?,1,'ADD','',?,'g',1,?,?,?,480,?,'SELF_MANUAL',?,42)",
                arrayOf(revision, record, space, operation, "fixture-v2", original.value, original.day, original.time, original.zone, instant, space))
            raw.execSQL("INSERT INTO weight_draft VALUES(1,?,?,2,?,?,?,'74123.5','g',?,?,?,480,'synthetic correction',43)",
                arrayOf(space, draftId, draftOperation, record, revision, original.day, original.time, original.zone))
            raw.version = 2
        }
        fun open() = MemberStore.attach(ctx, file.path, Slot.A, space, key.copyOf(), false)
        open().use { a ->
            val fact = a.readWeight { rows(day, day, false).single() }
            assertEquals(revision, fact.revision)
            assertEquals(original.reading(), fact.reading)
            val draft = a.readWeight { draft() }!!
            assertEquals(draftId, draft.id)
            assertEquals("74123.5", draft.fields.value)
            assertEquals(revision, draft.parent)
            assertEquals(0L, a.readHome { read().layout.revision })
            val initial = a.writeHome({ true }) { begin() }
            a.writeHome({ true }) { save(initial) }
            assertEquals(draft, a.readWeight { draft() })
            assertEquals(listOf(fact), a.readWeight { history(record) })
            reject("restore.schemaUnsupported") { a.verifyEmptyScope() }
        }
        open().use { a ->
            assertEquals("74123.4", a.readWeight { rows(day, day, false).single().reading.original })
            assertEquals(draftId, a.readWeight { draft() }?.id)
            assertEquals(1L, a.readHome { read().layout.revision })
        }
        key.fill(0)
    }
}