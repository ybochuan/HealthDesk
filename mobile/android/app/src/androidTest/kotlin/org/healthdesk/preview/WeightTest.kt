package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.nio.file.Files
import java.security.SecureRandom
import java.time.LocalDate
import net.zetetic.database.sqlcipher.SQLiteDatabase
import org.junit.Assert.*
import org.junit.Test

class WeightTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val file = context.noBackupFilesDir.resolve("weight-test-${newId()}")
    private val id = newId()
    private val key = ByteArray(32).also(SecureRandom()::nextBytes)
    private val day = LocalDate.parse("2026-12-22")

    private fun open(create: Boolean, slot: Slot = Slot.A) =
        MemberStore.attach(context, file.path, slot, id, key.copyOf(), create)

    private fun OpenMember.entry(text: String, unit: WeightUnit = WeightUnit.kg, record: String? = null,
                                 time: String = "07:42"): WeightDraft = writeWeight({ true }) {
        val base = beginDraft(record, unit, day)
        saveDraft(base.copy(version = base.version + 1, operation = newId(),
            fields = WeightFields(text, unit, day.toString(), time, "Asia/Shanghai", 480,
                if (record == null) "" else "synthetic correction")))
    }

    private fun WeightDraft.command() =
        WeightChange(operation, record, parent, if (parent == null) WeightAction.ADD else WeightAction.CORRECT, this)

    private fun failure(code: String, operation: () -> Unit) {
        assertEquals(code, (runCatching(operation).exceptionOrNull() as? LocalFailure)?.failure?.definition?.code)
    }

    @Test fun revisionLedgerAndExplicitCommit() {
        System.loadLibrary("sqlcipher")
        open(true).use { member ->
            val draft = member.entry("62.4007")
            assertEquals(0, member.readWeight { rows(day, day, false).size })
            failure("session.locked") { member.writeWeight({ false }) { change(draft.command()) } }
            assertEquals(draft, member.readWeight { draft() })
            assertEquals(0, member.readWeight { history(draft.record).size })
            val one = member.writeWeight({ true }) { change(draft.command()) }
            assertEquals(one, member.writeWeight({ true }) { change(draft.command()) })
            failure("operation.conflict") {
                member.writeWeight({ true }) { change(draft.command().copy(record = newId())) }
            }
            assertEquals("62.4007", one.reading.original)
            assertEquals(4, one.reading.precision)
            val correction = member.entry("62400.7", WeightUnit.g, one.record)
            val two = member.writeWeight({ true }) { change(correction.command()) }
            assertEquals("62.4007", two.reading.kilograms.toPlainString())
            assertEquals(one.revision, two.parent)
            failure("record.revisionConflict") {
                member.writeWeight({ true }) {
                    change(WeightChange(newId(), one.record, one.revision, WeightAction.VOID, reason = "stale"))
                }
            }
            val three = member.writeWeight({ true }) {
                change(WeightChange(newId(), two.record, two.revision, WeightAction.VOID, reason = "synthetic void"))
            }
            assertEquals(0, member.readWeight { rows(day, day, false).size })
            val four = member.writeWeight({ true }) {
                change(WeightChange(newId(), three.record, three.revision, WeightAction.RESTORE, reason = "synthetic restore"))
            }
            assertEquals(listOf(four, three, two, one), member.readWeight { history(one.record) })
            assertEquals(listOf(four), member.readWeight { rows(day, day, false) })
        }
        open(false).use { member ->
            assertEquals("62400.7", member.readWeight { rows(day, day, false).single().reading.original })
            assertNull(member.readWeight { draft() })
        }
        file.parentFile!!.listFiles()!!.filter { it.name.startsWith(file.name) }.forEach {
            val raw = Files.readAllBytes(it.toPath()).toString(Charsets.ISO_8859_1)
            assertFalse(raw.contains("62400.7") || raw.contains("synthetic correction"))
        }
    }

    @Test fun matchesDesktopFixtureAcrossRanges() {
        System.loadLibrary("sqlcipher")
        val assets = InstrumentationRegistry.getInstrumentation().context.assets
        val fixture = assets.open("m2-weight.json").bufferedReader().use { org.json.JSONObject(it.readText()) }
        val end = LocalDate.parse(fixture.getString("end"))
        val list = fixture.getJSONArray("readings")
        val mapped = mutableMapOf<String, String>()
        open(true).use { member ->
            for (index in 0 until list.length()) {
                val row = list.getJSONObject(index)
                val day = LocalDate.parse(row.getString("day"))
                val unit = WeightUnit.valueOf(row.getString("unit"))
                val value = row.getString("original")
                val item = member.writeWeight({ true }) {
                    fun enter(raw: String, record: String? = null): WeightVersion {
                        val draft = beginDraft(record, unit, day)
                        val fields = WeightFields(raw, unit, day.toString(), row.getString("time"),
                            row.getString("zone"), row.getInt("offset"), if (record == null) "" else "synthetic")
                        val saved = saveDraft(draft.copy(version = draft.version + 1, operation = newId(), fields = fields))
                        return change(saved.command())
                    }
                    val current = if (row.has("before")) enter(value, enter(row.getString("before")).record)
                        else enter(value)
                    if (row.optBoolean("voided"))
                        change(WeightChange(newId(), current.record, current.revision, WeightAction.VOID, reason = "synthetic"))
                    else current
                }
                mapped[item.record] = row.getString("id")
                assertEquals(value, item.reading.original)
                assertEquals(row.getString("kg"), item.reading.kilograms.toPlainString())
            }
            for (count in listOf(7, 30, 90)) {
                val start = end.minusDays(count - 1L)
                val facts = member.readWeight { rows(start, end, false) }
                val points = weightDays(start..end, facts)
                assertEquals(count, points.size)
                assertEquals(fixture.getJSONObject("counts").getInt(count.toString()), points.sumOf { it.readings.size })
                if (count == 7) {
                    val order = fixture.getJSONArray("sevenDayOrder")
                    points.forEachIndexed { i, date ->
                        val expected = order.getJSONArray(i)
                        assertEquals(List(expected.length()) { expected.getString(it) },
                            date.readings.map { mapped.getValue(it.record) })
                    }
                }
            }
        }
    }

    @Test fun invalidAndAmbiguousTimeNeverBecomesAFact() {
        val fields = WeightFields("000.00", WeightUnit.kg, "2026-11-01", "01:30", "America/New_York", null)
        failure("input.invalid") { fields.reading() }
        assertEquals("0.00", fields.copy(offsetMinutes = -240).reading().kilograms.toPlainString())
        assertEquals(60, fields.copy(offsetMinutes = -300).reading().instantMinute -
            fields.copy(offsetMinutes = -240).reading().instantMinute)
        failure("input.invalid") { fields.copy(day = "2026-03-08", time = "02:30").reading() }
        failure("input.invalid") { fields.copy(value = "1e2", offsetMinutes = -240).reading() }
    }

    @Test fun v1EncryptedSchemaMigratesAndFutureSchemaIsPreserved() {
        System.loadLibrary("sqlcipher")
        fun raw() = SQLiteDatabase.openDatabase(file.path, key.copyOf(), null, SQLiteDatabase.CREATE_IF_NECESSARY, null)
        raw().use {
            it.execSQL("CREATE TABLE member (singleton INTEGER NOT NULL PRIMARY KEY, spaceId TEXT NOT NULL, createdAt INTEGER NOT NULL, revision INTEGER NOT NULL)")
            it.execSQL("INSERT INTO member VALUES(1, ?, 42, 7)", arrayOf(id))
            it.execSQL("CREATE TABLE room_master_table (id INTEGER PRIMARY KEY, identity_hash TEXT)")
            it.execSQL("INSERT INTO room_master_table VALUES(42, 'f85f7b0210010e6d3b15afdfe979d791')")
            it.version = 1
        }
        open(false).use { member ->
            assertEquals(id, member.spaceId)
            assertNull(member.readWeight { draft() })
            member.entry("78654.1", WeightUnit.g)
        }
        open(false).use { member ->
            assertEquals("78654.1", member.readWeight { draft() }?.fields?.value)
            failure("restore.schemaUnsupported") {
                Snapshot(context).create(member, "synthetic password".toByteArray(), { fail() }) { fail() }
            }
        }
        raw().use {
            it.rawQuery("SELECT createdAt, revision FROM member", emptyArray<String>()).use { rows ->
                assertTrue(rows.moveToFirst())
                assertEquals(42, rows.getInt(0))
                assertEquals(7, rows.getInt(1))
            }
            it.version = 99
        }
        val old = file.readBytes()
        assertTrue(runCatching { open(false).close() }.isFailure)
        assertArrayEquals(old, file.readBytes())
    }
}
