package org.healthdesk.source

import java.io.File

internal fun generated(name: String) = File(requireNotNull(System.getenv("SPORT_FIXTURES")),name).readBytes()

internal fun independentFit() {
    val start = System.nanoTime()
    for (name in listOf("base","legacy","modern","optional","terminal","limit","over","profile","timer",
        "compressed","developer","unknown","crc","length","maxbytes","overbytes")) {
        val bytes = generated("$name.fit")
        val digest = fileDigest(bytes)
        val p = sportPermit("FIT",Transport.FILE).copy(from=bindFrom.minusSeconds(5000))
        var writes = 0
        val owner = Owner.synthetic { writes++; CommitOutcome.COMMITTED }
        val r = testReader(p,owner)
        val port = BoundPort.synthetic(owner,p,"cross-v1",setOf(digest),setOf(ReadOperation.FILE),
            bindIssued,bindExpiry,{bindIssued}) { selectedFile(it,digest,bytes) }
        val status = r.bound(port)
        if (name in listOf("base","legacy","modern","optional","terminal","limit")) {
            check(status==Status.STAGED && writes==1) { "$name got $status" }
            val s = (r.view()!!.single().value as ExerciseSummary).session
            check(s.laps.size==2 && s.timer==s.window.duration.minusMillis(2500))
            check(s.samples.size==if (name=="limit") 4096 else 3)
            check(s.samples.first().reading.raw==null && s.samples.last().reading.raw=="0")
            check((s.samples.last().at==s.window.end)==(name=="terminal"))
            check(r.bound(port)==Status.UNCHANGED && writes==1)
        } else check(status==Status.INVALID && writes==0 && r.view()==null) { "$name got $status" }
    }
    println("PASS U07g independent FIT 6 positive / 10 negative in ${(System.nanoTime()-start)/1000000} ms")
}

internal fun independentXml() {
    val started = System.nanoTime()
    val tcx = generated("run.tcx").decodeToString()
    val gpx = generated("walk.gpx").decodeToString()
    for ((format,xml) in listOf("TCX" to tcx,"GPX" to gpx)) {
        val s = importTest(format,xml.toByteArray(),Status.STAGED)!!
        check(s.window==span(0,59) && s.startOffset=="+08:00" && s.endOffset=="+08:00")
        check(s.samples.last().at==s.window.end && s.pauses==null)
        if (format=="TCX") {
            check(s.sport==Sport.RUN && s.distance!!.raw=="150.15" && s.timer?.seconds==52L)
            check(s.laps==listOf(span(0,20),span(23,59)) && s.segments==listOf(span(0,8),span(12,20),span(23,59)))
            check(s.samples.size==6)
        } else {
            check(s.sport==Sport.WALK && s.distance==null && s.timer==null && s.samples.size==3)
            check(s.segments==listOf(span(0,11),span(23,59)))
        }
        for (bad in listOf(xml.replace("+08:00","+15:00"),xml.replaceFirst("+08:00","+07:00"),
            xml.replace("00:23+","00:07+"),xml.replace("+08:00","-00:00")))
            importTest(format,bad.toByteArray(),Status.INVALID)
    }
    importTest("GPX",gpx.replace("08:00:59","08:01:00").toByteArray(),Status.REVIEW_REQUIRED)
    importTest("TCX",tcx.replace("Running","Other").toByteArray(),Status.REVIEW_REQUIRED)
    importTest("TCX",tcx.replace("Running","Biking").toByteArray(),Status.STAGED)
    importTest("TCX",tcx.replace("50.05","-1").toByteArray(),Status.INVALID)
    println("PASS U07h segmented XML, offsets, lap timing and endpoint guard in ${(System.nanoTime()-started)/1000000} ms")
}
