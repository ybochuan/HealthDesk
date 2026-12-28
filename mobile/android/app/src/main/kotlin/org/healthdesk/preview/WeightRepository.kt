package org.healthdesk.preview

import java.io.ByteArrayOutputStream
import java.io.DataOutputStream
import java.security.MessageDigest
import java.time.LocalDate
import java.time.ZonedDateTime
import java.time.temporal.ChronoUnit

/** Only the opened native space constructs this repository. Mutations run inside its transaction. */
internal class WeightRepository(
    private val dao: WeightTables.Access,
    private val space: String,
    private val source: WeightSource
) {
    fun draft() = dao.draft(space)?.toDomain()

    fun beginDraft(record: String?, unit: WeightUnit, day: LocalDate?): WeightDraft {
        draft()?.let { return it }
        val current = record?.let { current(it) }
        if (current?.action == WeightAction.VOID) refuse("record.stateConflict")
        val now = ZonedDateTime.now().truncatedTo(ChronoUnit.MINUTES)
        val fields = current?.reading?.fields() ?: WeightFields("", unit,
            (day ?: now.toLocalDate()).toString(), now.toLocalTime().toString(), now.zone.id,
            if (day == null || day == now.toLocalDate()) now.offset.totalSeconds / 60 else null)
        val initial = WeightDraft(newId(), 1, newId(), current?.record ?: newId(), current?.revision,
            fields, System.currentTimeMillis())
        dao.insertDraft(initial.toRow())
        return initial
    }

    fun saveDraft(next: WeightDraft): WeightDraft {
        val stored = draft() ?: refuse("record.stateConflict")
        if (stored.id != next.id || next.version != stored.version + 1 ||
            stored.record != next.record || stored.parent != next.parent) refuse("record.revisionConflict")
        val f = next.fields
        if (f.value.length > 16 || f.day.length > 10 || f.time.length > 5 || f.zone.length > 60 ||
            f.reason.length > 500 || '\u0000' in f.reason) refuse("input.invalid")
        val saved = next.copy(updatedAt = System.currentTimeMillis())
        discard(stored)
        dao.insertDraft(saved.toRow())
        return saved
    }

    fun discard(draft: WeightDraft) {
        if (dao.removeDraft(space, draft.id, draft.version) != 1) refuse("record.revisionConflict")
    }

    fun rows(from: LocalDate, through: LocalDate, voids: Boolean) =
        dao.rows(space, from.toString(), through.toString(), voids).map { it.toDomain() }

    fun history(record: String) = dao.history(space, record).map { it.toDomain() }

    fun change(cmd: WeightChange): WeightVersion {
        val requested = cmd.draft
        val reason = requested?.fields?.reason ?: cmd.reason
        if (reason.length > 500 || '\u0000' in reason ||
            (cmd.action != WeightAction.ADD && reason.isBlank())) refuse("input.invalid")
        val digest = digest(cmd, reason)
        dao.operation(space, cmd.operation)?.let {
            if (it.digest != digest) refuse("operation.conflict")
            return it.toDomain()
        }
        val entry = dao.record(space, cmd.record)
        if (cmd.action == WeightAction.ADD) {
            if (entry != null || cmd.parent != null) refuse("record.stateConflict")
        } else if (entry == null || entry.currentRevision != cmd.parent) refuse("record.revisionConflict")
        val prior = entry?.let { dao.revision(space, it.currentRevision)?.toDomain() ?: refuse("storage.failed") }
        val fromDraft = cmd.action == WeightAction.ADD || cmd.action == WeightAction.CORRECT
        if (prior != null && (prior.action == WeightAction.VOID) != (cmd.action == WeightAction.RESTORE))
            refuse("record.stateConflict")
        val reading = if (fromDraft) {
            val stored = draft() ?: refuse("record.stateConflict")
            if (requested == null || requested.copy(updatedAt = stored.updatedAt) != stored ||
                stored.record != cmd.record || stored.parent != cmd.parent || stored.operation != cmd.operation)
                refuse("record.revisionConflict")
            stored.fields.reading()
        } else {
            if (requested != null) refuse("input.invalid")
            prior?.reading ?: refuse("record.stateConflict")
        }
        val next = WeightTables.Revision().apply {
            revisionId = newId()
            recordId = cmd.record
            spaceId = space
            parentRevision = cmd.parent
            operationId = cmd.operation
            this.digest = digest
            schemaVersion = 1
            action = cmd.action.name
            this.reason = reason
            value = reading.original
            unit = reading.unit.name
            scale = reading.precision
            day = reading.day.toString()
            time = reading.time.toString()
            zone = reading.zone
            offsetMinutes = reading.offset.totalSeconds / 60
            instantMinute = reading.instantMinute
            source = this@WeightRepository.source.name
            sourceInstance = space
            savedAt = System.currentTimeMillis()
        }
        if (entry == null) dao.insertRecord(WeightTables.Record().apply {
            recordId = cmd.record; spaceId = space; currentRevision = next.revisionId; pending = true
        })
        dao.insertRevision(next)
        if (entry != null && dao.advance(space, cmd.record, entry.currentRevision, next.revisionId) != 1)
            refuse("record.revisionConflict")
        if (requested != null) discard(requested)
        return next.toDomain()
    }

    private fun current(record: String): WeightVersion {
        val head = dao.record(space, record) ?: refuse("record.stateConflict")
        return dao.revision(space, head.currentRevision)?.toDomain() ?: refuse("storage.failed")
    }

    private fun WeightTables.Revision.toDomain(): WeightVersion {
        check(schemaVersion == 1 && spaceId == space && sourceInstance == space && source == this@WeightRepository.source.name)
        val reading = WeightFields(value, WeightUnit.valueOf(unit), day, time, zone, offsetMinutes).reading()
        check(reading.precision == scale && reading.instantMinute == instantMinute)
        return WeightVersion(recordId, revisionId, parentRevision, WeightAction.valueOf(action),
            reading, WeightSource.valueOf(source), reason, savedAt)
    }

    private fun WeightTables.Draft.toDomain() = WeightDraft(draftId, editVersion, operationId, recordId,
        parentRevision, WeightFields(value, WeightUnit.valueOf(unit), day, time, zone, offsetMinutes, reason), updatedAt)

    private fun WeightDraft.toRow() = WeightTables.Draft().also {
        it.spaceId = space
        it.draftId = id
        it.editVersion = version
        it.operationId = operation
        it.recordId = record
        it.parentRevision = parent
        it.value = fields.value
        it.unit = fields.unit.name
        it.day = fields.day
        it.time = fields.time
        it.zone = fields.zone
        it.offsetMinutes = fields.offsetMinutes
        it.reason = fields.reason
        it.updatedAt = updatedAt
    }

    private fun digest(cmd: WeightChange, reason: String): String {
        val fields = cmd.draft?.fields
        val bytes = ByteArrayOutputStream()
        DataOutputStream(bytes).use { stream ->
            listOf("weight/1", space, source.name, cmd.record, cmd.parent, cmd.action.name, reason,
                cmd.draft?.id, cmd.draft?.version?.toString(), fields?.value, fields?.unit?.name,
                fields?.day, fields?.time, fields?.zone, fields?.offsetMinutes?.toString()).forEach {
                if (it == null) stream.writeInt(-1) else {
                    val value = it.toByteArray(Charsets.UTF_8)
                    stream.writeInt(value.size)
                    stream.write(value)
                }
            }
        }
        return MessageDigest.getInstance("SHA-256").digest(bytes.toByteArray()).joinToString("") { "%02x".format(it) }
    }
}
