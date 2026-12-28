package org.healthdesk.source

import java.time.Duration

internal fun sportPermit(name: String = "exercise", transport: Transport = Transport.SDK) =
    testPermit(name, Metric.EXERCISE, "unit-a", transport).copy(rights = Capability(Metric.EXERCISE))

internal fun span(a: Long, b: Long) = Interval(bindFrom.plusSeconds(a), bindFrom.plusSeconds(b))
internal fun session() = ExerciseSession(Sport.CYCLING, span(0,60), "Asia/Shanghai", "+08:00", "+08:00",
    distance = Reading(Field.DISTANCE, "100.000", "m", Statistic.CUMULATIVE),
    pauses = listOf(span(5,10)), laps = listOf(span(0,30),span(30,60)), segments = listOf(span(10,20)))

internal fun exerciseContract() {
    val p = sportPermit()
    val writes = mutableListOf<Commit>()
    val owner = Owner.synthetic { writes.add(it); CommitOutcome.COMMITTED }
    val r = testReader(p,owner)
    val zero = Reading(Field.POWER,"0","W")
    val a = Observation(bindFrom,zero)
    val b = Observation(bindFrom.plusSeconds(1),zero.copy(raw=null))
    val points = mutableListOf(a,b)
    val ok = session().copy(samples=points)
    fun read(s: ExerciseSession, id: String = "r"): Status =
        testReader(p,owner).bound(testPort(p,owner) { goodReply(it,listOf(testChange(id,s))) })
    for (bad in listOf(ok.copy(window=span(-1,30)), ok.copy(window=span(0,61)), ok.copy(zone="wrong"),
        ok.copy(endOffset="+07:00"), ok.copy(pauses=listOf(span(1,4),span(3,6))),
        ok.copy(laps=listOf(span(0,5),span(4,7))), ok.copy(segments=listOf(span(5,5))),
        ok.copy(samples=listOf(b,a)), ok.copy(samples=listOf(a,a)), ok.copy(samples=List(4097){a}),
        ok.copy(samples=listOf(a.copy(at=bindUntil))), ok.copy(samples=listOf(a.copy(at=bindFrom.plusSeconds(6)))),
        ok.copy(distance=zero), ok.copy(samples=listOf(a.copy(reading=zero.copy(unit="kW")))),
        ok.copy(samples=listOf(a.copy(reading=zero.copy(raw="-1")))),
        ok.copy(samples=listOf(a.copy(reading=ok.distance!!),b.copy(reading=ok.distance.copy(raw="2"))))))
        check(read(bad)==Status.INVALID)
    check(read(ok.copy(sport=Sport.UNKNOWN))==Status.REVIEW_REQUIRED && writes.isEmpty())
    val port = testPort(p,owner) { goodReply(it,listOf(testChange(body=ok),testChange(body=ok),testChange("other",ok))) }
    check(r.bound(port)==Status.STAGED && r.bound(port)==Status.UNCHANGED)
    check(writes.size==1 && r.view()!!.size==2)
    points.clear()
    val result = r.view()!!.first().value as ExerciseSummary
    check(result.active==Duration.ofSeconds(55) && result.session.samples==listOf(a,b))
    check(result.session.distance!!.amount.toString()=="100.000")
    check(result.session.samples.map { it.reading.amount?.toString() }==listOf("0",null))
    check(runCatching { Registry.legacyFixture(listOf(p.source.copy(provider="fixture") to p.rights)) }.isFailure)
    val mixed = listOf(a.copy(reading=Reading(Field.ALTITUDE,"-8.003","m")),
        a.copy(reading=Reading(Field.SPEED,"3.2","m/s",Statistic.AVERAGE,Calculation.LOCAL)))
    check(read(ok.copy(samples=mixed))==Status.STAGED)
    val large = session().copy(samples=List(4096) { a.copy(at=bindFrom.plusMillis(it.toLong())) })
    val budget = testReader(p,owner)
    check(budget.bound(testPort(p,owner) {
        goodReply(it,List(5) { index -> testChange("id$index",large) })
    })==Status.REBUILD && budget.view()==null && writes.size==2)
    check(ExerciseRoute.read()==Fault.UNAVAILABLE && "GPS RESERVED/UNAVAILABLE" in Registry(emptyList()).matrix())
    println("PASS U07a exercise, bounded streams, intervals and replay")
}
