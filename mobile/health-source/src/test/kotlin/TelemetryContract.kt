package org.healthdesk.source

internal fun telemetryContract() {
    fun read(device: SportDevice, vararg data: Int) = device.measurement(ByteArray(data.size) { data[it].toByte() })
    check(read(SportDevice.HRS,0,123)!!.values.single().raw=="123")
    check(read(SportDevice.HRS,1,4,1)!!.values.single().raw=="260")
    // M7 HRS rejects zero bpm; it is not an affirmative sports measurement.
    check(read(SportDevice.HRS,0,0)==null && read(SportDevice.HRS,1,0,0)==null) { "HRS zero was accepted" }
    check(read(SportDevice.HRS,0,123,2)==null && read(SportDevice.HRS,1,2)==null)
    check(read(SportDevice.HRS,16,125)==null)
    val crank = read(SportDevice.CSC,2,255,255,0,1)!!
    check(crank.values.isEmpty() && crank.turns==65535 && crank.eventTicks==256)
    check(read(SportDevice.CSC,1,0,0,0,0)==null)
    val running = read(SportDevice.RSC,0,128,1,80)!!
    check(running.values.map { it.amount.toString() }==listOf("1.5","80"))
    val bike = read(SportDevice.FTMS_INDOOR_BIKE,4,0,0x10,0x0e,171,0)!!
    check(bike.values[0].amount!!.compareTo(10.toBigDecimal())==0 && bike.values[1].amount.toString()=="85.5")
    // All plausible encoded speeds, not just values with a finite decimal m/s.
    for (raw in 0..65535) {
        val frame = read(SportDevice.FTMS_INDOOR_BIKE,0,0,raw and 255,raw ushr 8)
        if (raw > 54000) {
            check(frame == null) { "FTMS out-of-range speed accepted: $raw (0.01 km/h)" }
            continue
        }
        check(frame != null) { "FTMS valid speed rejected: $raw (0.01 km/h)" }
        val v = frame.values.single()
        check(v.raw == raw.toString() && v.unit == "0.01-km/h" && v.amount != null)
        check(v.exactAmount == (raw.toBigDecimal() to 360))
        check(v.amountRounded == (raw % 9 != 0))
        val error = (v.amount!!.multiply(360.toBigDecimal()) - raw.toBigDecimal()).abs()
        check(error <= "0.000000180".toBigDecimal()) // nine decimal places in m/s, no source mutation
    }
    val withCadence = read(SportDevice.FTMS_INDOOR_BIKE,4,0,0xc4,0x09,171,0)!!
    check(withCadence.values[0].raw == "2500" && withCadence.values[0].amountRounded &&
        withCadence.values[1].amount.toString() == "85.5" && !withCadence.values[1].amountRounded)
    println("PASS FTMS 54001/54001 in-bound speeds and 11535/11535 over-bound rejections; exact ratio and labelled projection")
    check(read(SportDevice.FTMS_INDOOR_BIKE,0,0,0xf0,0xd2) != null) // 150 m/s exactly
    check(read(SportDevice.FTMS_INDOOR_BIKE,0,0,0xf1,0xd2) == null) // limit +1
    check(read(SportDevice.FTMS_INDOOR_BIKE,0,0,255,255) == null)
    check(read(SportDevice.FTMS_INDOOR_BIKE,1,0,0,0)==null)
    check(read(SportDevice.CYCLING_POWER,0,0,44,1)!!.values.single().raw=="300")
    check(read(SportDevice.CYCLING_POWER,0,0,255,255)==null)
    check(read(SportDevice.CYCLING_POWER,0,0,0,0)!!.values.single().amount!!.signum()==0)
    check(read(SportDevice.ANT_PLUS,0,0)==null)
    for (device in SportDevice.entries) {
        check(device.measurement(ByteArray(0))==null && device.measurement(ByteArray(20))==null)
    }
    val p = sportPermit("FTMS_INDOOR_BIKE",Transport.BLE)
    val owner = Owner.synthetic { CommitOutcome.COMMITTED }
    val reader = testReader(p,owner)
    val data = session().copy(sport=Sport.INDOOR_BIKE,samples=bike.values.map { Observation(bindFrom,it) })
    check(reader.bound(testPort(p,owner) { goodReply(it,listOf(testChange(body=data))) })==Status.STAGED)
    check((reader.view()!!.single().value as ExerciseSummary).session.samples==data.samples)
    println("PASS U07f synthetic BLE measurement frames, closed flags and exact units")
}
