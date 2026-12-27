package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.security.SecureRandom
import java.time.Instant
import org.junit.Assert.*
import org.junit.Test

class OutboxTest {
    private val ctx = InstrumentationRegistry.getInstrumentation().targetContext
    private val file = File(ctx.noBackupFilesDir, newId())
    private val key = ByteArray(32).also(SecureRandom()::nextBytes)
    private val grant = WeightGrant(newId(), Slot.A, "a".repeat(32), "b".repeat(32), 4294967295L,
        Instant.parse("2026-01-01T00:00:00Z"), Instant.parse("2027-01-01T00:00:00Z"), false)

    private fun open() : OpenMember {
        System.loadLibrary("sqlcipher")
        return MemberStore.attach(ctx, file.path, Slot.A, grant.space, key.copyOf(), !file.exists())
    }

    private fun OpenMember.add(parent: String? = null) = writeWeight({ true }) {
        val base = beginDraft(parent, WeightUnit.kg, null)
        val saved = saveDraft(base.copy(version = base.version + 1, operation = newId(),
            fields = WeightFields("62.40", WeightUnit.kg, "2026-02-12", "09:02",
                "Asia/Shanghai", 480, "private-reason")))
        change(WeightChange(saved.operation, saved.record, saved.parent,
            if (parent == null) WeightAction.ADD else WeightAction.CORRECT, saved))
    }

    private fun reject(work: () -> Unit) = assertTrue(runCatching(work).isFailure)

    @Test fun restartRequiresOriginalReceiptAndCurrentTask() {
        val original = open().use { member ->
            val box = member.outbox(grant) { true }
            val fact = member.add()
            val id = box.freeze(fact.record, fact.revision)
            val task = box.claim(id)
            reject { box.claim(id) }
            val json = task.bytes.decodeToString()
            assertTrue(json.contains("\"value\":\"62.40\""))
            assertTrue(json.contains("2026-02-12T01:02:00.000Z"))
            assertFalse(json.contains("private-reason"))
            task
        }
        open().use { member ->
            val box = member.outbox(grant) { true }
            val id = box.keys().single()
            assertEquals(original.key, id)
            assertEquals(DeliveryState.UNKNOWN, box.state(id))
            reject { box.claim(id) }
            val lookup = box.query(id)
            reject { box.finish(original, id, 200, "committed") }
            assertEquals(DeliveryState.UNKNOWN, box.finish(lookup, id.copy(generation = 1), 200, "committed"))
            assertEquals(DeliveryState.PENDING, box.finish(box.query(id), id, 202, "pending"))
            assertEquals(DeliveryState.COMMITTED, box.finish(box.query(id), id, 200, "committed"))
            assertEquals(DeliveryState.COMMITTED, box.finish(original, id, 202, "pending"))
            reject { box.query(id) }
        }
    }

    @Test fun staleVersionAndScopeRefusedWithoutChangingTheBatch() {
        open().use { member ->
            val box = member.outbox(grant) { true }
            val fact = member.add()
            val frozen = box.freeze(fact.record, fact.revision)
            reject { box.freeze(fact.record, fact.revision) }
            reject { member.outbox(grant.copy(slot = Slot.B)) { true } }
            reject { member.outbox(grant.copy(slotId = "c".repeat(32))) { true }.claim(frozen) }
            reject { member.outbox(grant.copy(generation = 1)) { true }.claim(frozen) }
            reject { member.outbox(grant.copy(binding = "c".repeat(32))) { true }.claim(frozen) }
            val changed = member.add(fact.record)
            reject { box.claim(frozen) }
            box.cancel(frozen)
            assertEquals(DeliveryState.CANCELLED, box.state(frozen))
            reject { box.freeze(fact.record, fact.revision) }
            val outside = grant.copy(until = Instant.parse("2026-02-12T01:02:00Z"))
            reject { member.outbox(outside) { true }.freeze(changed.record, changed.revision) }
            val id = box.freeze(changed.record, changed.revision)
            val task = box.claim(id)
            assertTrue(task.bytes.decodeToString().contains("\"revision\":2"))
            reject { task.bytes }
            assertEquals(DeliveryState.UNKNOWN, box.finish(task, id.copy(digest = "0".repeat(64)), 200, "committed"))
            val q = box.query(id)
            reject { q.bytes }
            reject { box.query(id) }
            assertEquals(DeliveryState.UNKNOWN, box.finish(q, id.copy(batch = "other"), 200, "rejected"))
            assertEquals(DeliveryState.REJECTED, box.finish(box.query(id), id, 200, "rejected"))
            reject { box.freeze(changed.record, changed.revision) }
            assertEquals(changed, member.readWeight { history(changed.record).first() })
        }
    }

    @Test fun leaseRollbackSingleUseAndPendingBlockDuplicateSends() {
        open().use { member ->
            val scope = grant.copy(once = true)
            val box = member.outbox(scope) { true }
            val first = member.add()
            val second = member.add()
            var checks = 0
            val revoked = member.outbox(scope) { ++checks < 4 }
            reject { revoked.freeze(first.record, first.revision) }
            assertTrue(box.keys().isEmpty())
            val a = box.freeze(first.record, first.revision)
            val b = box.freeze(second.record, second.revision)
            val task = box.claim(a)
            task.bytes.fill(0)
            reject { box.claim(b) }
            assertEquals(DeliveryState.PENDING, box.finish(task, a, 202, "pending"))
            reject { box.claim(b) }
            assertEquals(DeliveryState.UNKNOWN, box.finish(box.query(a), null, 503, ""))
            reject { box.claim(b) }
            assertEquals(DeliveryState.COMMITTED, box.finish(box.query(a), a, 200, "committed"))
            reject { box.claim(b) }
        }
    }

    @Test fun retryAfterSurvivesReopenAndBootWithoutSendingAgain() {
        var boot = 7
        var tick = 120000L
        val clock = { Pair(boot, tick) }
        val id = open().use { member ->
            val box = member.outbox(grant, clock) { true }
            val w = member.add()
            val id = box.freeze(w.record, w.revision)
            val t = box.claim(id)
            assertEquals(DeliveryState.UNKNOWN, box.finish(t, null, 429, ""))
            reject { box.query(id) }
            id
        }
        open().use { member ->
            val box = member.outbox(grant, clock) { true }
            tick += 59999L
            reject { box.query(id) }
            tick++
            assertEquals(DeliveryState.UNKNOWN, box.finish(box.query(id), null, 429, ""))
            boot++
            tick = 0L
            reject { box.query(id) }
            tick = 59999L
            reject { box.query(id) }
            tick++
            val q = box.query(id)
            assertEquals(DeliveryState.COMMITTED, box.finish(q,id,200,"committed"))
            reject { box.claim(id) }
        }
    }

    @Test fun revokedAfterClaimCannotDeliverOrConsumeTheBody() {
        var live = true
        val id = open().use { member ->
            val box = member.outbox(grant) { live }
            val fact = member.add()
            val id = box.freeze(fact.record, fact.revision)
            val task = box.claim(id)
            live = false
            reject { task.bytes }
            reject { box.finish(task, id, 200, "committed") }
            id
        }
        open().use { member ->
            val box = member.outbox(grant) { true }
            assertEquals(DeliveryState.UNKNOWN, box.state(id))
            assertEquals(DeliveryState.UNKNOWN, box.finish(box.query(id), null, 403, ""))
            assertTrue(box.paused(id))
            reject { box.query(id) }
        }
    }
}
