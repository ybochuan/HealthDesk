// D3 boundary only. All authorities are explicit synthetic fixtures; no actual SDK, wire or production receipts.
private val d3Token=Regex("[A-Za-z0-9][A-Za-z0-9:._-]{0,95}")
private val d3Decimal=Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")
private val d3Timestamp=Regex("[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]([.][0-9]{3})?Z")
private fun d3Instant(s:String?):java.time.Instant?{
    if(s==null||!d3Timestamp.matches(s)||s.startsWith("0000"))return null
    return runCatching{java.time.Instant.parse(s)}.getOrNull()
}
private fun d3Value(s:String):Boolean{
    if(!d3Decimal.matches(s))return false
    val x=s.toBigDecimal()
    return x.signum()>0 && x<=java.math.BigDecimal("1000000")
}
private fun d3Status(s:String)=D3Fact(Result(s))
private fun d3Complete(q:D3Request):D3Fact{
    val p=q.proof;val n=q.native
    // First: fixture-local owner/space/epoch + original typed source tuple and exact declared approval.
    // Region is NOT inferred from locale/transport: native HC evidence carries no provider-region proof.
    if(!p.current||!p.canExchange||p.session!=q.session||q.session.epoch<=0L||q.session.owner.isBlank()||q.session.space.isBlank()||!p.instanceProven||
        p.subject?.let(d3Token::matches)!=true||p.instance?.let(d3Token::matches)!=true||
        p.regionPolicy!="HC_NO_REGION_FROM_NATIVE"||p.claimedRegion!=null||
        n.namespace!="android.hc.v1"||n.kind!="weight"||p.namespace!=n.namespace||p.kind!=n.kind||p.issuer!=n.issuer||p.record!=n.record||p.client!=n.client)
        return d3Status("DENIED")
    val from=d3Instant(p.fromUtc)?:return d3Status("DENIED")
    val until=d3Instant(p.untilUtc)?:return d3Status("DENIED")
    if(from>=until)return d3Status("DENIED")
    val b=q.raw
    if(b==null||b.isEmpty())return d3Status("REVIEW_NO_RAW")
    if(sha(b)!=p.rawDigest)return d3Status("DENIED")
    // Complete raw fixture representation must match every typed original field, byte-for-byte, before any candidate digest.
    try{Charsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).decode(java.nio.ByteBuffer.wrap(b))}
    catch(_:java.nio.charset.CharacterCodingException){return d3Status("REVIEW_INVALID_UTF8")}
    val typed=try{d3Original(n)}catch(_:java.nio.charset.CharacterCodingException){return d3Status("REVIEW_INVALID_UTF8")}
    if(!b.contentEquals(typed))return d3Status("REVIEW_RAW_MISMATCH")
    if(!d3Token.matches(n.issuer)||!d3Token.matches(n.record)||n.client?.let(d3Token::matches)!=true)
        return d3Status("REVIEW_ID")
    if(n.nativeVersion==null||n.nativeVersion !in 1L..MAX_SAFE)return d3Status("REVIEW_VERSION")
    if(n.rawUnit!="g"||!d3Value(n.rawValue)||n.precision!=(n.rawValue.substringAfter('.', "").length)||
        n.rawValue.toDoubleOrNull()?.toRawBits()!=n.rawBits)return d3Status("REVIEW_VALUE")
    val time=d3Instant(n.observedUtc)?:return d3Status("REVIEW_TIME")
    if(d3Instant(n.sourceSavedUtc)==null||n.offsetSeconds==null||n.offsetMinutes==null||n.originalZone!=null||
        n.offsetSeconds !in -50400..50400||n.offsetSeconds%60!=0||n.offsetSeconds/60!=n.offsetMinutes)
        return d3Status("REVIEW_TIME")
    // Half-open fixture observation window; savedAt is independent source metadata, not an authorization clock.
    if(time<from||time>=until)
        return d3Status("DENIED")
    if(n.recordingMethod !in 0..3 || n.device?.let(d3Token::matches)==false)return d3Status("REVIEW_METADATA")
    val c=Context(Native(space=q.session.space,kind=n.kind,issuer=n.issuer,record=n.record,client=n.client,version=n.nativeVersion,
        rawValue=n.rawValue,unit=n.rawUnit,utc=n.observedUtc,offset=n.offsetSeconds,zone=n.originalZone),
        Proof(current=true,subject=p.subject,originalInstance=p.instance,verified=true,expectedKind=p.kind,expectedIssuer=p.issuer,expectedRecord=p.record),q.transportHint,q.regionHint)
    val key=origin(c).bytes?:return d3Status("DENIED")
    val bytes=frame("hc-weight-fact-fixture",listOf("origin" to key.toString(Charsets.UTF_8),"schemaVersion" to "1",
        "revisionRef" to "native-rev:${n.nativeVersion}","rawDigest" to sha(b),"typed" to typed.toString(Charsets.UTF_8)))
    return D3Fact(Result("FACT",bytes),key)
}
private fun d3CompleteProjection(p:D3Projection,proof:D3ProjectionPermit):Result{
    // Only the individually approved projection DTO, never the original raw, fact, or existence metadata.
    if(!proof.current||proof.session!=p.session||p.session.epoch<=0L||p.session.owner.isBlank()||p.session.space.isBlank()||proof.value!=p.value||proof.unit!=p.unit)return Result("DENIED")
    if(p.unit!="g"||p.value?.let(::d3Value)==false)return Result("REVIEW_VALUE")
    return projection(ApprovedProjection(true,p.value))
}
fun evaluateD3(c:String)=d3Evaluate(c,::d3Complete,::d3CompleteProjection)
