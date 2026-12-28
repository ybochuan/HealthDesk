package org.healthdesk.source

internal fun sportInputsContract() {
    val owner = Owner.synthetic { CommitOutcome.COMMITTED }
    for (profile in SportDevice.entries) {
        check(profile.read()==Fault.UNAVAILABLE)
        check(Registry(emptyList()).matrix().any { it.startsWith(profile.name+" ") })
        if (profile==SportDevice.ANT_PLUS) {
            check(profile.fields.isEmpty())
            continue
        }
        val p = sportPermit(profile.name,Transport.BLE)
        val fields = profile.fields.map { field ->
            Observation(bindFrom,Reading(field,"2",field.unit,
                if (field==Field.DISTANCE) Statistic.CUMULATIVE else Statistic.INSTANT))
        }
        val s = session().copy(sport=profile.sport ?: Sport.RUN,distance=null,samples=fields)
        val r = testReader(p,owner)
        var input = s.copy(samples=emptyList())
        val port = testPort(p,owner) { goodReply(it,listOf(testChange(body=input))) }
        check(r.bound(port)==Status.INVALID)
        input=s.copy(samples=fields+Observation(bindFrom,Reading(Field.ALTITUDE,"0","m")))
        check(r.bound(port)==Status.INVALID)
        input=s
        check(r.bound(port)==Status.STAGED && r.bound(port)==Status.UNCHANGED)
        check((r.view()!!.single().value as ExerciseSummary).session.samples==fields)
        val foreign=p.copy(source=p.source.copy(instance="unit-b"),scope=p.scope.copy(sourceInstance="unit-b"))
        check(testReader(p,owner).bound(testPort(foreign,owner){error("wrong peer")})==Status.INVALID)
        var live: Permit? = p
        val interrupted = testReader(p,owner){live}
        val late = testPort(p,owner){live=null; goodReply(it,listOf(testChange(body=s)))}
        check(interrupted.bound(late)==Status.DENIED)
        live=p.copy(generation=2)
        check(interrupted.bound(late)==Status.DENIED && interrupted.view()==null)
    }
    val cadence = SportDevice.FTMS_INDOOR_BIKE.decode(Field.CADENCE,171,"half-rpm")!!
    check(cadence.raw=="171" && cadence.unit=="half-rpm" && cadence.amount.toString()=="85.5")
    check(SportDevice.FTMS_INDOOR_BIKE.decode(Field.CADENCE,null,"half-rpm")!!.amount==null)
    check(SportDevice.HRS.decode(Field.CADENCE,171,"half-rpm")==null)
    check(SportDevice.RSC.decode(Field.SPEED,384,"1/256-m/s")!!.amount!!.compareTo("1.5".toBigDecimal())==0)
    check(SportDevice.RSC.decode(Field.SPEED,384,"unknown")==null)
    check(SportDevice.HRS.decode(Field.HEART_RATE,301,"bpm")==null)
    check(SportDevice.HRS.decode(Field.HEART_RATE,0,"bpm")==null)
    val zeroHrs=sportPermit("HRS",Transport.BLE)
    val zeroHrsReader=testReader(zeroHrs,owner)
    val zeroHrsSession=session().copy(distance=null,samples=listOf(
        Observation(bindFrom,Reading(Field.HEART_RATE,"0","bpm"))))
    check(zeroHrsReader.bound(testPort(zeroHrs,owner){goodReply(it,listOf(testChange(body=zeroHrsSession)))})==Status.INVALID)
    check(zeroHrsReader.view()==null)
    check(SportDevice.FTMS_ROWER.decode(Field.STROKE_RATE,0,"half-strokes/min")!!.amount!!.signum()==0)
    val crank = RevolutionCounter()
    check(crank.observe(1,65535)==null && crank.observe(1,1)==null)
    check(crank.observe(1,3)==2 && crank.observe(1,3)==null)
    check(crank.observe(2,8)==null && crank.observe(1,11)==null && crank.observe(2,9)==1)
    crank.disconnect()
    check(crank.observe(2,11)==null && crank.observe(3,15)==null)
    check(crank.observe(3,65536)==null && crank.observe(3,18)==null)
    val bytes = "synthetic payload".toByteArray()
    val digest = fileDigest(bytes)
    val p = sportPermit("FIT-fixture",Transport.FILE)
    val row = testChange("activity-1",session()).copy(origin=digest)
    val decoded = DecodedFixture(digest,bytes.size,true,listOf(row))
    val r = testReader(p,owner)
    var input = decoded
    var chosen: String? = null
    val port = BoundPort.synthetic(owner,p,"fit-fixture",setOf(digest),setOf(ReadOperation.FILE),
        bindIssued,bindExpiry,{bindIssued}) { fileFixture(it,chosen,bytes,input) }
    check(r.bound(port)==Status.INVALID)
    chosen=digest
    for (bad in listOf(decoded.copy(crcValid=false),decoded.copy(consumed=1),decoded.copy(digest="bad"),
        decoded.copy(rows=List(101){row}),decoded.copy(rows=listOf(row.copy(origin="other"))),
        decoded.copy(rows=listOf(row.copy(id=""))))) {
        input=bad
        check(r.bound(port)==Status.INVALID)
    }
    input=decoded
    bytes[0]++
    check(r.bound(port)==Status.INVALID)
    bytes[0]--
    check(r.bound(port)==Status.STAGED && r.bound(port)==Status.UNCHANGED)
    check(r.view()!!.single().original==row)
    for (format in SportFormat.entries) check(format.read()==Fault.UNAVAILABLE)
    println("PASS U07b synthetic telemetry, revocation, counter discontinuity and selected FIT fixture")
}
