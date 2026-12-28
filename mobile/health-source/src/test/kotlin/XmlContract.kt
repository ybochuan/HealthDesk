package org.healthdesk.source

private const val startTime = "2026-12-01T00:00:00Z"
private const val endTime = "2026-12-01T00:01:00Z"
private val tcx = """
<TrainingCenterDatabase xmlns="http://www.garmin.com/xmlschemas/TrainingCenterDatabase/v2">
  <Activities><Activity Sport="Biking"><Id>$startTime</Id>
    <Lap StartTime="$startTime">
      <TotalTimeSeconds>60.0</TotalTimeSeconds><DistanceMeters>321.400</DistanceMeters>
      <Calories>12</Calories><Intensity>Active</Intensity><TriggerMethod>Manual</TriggerMethod>
      <Track>
        <Trackpoint><Time>$startTime</Time><Position><LatitudeDegrees>12.3</LatitudeDegrees><LongitudeDegrees>34.5</LongitudeDegrees></Position>
          <HeartRateBpm><Value>124</Value></HeartRateBpm><Cadence>0</Cadence></Trackpoint>
        <Trackpoint><Time>$endTime</Time></Trackpoint>
      </Track>
    </Lap>
  </Activity></Activities>
</TrainingCenterDatabase>
""".trimIndent()
private val gpx = """
<gpx xmlns="http://www.topografix.com/GPX/1/1" version="1.1" creator="fixture">
  <trk><type>cycling</type><trkseg>
    <trkpt lat="12.345" lon="111.2"><ele>-2.50</ele><time>$startTime</time></trkpt>
    <trkpt lat="12.346" lon="111.3"><time>$endTime</time></trkpt>
  </trkseg></trk>
</gpx>
""".trimIndent()

internal fun xmlContract() {
    val started = System.nanoTime()
    fun ok(format: String, text: String) = importTest(format,text.toByteArray(),Status.STAGED)!!
    val a = ok("TCX",tcx)
    check(a.window==span(0,60) && a.distance!!.raw=="321.400" && a.samples.map { it.reading.raw }==listOf("124","0"))
    check(a==ok("TCX",tcx.replace("12.3","13.4")))
    val b = ok("GPX",gpx)
    check(b.window==span(0,60) && b.distance==null && b.samples.single().reading.raw=="-2.50")
    check(b==ok("GPX",gpx.replace("12.345","13.5")))
    for ((format,text) in listOf("GPX" to gpx,"TCX" to tcx)) {
        for (bad in listOf(text.dropLast(2),text+text,text.replace(endTime,startTime),
            text.replace(startTime,"2026-02-31T00:00:00Z"),text.replace(startTime,startTime.dropLast(1)),
            "<!DOCTYPE x>"+text,
            """<!DOCTYPE x [<!ENTITY a SYSTEM "urn:blocked">]>"""+text.replace(endTime,"&a;"),
            text.replace("xmlns=", """xmlns:xi="http://www.w3.org/2001/XInclude" xmlns=""")
                .replace("<time>", "<xi:include href='urn:blocked'/><time>").replace("<Id>","<xi:include href='urn:blocked'/><Id>"),
            "<x>".repeat(50)+text+"</x>".repeat(50)))
            importTest(format,bad.toByteArray(),Status.INVALID)
    }
    for (bad in listOf(tcx.replace("DistanceMeters","DistanceMiles"),tcx.replace("60.0","59.0"),
        tcx.replace("Biking","Other"),tcx.replace("124","256"),
        tcx.replace("</Activities>",tcx.substringAfter("<Activities>").substringBefore("</Activities>")+"</Activities>")))
        importTest("TCX",bad.toByteArray(),Status.INVALID)
    for (bad in listOf(gpx.replace("trk","rte"),gpx.replace("<ele>-2.50</ele>",""),
        gpx.replace("cycling","unknown"),gpx.replace("12.345","99"),gpx.replace("1/1","1/0"),
        gpx.replace("</trkseg>","<trkpt lat='1' lon='1'/>".repeat(4097)+"</trkseg>")))
        importTest("GPX",bad.toByteArray(),Status.INVALID)
    importTest("FIT",gpx.toByteArray(),Status.INVALID)
    println("PASS U07e TCX/GPX checks including DTD, bounds and route exclusion in ${(System.nanoTime()-started)/1000000} ms")
}
