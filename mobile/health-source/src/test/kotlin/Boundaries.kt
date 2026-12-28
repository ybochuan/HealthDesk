package org.healthdesk.source

import java.time.Instant
import org.healthdesk.contract.*

private val hc = Source("hc", "GLOBAL", "app1", Transport.SDK)
private val scale = Source("scale", "CN", "device1", Transport.BLE)
private val export = Source("export", "CN", "app2", Transport.FILE)
private val weight = Capability(Metric.WEIGHT, changes = true, deletes = true)
private val registry = Registry(mapOf(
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
    val reader = Reader(registry, permit) { live }
}

fun main() {
    check(runCatching { Registry(listOf(hc to weight, hc to weight)) }.exceptionOrNull() is IllegalArgumentException)
    for (vendor in listOf(Huawei, Oppo)) check(vendor.read(null) == Fault.UNAVAILABLE)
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
    check(normalized.kgOrBpm.toPlainString() == "60.12500" && normalized.original == row)
    check(a.sdk { check(it == "one"); Fault.RETRY } == Status.RETRY)
    check(a.sdk { check(it == "one"); Page(listOf(row), "two") } == Status.UNCHANGED)
    val update = row.copy(version = 2, point = point.copy(value = "62", unit = "kg"))
    for (invalid in listOf(point.copy(unit = "oz"), point.copy(zone = "Unknown"),
        point.copy(offset = "Z"), point.copy(at = at.plusSeconds(60)), point.copy(value = "1e8"))) {
        check(a.sdk { Page(listOf(update, row.copy(id = "other", point = invalid)), "three") } == Status.INVALID)
        check(a.view()!!.single() == normalized)
    }
    check(a.sdk { Page(List(101) { row }, "three") } == Status.INVALID)
    check(a.sdk { Page(listOf(update), "one") } == Status.INVALID)
    check(a.sdk { Page(listOf(update.copy(version = 1)), "three") } == Status.CONFLICT)
    check(a.sdk { Page(listOf(update.copy(client = "other")), "three") } == Status.CONFLICT)
    check(a.sdk { check(it == "two"); Page(listOf(update), "three") } == Status.STAGED)
    check(a.sdk { Page(listOf(row), "four") } == Status.UNCHANGED)
    val b = Fixture(grant(member = "B")).reader
    check(b.view()!!.isEmpty())
    check(b.sdk { Page(listOf(row), "one") } == Status.STAGED)
    check(a.sdk { check(it == "four"); Page(listOf(update.copy(point = null, version = 3)), "deleted") } == Status.STAGED)
    check(a.sdk { Page(listOf(update), "five") } == Status.UNCHANGED)
    check(a.view()!!.isEmpty() && b.view()!!.size == 1)
    check(a.sdk { Fault.EXPIRED } == Status.REBUILD)
    check(a.sdk { error("expired") } == Status.REBUILD)

    val ble = Fixture(grant(scale)).reader
    check(ble.sdk { error("wrong transport") } == Status.UNAVAILABLE)
    check(ble.ble { row } == Status.INVALID)
    val beat = row.copy(point = point.copy(value = "72", unit = "bpm"), client = null, version = null)
    check(ble.ble { beat } == Status.STAGED)
    check(ble.ble { beat.copy(point = null) } == Status.INVALID)
    check(ble.ble { beat.copy(point = beat.point!!.copy(value = "73")) } == Status.CONFLICT)
    val file = Fixture(grant(export)).reader
    val sample = row.copy(origin = "a".repeat(64), id = "line1", version = null, client = null)
    check(file.file { throw java.io.IOException("private path") } == Status.RETRY)
    check(file.view()!!.isEmpty())
    check(file.file { listOf(sample) } == Status.STAGED)
    check(file.file { listOf(sample) } == Status.UNCHANGED)
    check(file.file { listOf(row) } == Status.INVALID)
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
    val routes = Registry(listOf(api to weight, api to Capability(Metric.PULSE)))
    val apiGrant = grant().copy(source = api, scope = grant().scope.copy(sourceInstance = api.instance))
    val online = Reader(routes, apiGrant) { apiGrant }
    check(online.api(Huawei) == Status.UNAVAILABLE)
    check(online.api(Oppo) == Status.UNAVAILABLE)
    check(online.api { Page(listOf(row), "next") } == Status.STAGED)
    check(online.api { Fault.DENIED } == Status.DENIED)
    check(online.view() == null)
    check(online.api { error("no retry after denial") } == Status.DENIED)
    val stale = Fixture()
    check(stale.reader.sdk { Page(listOf(row.copy(point = null)), "x") } == Status.INVALID)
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
    val reader = Reader(registry, fenced.permit) { if (++checks < 3) fenced.permit else null }
    check(reader.sdk { Page(listOf(row), "ok") } == Status.DENIED)
    check(reader.view() == null)
    println("PASS synthetic boundaries")
    routes.matrix().forEach(::println)
    for (vendor in listOf(Huawei, Oppo)) println("${vendor.javaClass.simpleName} API ${vendor.read(null)}")
    registry.matrix().forEach(::println)
}
