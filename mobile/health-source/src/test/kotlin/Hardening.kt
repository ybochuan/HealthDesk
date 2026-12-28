package org.healthdesk.source

import java.time.Instant
import org.healthdesk.contract.*

private val source = Source("fixture", "CN", "hardening", Transport.API)
private val capability = Capability(Metric.WEIGHT, changes = true, idleCheckpoint = true)
private val start = Instant.parse("2026-12-01T00:00:00Z")
private val grant = Permit(source, ReadScope(SpaceLease("A", "slot", 1, Mode.SELF), Capture.SYSTEM, source.instance),
    "partition", 1, capability, start, start.plusSeconds(60))
private val row = Change("issuer", "r1", "client", 1, Point("60", "kg", start, "Asia/Shanghai", "+08:00"))
private val registry = Registry.legacyFixture(listOf(source to capability))

internal fun hardening() {
    val failures = buildList {
        val writes = mutableListOf<Commit>()
        val owner = Owner.synthetic { batch ->
            writes.add(batch)
            if (writes.size == 1) throw java.io.IOException("synthetic lost acknowledgement after write")
            CommitOutcome.COMMITTED
        }
        val reader = Reader(registry, grant, owner) { grant }
        if (reader.api { _, _ -> Page(listOf(row), "c1") } != Status.COMMIT_UNKNOWN) add("unknown classified retry")
        check(reader.snapshot().phase == Phase.COMMIT_UNKNOWN && reader.view() == null)
        check(reader.api { _, _ -> error("must not fetch unresolved") } == Status.COMMIT_UNKNOWN)
        check(reader.reconcile() == Status.COMMIT_UNKNOWN)
        if (writes.size != 1) add("unknown permits second submit")
        val good = Reader(registry, grant, fixtureOwner) { grant }
        check(good.api { _, _ -> Page(listOf(row), "c1") } == Status.STAGED)
        val peerSource = source.copy(instance = "peer")
        val peerGrant = grant.copy(source = peerSource, scope = grant.scope.copy(sourceInstance = "peer"))
        val uninitialized = Reader(Registry.legacyFixture(listOf(peerSource to capability)), peerGrant, fixtureOwner) { peerGrant }
        if (select(listOf(good, uninitialized), source) == null) add("uninitialized peer blocks chosen source")
        val nano = row.copy(id="nano", body=(row.body as Point).copy(at=start.plusNanos(1)))
        if (good.api { _, _ -> Page(listOf(nano), "c2") } != Status.REVIEW_REQUIRED) add("submillisecond accepted without review")
        check(good.snapshot().phase == Phase.REVIEW_REQUIRED && good.view() == null)
        check(good.snapshot().lastComplete!!.single().original == row)
        check(good.api { c, _ -> check(c == "c1"); Page(listOf(row.copy(id="millis", body=(row.body as Point).copy(at=start.plusMillis(1)))), "c2") } == Status.STAGED)
    }
    check(failures.isEmpty()) { failures }
    r0YearBoundaries()
    reconciliation()
    storageDenial()
    selection()
    println("PASS U05d review regressions, exact reconciliation, precision review and explicit source selection")
}

private fun reconciliation() {
    var commits = 0
    var lookups = 0
    var live: Permit? = grant
    var resolution = CommitOutcome.UNKNOWN
    var attempt: Commit? = null
    var interruptLookup = false
    var denyLookup = false
    val storage = object : Storage {
        override fun commit(batch: Commit): CommitOutcome {
            commits++
            attempt = batch
            return if (commits == 1) CommitOutcome.COMMITTED else CommitOutcome.UNKNOWN
        }
        override fun reconcile(batch: Commit): CommitOutcome {
            lookups++
            check(batch === attempt && batch.operationId == attempt!!.operationId)
            if (interruptLookup) throw java.io.IOException("lost reconciliation response")
            if (denyLookup) live = null
            return resolution
        }
    }
    val owner = Owner.synthetic(storage)
    val reader = Reader(registry, grant, owner) { live }
    check(reader.api { _, _ -> Page(listOf(row), "c1") } == Status.STAGED)
    val r2 = row.copy(id="r2")
    // The original pending attempt must include all of the staged trace; no write on intermediate page.
    check(reader.api { _, _ -> Page(listOf(r2), continuation="p2") } == Status.STAGED)
    check(commits == 1 && reader.snapshot().phase == Phase.PARTIAL)
    check(reader.api { c,p -> check(c=="c1" && p=="p2"); Page(emptyList(), "c2") } == Status.COMMIT_UNKNOWN)
    check(reader.snapshot().stale && reader.snapshot().lastComplete!!.single().original == row)
    val frozen = attempt!!
    check(frozen.rows.size == 2 && frozen.previous == "c1" && frozen.checkpoint == "c2")
    check(reader.api { _, _ -> error("fetch while unresolved") } == Status.COMMIT_UNKNOWN)
    interruptLookup = true
    check(reader.reconcile() == Status.COMMIT_UNKNOWN && commits == 2)
    interruptLookup = false
    resolution = CommitOutcome.COMMITTED
    check(reader.reconcile() == Status.UNCHANGED && commits == 2)
    check(reader.view()!!.map { it.original.id }.toSet() == setOf("r1","r2"))
    check(reader.reconcile() == Status.INVALID)
    check(reader.api { c,p -> check(c=="c2" && p==null); Page(listOf(r2.copy(version=2)), "c3") } == Status.COMMIT_UNKNOWN)
    val oldId = attempt!!.operationId
    resolution = CommitOutcome.NOT_COMMITTED
    check(reader.reconcile() == Status.RETRY)
    check(reader.api { c,p -> check(c=="c2" && p==null); Page(listOf(r2.copy(version=2)), "c3") } == Status.COMMIT_UNKNOWN)
    check(attempt!!.operationId != oldId && commits == 4)
    resolution = CommitOutcome.COMMITTED
    denyLookup = true
    check(reader.reconcile() == Status.DENIED)
    check(reader.snapshot().phase == Phase.REVOKED && reader.snapshot().lastComplete == null)
    live = grant
    check(reader.reconcile() == Status.DENIED && reader.api { _, _ -> error("revoked") } == Status.DENIED)
    check(lookups == 4)
}

private fun selection() {
    val a = Reader(registry, grant, fixtureOwner) { grant }
    check(a.api { _, _ -> Page(listOf(row),"c") } == Status.STAGED)
    val otherSource = source.copy(instance="other")
    val otherGrant = grant.copy(source=otherSource, scope=grant.scope.copy(sourceInstance="other"))
    var live: Permit? = otherGrant
    val b = Reader(Registry.legacyFixture(listOf(otherSource to capability)), otherGrant, fixtureOwner) { live }
    check(select(listOf(a,b),source)==a.view())
    check(select(listOf(a,b),otherSource)==null)
    check(b.api { _, _ -> Fault.UNAVAILABLE }==Status.UNAVAILABLE)
    check(select(listOf(a,b),source)==a.view())
    live=null
    check(select(listOf(a,b),source)==null)
}

private fun storageDenial() {
    var calls = 0
    val owner = Owner.synthetic {
        if (++calls == 1) CommitOutcome.COMMITTED else throw SecurityException("synthetic storage denial")
    }
    val reader = Reader(registry, grant, owner) { grant }
    check(reader.api { _, _ -> Page(listOf(row), "c1") } == Status.STAGED)
    check(reader.api { _, _ -> Page(listOf(row.copy(id="r2")), "c2") } == Status.DENIED)
    check(reader.snapshot().phase == Phase.REVOKED && reader.snapshot().lastComplete == null)
    check(reader.api { _, _ -> error("must not retry on denial") } == Status.DENIED)
}

private fun r0YearBoundaries() {
    val fixtures = listOf(
        Triple("+10000-01-01T00:00:00Z", "UTC", "+00:00"),
        Triple("0000-12-31T23:59:59Z", "UTC", "+00:00"),
        Triple("9999-12-31T23:00:00Z", "Asia/Shanghai", "+08:00"),
        Triple("0001-01-01T00:01:00Z", "Etc/GMT+8", "-08:00"),
        Triple("+1000000000-12-31T23:58:00Z", "UTC", "+00:00")
    )
    val failures = mutableListOf<String>()
    for ((text, zone, offset) in fixtures) {
        val at = Instant.parse(text)
        val p = grant.copy(from = at, until = at.plusSeconds(1))
        var commits = 0
        val reader = Reader(registry,p,Owner.synthetic { commits++; CommitOutcome.COMMITTED }) { p }
        val input = row.copy(body = (row.body as Point).copy(at = at,zone = zone,offset = offset))
        val status = runCatching { reader.api { _, _ -> Page(listOf(input),"c1") } }.getOrNull()
        if (status != Status.REVIEW_REQUIRED || commits != 0 || reader.view() != null)
            failures.add("$text/$zone status=$status commits=$commits")
        if (status == Status.REVIEW_REQUIRED) {
            check(reader.snapshot().phase == Phase.REVIEW_REQUIRED)
            check(reader.api { c, _ -> check(c == null); Fault.UNAVAILABLE } == Status.UNAVAILABLE)
        }
    }
    check(failures.isEmpty()) { failures }
    for (text in listOf("0001-01-01T00:00:00Z","9999-12-31T23:59:59.999Z")) {
        val at=Instant.parse(text)
        val p=grant.copy(from=at,until=at.plusSeconds(1))
        var commits=0
        val reader=Reader(registry,p,Owner.synthetic { commits++; CommitOutcome.COMMITTED }) { p }
        val input=row.copy(body=(row.body as Point).copy(at=at,zone="UTC",offset="+00:00"))
        check(reader.api { _, _ -> Page(listOf(input),"c1") } == Status.STAGED && commits==1)
    }
    val scoped = Reader(registry,grant,Owner.synthetic { error("outside grant must not commit") }) { grant }
    val outOfScope=row.copy(body=(row.body as Point).copy(at=Instant.parse("+10000-01-01T00:00:00Z"), zone="UTC", offset="+00:00"))
    check(scoped.api { _, _ -> Page(listOf(outOfScope), "outside") } == Status.INVALID)
    println("PASS R0 UTC/local year bounds, extreme Instant, no write/advance, valid edge years")
}
