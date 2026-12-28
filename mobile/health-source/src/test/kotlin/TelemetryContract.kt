package org.healthdesk.source

internal fun telemetryContract() {
    fun read(device: SportDevice, vararg data: Int) = device.measurement(ByteArray(data.size) { data[it].toByte() })
    check(read(SportDevice.HRS,0,123)!!.values.single().raw=="123")
    check(read(SportDevice.HRS,1,4,1)!!.values.single().raw=="260")
    check(read(SportDevice.HRS,0,123,2)==null && read(SportDevice.HRS,1,2)==null)
    check(read(SportDevice.HRS,16,125)==null)
    val crank = read(SportDevice.CSC,2,255,255,0,1)!!
    check(crank.values.isEmpty() && crank.turns==65535 && crank.eventTicks==256)
    check(read(SportDevice.CSC,1,0,0,0,0)==null)
    val running = read(SportDevice.RSC,0,128,1,80)!!
    check(running.values.map { it.amount.toString() }==listOf("1.5","80"))
    val bike = read(SportDevice.FTMS_INDOOR_BIKE,4,0,0x10,0x0e,171,0)!!
    check(bike.values[0].amount!!.compareTo(10.toBigDecimal())==0 && bike.values[1].amount.toString()=="85.5")
    check(read(SportDevice.FTMS_INDOOR_BIKE,0,0,1,0)==null) // cannot divide exactly by 360
    check(read(SportDevice.FTMS_INDOOR_BIKE,1,0,0,0)==null)
    check(read(SportDevice.CYCLING_POWER,0,0,44,1)!!.values.single().raw=="300")
    check(read(SportDevice.CYCLING_POWER,0,0,255,255)==null)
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
