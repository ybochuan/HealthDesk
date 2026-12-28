package org.healthdesk.source

import java.time.Instant
import java.time.LocalDate
import org.healthdesk.contract.*

internal fun domains(base: Permit, row: Change) {
    val start = Instant.parse("2026-12-01T00:00:00Z")
    val end = start.plusSeconds(86400)
    val a = SleepMoment(start, 0, "UTC")
    val b = SleepMoment(end, 0, "UTC")
    val routes = Registry.legacyFixture(listOf(Metric.SLEEP, Metric.DAILY_STEPS).map {
        base.source to Capability(it, changes = true, deletes = true)
    })
    fun reader(metric: Metric, asOf: Instant = end): Reader {
        val permit = base.copy(rights = routes.lookup(base.source, metric)!!, until = end, observedAt = asOf)
        return Reader(routes, permit, fixtureOwner) { permit }
    }
    val sleep = reader(Metric.SLEEP)
    val stages = mutableListOf(SleepStage("deep", start, start.plusSeconds(60)))
    val interval = SleepInterval(a, b, stages)
    check(sleep.sdk { Page(listOf(row.copy(body = interval)), "s1") } == Status.STAGED)
    stages.clear()
    val sample = sleep.view()!!.single()
    check((sample.original.body as SleepInterval).stages!!.size == 1)
    val valid = (sample.value as SleepSummary).assessment
    check(valid.knownAsleepMillis == 60000L && valid.netAsleepMillis == null)
    val stage = SleepStage("awake", start, end)
    for (bad in listOf(interval.copy(stages = listOf(stage, stage)),
        interval.copy(start = a.copy(zoneId = null), stages = null),
        interval.copy(end = b.copy(instant = end.plusSeconds(1)), stages = null))) {
        check(sleep.sdk { Page(listOf(row.copy(body = bad)), "s2") } == Status.INVALID)
    }
    val sources = mutableListOf(StepOrigin("issuer", null, StepOriginKind.VENDOR_APP, 1, "UTC"))
    val day = StepSample(LocalDate.parse("2026-12-01"), a, b, 0, StepPresence.VALUE, "count",
        DailyStepRules.RULE, true, sources)
    val steps = reader(Metric.DAILY_STEPS)
    fun event(d: StepSample, v: Long = 1) = row.copy(body = DaySteps(d), version = v)
    check(reader(Metric.DAILY_STEPS, end.minusSeconds(1)).sdk {
        Page(listOf(event(day)), "early")
    } == Status.INVALID)
    for (bad in listOf(day.copy(sources = emptyList()), day.copy(unit = "m"),
        day.copy(value = null, presence = StepPresence.NO_RECORD, sources = emptyList()),
        day.copy(presence = StepPresence.PROVISIONAL))) {
        check(steps.sdk { Page(listOf(event(bad)), "d1") } == Status.INVALID)
    }
    check(steps.sdk { Page(listOf(event(day)), "d1") } == Status.STAGED)
    val zero = steps.view()!!.single()
    check((zero.value as DayTotal).fact.count == 0L)
    val missing = day.copy(value = null, presence = StepPresence.EXPLICIT_MISSING)
    check(steps.sdk { Page(listOf(event(missing, 2)), "d2") } == Status.STAGED)
    sources.clear()
    check((zero.original.body as DaySteps).raw.sources.size == 1)
    check((steps.view()!!.single().value as DayTotal).fact.count == null)
    check(steps.sdk { Page(listOf(row.copy(body = Delete, version = 3)), "d3") } == Status.STAGED)
    check(steps.snapshot().phase == Phase.EMPTY)
    check(steps.sdk { Page(listOf(zero.original), "d4") } == Status.UNCHANGED)
    check(steps.view()!!.isEmpty())
    println("PASS U05b interval/segments, closed days, missing vs zero, frozen provenance, delete replay")
    routes.fixtureRows().forEach(::println)
}
