package org.healthdesk.source

import java.time.Instant
import org.healthdesk.contract.*

private val hc = Source("hc", "GLOBAL", "app1", Transport.SDK)
private val scale = Source("scale", "CN", "device1", Transport.BLE)
private val export = Source("export", "CN", "app2", Transport.FILE)
private val weight = Capability(Metric.WEIGHT, changes = true, deletes = true, idleCheckpoint = true)
private val registry = Registry.legacyFixture(mapOf(
    hc to weight, scale to Capability(Metric.PULSE), export to Capability(Metric.WEIGHT)
).toList())
private val at = Instant.parse("2026-12-01T00:00:00Z")
private val point = Point("60125.00", "g", at, "Asia/Shanghai", "+08:00")
private val row = Change("issuer", "r1", "client", 1, point)
private fun grant(source: Source = hc, member: String = "A") = Permit(
    source, ReadScope(SpaceLease(member, "slot", 1, Mode.SELF), Capture.SYSTEM, source.instance),
    "partition", 1, registry.lookup(source)!!, at, at.plusSeconds(60)
)
private class Fixture(val permit: Permit = grant()) {
    var live: Permit? = permit
    val reader = Reader(registry, permit, fixtureOwner) { live }
}

private fun regressionProbes() {
    val source = Source("fixture", "CN", "probe", Transport.API)
    val permit = grant().copy(source = source, scope = grant().scope.copy(sourceInstance = source.instance))
    val r = Reader(Registry.legacyFixture(listOf(source to weight)), permit, fixtureOwner) { permit }
    check(r.snapshot().phase == Phase.UNREAD)
    val failures = buildList {
        if (r.view() != null || select(listOf(r), source) != null) add("unread")
        check(r.api(Huawei) == Status.UNAVAILABLE)
        if (r.view() != null || select(listOf(r), source) != null) add("disabled")
        check(r.snapshot().phase == Phase.UNAVAILABLE && r.snapshot().lastComplete == null)
        check(r.api { _, _ -> Page(listOf(row), "c1") } == Status.STAGED)
        for (fault in listOf(Fault.RETRY, Fault.UNAVAILABLE)) {
            r.api { _, _ -> fault }
            check(r.snapshot().stale && r.snapshot().lastComplete!!.single().original == row)
            if (r.view() != null || select(listOf(r), source) != null) add("stale $fault")
        }
        if (r.api { _, _ -> Page(emptyList(), "c1") } != Status.UNCHANGED) add("idle c1")
    }
    check(failures.isEmpty()) { failures }
    repeat(70) {
        check(r.api { c, p ->
            check(c == "c1" && p == null && r.snapshot().phase == Phase.READING)
            check(r.api { _, _ -> error("nested fetch") } == Status.CONFLICT)
            Page(emptyList(), c)
        } == Status.UNCHANGED)
    }
    check(r.view()!!.single().original == row)
    check(r.api { _, _ -> Page(listOf(row), "c1") } == Status.CONFLICT)
    check(r.snapshot().phase == Phase.CONFLICT && r.view() == null)
    check(r.api { _, _ -> Page(listOf(row.copy(id = "r2")), continuation = "p") } == Status.STAGED)
    check(r.snapshot().phase == Phase.PARTIAL && r.snapshot().lastComplete!!.size == 1)
    check(r.api { _, _ -> Page(emptyList(), "c1") } == Status.CONFLICT)
    check(r.api { c, p -> check(c == "c1" && p == "p"); Page(emptyList(), "c2") } == Status.UNCHANGED)
    check(r.view()!!.size == 2 && r.snapshot().phase == Phase.DATA)
    check(r.api { _, _ -> Page(emptyList(), "c1") } == Status.INVALID)
    check(r.api { _, _ -> Fault.EXPIRED } == Status.REBUILD)
    check(r.snapshot().phase == Phase.REBUILD && r.snapshot().lastComplete == null)
    val strict = permit.copy(rights = weight.copy(idleCheckpoint = false))
    val empty = Reader(Registry.legacyFixture(listOf(source to strict.rights)), strict, fixtureOwner) { strict }
    check(empty.api { _, _ -> Page(emptyList(), "c") } == Status.UNCHANGED)
    check(empty.snapshot().phase == Phase.EMPTY && empty.view()!!.isEmpty())
    check(empty.api { _, _ -> Page(emptyList(), "c") } == Status.INVALID)
    check(empty.api { _, _ -> Fault.DENIED } == Status.DENIED)
    check(empty.snapshot().phase == Phase.REVOKED && empty.snapshot().lastComplete == null)
    println("PASS U05a lifecycle, idle checkpoint, partial/recovery, reentry and denial")
}

fun main() {
    scalarQualityContract()
    dailyIdentityContract()
    callbackQualityContract()
    fileBindingQualityContract()
    exerciseContract()
    sportInputsContract()
    sportCloudContract()
    fitContract()
    xmlContract()
    telemetryContract()
    independentFit()
    independentXml()
    xingzheJsonContract()
    hardening()
    vendorReview()
    bindingContract()
    bodyFatContract()
    regressionProbes()
    domains(grant(), row)
    ownership(grant(), row)
    reserved()
    check(runCatching { Registry.legacyFixture(listOf(hc to weight, hc to weight)) }.exceptionOrNull() is IllegalArgumentException)
    for (vendor in listOf(Huawei, Oppo)) check(vendor.read(null, null) == Fault.UNAVAILABLE)
    val denied = Fixture()
    denied.live = null
    check(denied.reader.sdk { error("must not invoke") } == Status.DENIED)
    for (bad in listOf(grant(member = "B"), grant().copy(generation = 2),
        grant().copy(rights = weight.copy(deletes = false)), grant().copy(account = "other"))) {
        val f = Fixture()
        check(f.reader.sdk { f.live = bad; Page(listOf(row), "late") } == Status.DENIED)
        f.live = f.permit
        check(f.reader.view() == null)
    }
    val a = Fixture().reader
    check(a.sdk { check(it == null); Page(listOf(row), "one") } == Status.STAGED)
    val normalized = a.view()!!.single()
    check((normalized.value as Scalar).amount.toPlainString() == "60.12500" && normalized.original == row)
    check(a.sdk { check(it == "one"); Fault.RETRY } == Status.RETRY)
    check(a.sdk { check(it == "one"); Page(listOf(row), "two") } == Status.UNCHANGED)
    val update = row.copy(version = 2, body = point.copy(value = "62", unit = "kg"))
    for (invalid in listOf(point.copy(unit = "oz"), point.copy(zone = "Unknown"),
        point.copy(offset = "Z"), point.copy(at = at.plusSeconds(60)), point.copy(value = "1e8"))) {
        check(a.sdk { Page(listOf(update, row.copy(id = "other", body = invalid)), "three") } == Status.INVALID)
        check(a.view() == null && a.snapshot().lastComplete!!.single() == normalized)
    }
    check(a.sdk { Page(List(101) { row }, "three") } == Status.INVALID)
    check(a.sdk { Page(listOf(update), "one") } == Status.INVALID)
    check(a.sdk { Page(listOf(update.copy(version = 1)), "three") } == Status.CONFLICT)
    check(a.sdk { Page(listOf(update.copy(client = "other")), "three") } == Status.CONFLICT)
    check(a.sdk { check(it == "two"); Page(listOf(update), "three") } == Status.STAGED)
    check(a.sdk { Page(listOf(row), "four") } == Status.UNCHANGED)
    val b = Fixture(grant(member = "B")).reader
    check(b.view() == null && b.snapshot().phase == Phase.UNREAD)
    check(b.sdk { Page(listOf(row), "one") } == Status.STAGED)
    check(a.sdk { check(it == "four"); Page(listOf(update.copy(body = Delete, version = 3)), "deleted") } == Status.STAGED)
    check(a.sdk { Page(listOf(update), "five") } == Status.UNCHANGED)
    check(a.view()!!.isEmpty() && b.view()!!.size == 1)
    check(a.sdk { Fault.EXPIRED } == Status.REBUILD)
    check(a.sdk { error("expired") } == Status.REBUILD)

    val ble = Fixture(grant(scale)).reader
    check(ble.sdk { error("wrong transport") } == Status.UNAVAILABLE)
    check(ble.ble { row } == Status.INVALID)
    val beat = row.copy(body = point.copy(value = "72", unit = "bpm"), client = null, version = null)
    check(ble.ble { beat } == Status.STAGED)
    check(ble.ble { beat.copy(body = Delete) } == Status.INVALID)
    check(ble.ble { beat.copy(body = (beat.body as Point).copy(value = "73")) } == Status.CONFLICT)
    val file = Fixture(grant(export)).reader
    val sample = row.copy(origin = "a".repeat(64), id = "line1", version = null, client = null)
    check(file.file { throw java.io.IOException("private path") } == Status.RETRY)
    check(file.view() == null && file.snapshot().phase == Phase.RETRY)
    check(file.file { listOf(sample) } == Status.STAGED)
    check(file.file { listOf(sample) } == Status.UNCHANGED)
    check(file.file { listOf(row) } == Status.INVALID)
    check(file.file { listOf(sample) } == Status.UNCHANGED)
    val other = Fixture(grant(hc)).reader
    check(other.sdk { Page(listOf(row), "start") } == Status.STAGED)
    check(select(listOf(other, file), null) == null)
    check(select(listOf(other, file), export) == file.view())
    check(select(listOf(other, b), hc) == null)
    check(select(listOf(other, ble), hc) == null)
    val bounded = Fixture().reader
    repeat(64) { n -> check(bounded.sdk { Page(emptyList(), "token$n") } == Status.UNCHANGED) }
    check(bounded.sdk { error("must stop before page 65") } == Status.REBUILD)
    check(bounded.view() == null)

    val api = Source("fixture", "CN", "remote1", Transport.API)
    val routes = Registry.legacyFixture(listOf(api to weight, api to Capability(Metric.PULSE)))
    val apiGrant = grant().copy(source = api, scope = grant().scope.copy(sourceInstance = api.instance))
    val online = Reader(routes, apiGrant, fixtureOwner) { apiGrant }
    val foreign = Fixture(grant(export).copy(account = "partition2")).reader
    check(foreign.file { listOf(sample) } == Status.STAGED)
    val independent = Fixture(grant(export).copy(generation = 7))
    check(independent.reader.file { listOf(sample) } == Status.STAGED)
    check(select(listOf(other, independent.reader), export) == independent.reader.view())
    val oldScope = grant(export).scope
    val newSession = Fixture(grant(export).copy(scope = oldScope.copy(lease = oldScope.lease.copy(epoch = 2))))
    check(select(listOf(newSession.reader, other), hc) == null)
    independent.live = null
    val snapshotGrant = apiGrant.copy(rights = Capability(Metric.PULSE))
    val snapshot = Reader(routes, snapshotGrant, fixtureOwner) { snapshotGrant }
    val violations = buildList {
        if (select(listOf(other, foreign), export) != null) add("mixed account")
        if (select(listOf(independent.reader, other), hc) != null) add("revoked peer")
        if (snapshot.api { _, _ -> Page(listOf(beat), continuation = "page2") } != Status.STAGED) add("paged snapshot")
    }
    check(violations.isEmpty()) { violations }
    check(snapshot.view() == null)
    check(snapshot.api { checkpoint, page ->
        check(checkpoint == null && page == "page2")
        Page(emptyList(), continuation = "page2")
    } == Status.INVALID)
    check(snapshot.api { _, _ -> Page(emptyList(), checkpoint = "wrong") } == Status.INVALID)
    check(snapshot.api { checkpoint, page ->
        check(checkpoint == null && page == "page2")
        Page(emptyList())
    } == Status.UNCHANGED)
    check(snapshot.view()!!.single().original == beat)
    check(snapshot.api { _, _ -> error("snapshot finished") } == Status.COMPLETE)
    check(online.api(Huawei) == Status.UNAVAILABLE)
    check(online.api(Oppo) == Status.UNAVAILABLE)
    check(online.api { _, _ -> Page(listOf(row), checkpoint = "next") } == Status.STAGED)
    check(online.api { checkpoint, page ->
        check(checkpoint == "next" && page == null)
        Page(listOf(update), continuation = "next")
    } == Status.STAGED)
    check(online.api { _, _ -> Page(emptyList(), "c2", "p3") } == Status.INVALID)
    check(online.api { _, _ -> Page(emptyList()) } == Status.INVALID)
    check(online.api { _, _ -> Fault.RETRY } == Status.RETRY)
    check(online.api { checkpoint, page ->
        check(checkpoint == "next" && page == "next")
        Page(emptyList(), checkpoint = "c2")
    } == Status.UNCHANGED)
    check(online.view()!!.single().original == update)
    check(online.api { checkpoint, page ->
        check(checkpoint == "c2" && page == null)
        Fault.DENIED
    } == Status.DENIED)
    check(online.view() == null)
    check(online.api { _, _ -> error("no retry after denial") } == Status.DENIED)
    val stale = Fixture()
    check(stale.reader.sdk { Page(listOf(row.copy(body = Delete)), "x") } == Status.INVALID)
    check(stale.reader.sdk { Page(listOf(row), "x") } == Status.STAGED)
    stale.live = null
    check(stale.reader.view() == null)
    check(runCatching { grant().copy(scope = grant().scope.copy(
        lease = grant().scope.lease.copy(mode = Mode.DELEGATE))) }.isFailure)
    val lost = Fixture().reader
    check(lost.sdk { throw SecurityException("private identifier") } == Status.DENIED)
    check(lost.view() == null)
    val fenced = Fixture()
    var checks = 0
    val reader = Reader(registry, fenced.permit, fixtureOwner) { if (++checks < 3) fenced.permit else null }
    check(reader.sdk { Page(listOf(row), "ok") } == Status.DENIED)
    check(reader.view() == null)
    println("PASS synthetic boundaries (fixture matrix only, no real integrations)")
    routes.fixtureRows().forEach(::println)
    for (vendor in listOf(Huawei, Oppo)) println("${vendor.javaClass.simpleName} API ${vendor.read(null, null)}")
    registry.matrix().forEach(::println)
}
