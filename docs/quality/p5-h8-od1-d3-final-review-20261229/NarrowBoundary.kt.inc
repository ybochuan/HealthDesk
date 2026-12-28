
fun reviewNarrowedBoundary(){
    val cases=listOf(
        Triple("lower-year","0001-01-01T00:00:00Z",-60),
        Triple("upper-year","9999-12-31T23:59:59.998Z",60))
    for((name,utc,off) in cases){
        val n=D3Native(observedUtc=utc,offsetSeconds=off,offsetMinutes=off/60,sourceSavedUtc=utc)
        val b=d3Issued(n)
        val p=if(name=="lower-year")b.proof.copy(fromUtc="0001-01-01T00:00:00Z",untilUtc="0001-01-02T00:00:00Z")
              else b.proof.copy(fromUtc="9999-12-31T23:50:00Z",untilUtc="9999-12-31T23:59:59.999Z")
        val actual=d3Complete(b.copy(proof=p)).result.status
        val nativeTime=org.healthdesk.source.SourceMomentV1.of(java.time.Instant.parse(utc),off,null)
        check(actual=="FACT"&&nativeTime==null)
        println("$name\tD3=$actual|SourceMomentV1=REVIEW")
    }
    val n=D3Native(rawValue="61000.00",precision=2)
    val mode=d3Complete(d3Issued(n)).result.status
    val exactNative=java.math.BigDecimal.valueOf(Double.fromBits(n.rawBits)).toPlainString()
    check(mode=="FACT"&&exactNative=="61000.0"&&exactNative!=n.rawValue)
    println("sdk-lexical-subset\tD3=$mode|exact_native_g=$exactNative|fixture_g="+n.rawValue)
    println("OBSERVED 3/3 (existing synthetic limits, not product acceptance)")
}