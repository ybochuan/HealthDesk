// D3 test fixture construction. Appended to unchanged D2 source to reuse frame/sha/origin/legacy fact.
private data class D3Session(val owner:String="owner-a",val space:String="space-a",val epoch:Long=7)
private data class D3Native(
    val namespace:String="android.hc.v1",val kind:String="weight",val issuer:String="o",val record:String="id",val client:String?="client",
    val nativeVersion:Long?=2,val observedUtc:String="2026-11-01T06:00:00Z",val offsetSeconds:Int?=28800,val offsetMinutes:Int?=480,val originalZone:String?=null,
    val rawValue:String="61000.0",val rawUnit:String="g",val precision:Int=1,val rawBits:Long=61000.0.toRawBits(),
    val sourceSavedUtc:String?="2026-11-02T06:00:00.001Z",val recordingMethod:Int=1,val device:String?=null)
private data class D3Proof(val current:Boolean,val canExchange:Boolean,val session:D3Session,
    val namespace:String,val kind:String,val issuer:String,val record:String,val client:String?,
    val subject:String?,val instance:String?,val instanceProven:Boolean,val regionPolicy:String,val claimedRegion:String?,
    val rawDigest:String,val fromUtc:String="2026-01-01T00:00:00Z",val untilUtc:String="2027-01-01T00:00:00Z")
private data class D3Request(val native:D3Native,val raw:ByteArray?,val session:D3Session,val proof:D3Proof,val transportHint:String="bridge-a",val regionHint:String?=null)
private fun d3Original(n:D3Native)=frame("hc-weight-raw-fixture",listOf("namespace" to n.namespace,"kind" to n.kind,"issuer" to n.issuer,"record" to n.record,"client" to n.client,
    "nativeVersion" to n.nativeVersion?.toString(),"observedUtc" to n.observedUtc,"offsetSeconds" to n.offsetSeconds?.toString(),"offsetMinutes" to n.offsetMinutes?.toString(),
    "originalZone" to n.originalZone,"rawValue" to n.rawValue,"rawUnit" to n.rawUnit,"precision" to n.precision.toString(),"rawBits" to n.rawBits.toString(),
    "sourceSavedUtc" to n.sourceSavedUtc,"recordingMethod" to n.recordingMethod.toString(),"device" to n.device))
private fun d3Issued(n:D3Native=D3Native(),session:D3Session=D3Session(),subject:String="subject-opaque",instance:String="verified-hc-origin-instance"):D3Request{
    // Synthetic trusted fixture issuer, not Android Health Connect permissions. Local session proof independently supplied.
    val b=d3Original(n)
    return D3Request(n,b,session,D3Proof(true,true,session,n.namespace,n.kind,n.issuer,n.record,n.client,subject,instance,true,"HC_NO_REGION_FROM_NATIVE",null,sha(b)))
}
private fun d3Fixture(c:String):D3Request{
    val base=d3Issued();val n=base.native;val p=base.proof
    fun full(v:D3Native)=d3Issued(v)
    fun changed(v:D3Native)=base.copy(native=v)
    return when(c){
        "valid"->base
        "valid-transport-hint"->base.copy(transportHint="bridge-b")
        "valid-region-hint"->base.copy(regionHint="cn")
        "valid-new-explicit-local-proof"->d3Issued(n,D3Session("owner-new","space-new",8))
        "valid-beyond-int"->full(n.copy(nativeVersion=2147483648L))
        "valid-max-safe"->full(n.copy(nativeVersion=MAX_SAFE))
        "valid-other-id"->full(n.copy(record="id-other"))
        "valid-other-issuer"->full(n.copy(issuer="issuer-other"))
        "valid-other-subject"->d3Issued(n,subject="subject-other")
        "valid-other-instance"->d3Issued(n,instance="verified-other-instance")
        "valid-value-changed"->full(n.copy(rawValue="62000.5",rawBits=62000.5.toRawBits()))
        "valid-saved-changed"->full(n.copy(sourceSavedUtc="2026-11-03T06:00:00.001Z"))
        "valid-observed-changed"->full(n.copy(observedUtc="2026-11-01T07:00:00.123Z"))
        "valid-offset-zero"->full(n.copy(offsetSeconds=0,offsetMinutes=0))
        "valid-device-changed"->full(n.copy(device="synthetic-device"))
        "window-inclusive-start"->full(n.copy(observedUtc="2026-01-01T00:00:00Z"))
        "valid-version-advance"->full(n.copy(nativeVersion=3))
        "mutate-time"->changed(n.copy(observedUtc="2026-11-01T07:00:00Z"))
        "mutate-value"->changed(n.copy(rawValue="62000.0"))
        "mutate-unit"->changed(n.copy(rawUnit="kg"))
        "mutate-offset"->changed(n.copy(offsetSeconds=0,offsetMinutes=0))
        "mutate-zone"->changed(n.copy(originalZone="Asia/Shanghai"))
        "mutate-saved"->changed(n.copy(sourceSavedUtc="2026-11-03T06:00:00.001Z"))
        "mutate-version"->changed(n.copy(nativeVersion=3))
        "mutate-precision"->changed(n.copy(precision=2))
        "mutate-bits"->changed(n.copy(rawBits=n.rawBits+1))
        "mutate-device"->changed(n.copy(device="synthetic-device"))
        "owner-empty"->d3Issued(n,D3Session(owner=""))
        "space-empty"->d3Issued(n,D3Session(space=""))
        "window-narrowed"->base.copy(proof=p.copy(fromUtc="2026-11-02T00:00:00Z"))
        "window-reversed"->base.copy(proof=p.copy(fromUtc="2026-11-03T00:00:00Z",untilUtc="2026-11-02T00:00:00Z"))
        "window-invalid"->base.copy(proof=p.copy(fromUtc="invalid"))
        "wrong-owner"->base.copy(session=base.session.copy(owner="owner-b"))
        "wrong-space"->base.copy(session=base.session.copy(space="space-b"))
        "wrong-epoch"->base.copy(session=base.session.copy(epoch=8))
        "wrong-partition"->changed(n.copy(namespace="other.ns"))
        "wrong-issuer"->changed(n.copy(issuer="issuer-other"))
        "wrong-record"->changed(n.copy(record="id-other"))
        "wrong-client"->changed(n.copy(client="other-client"))
        "wrong-kind"->changed(n.copy(kind="sleep"))
        "revoked"->base.copy(proof=p.copy(current=false))
        "no-exchange"->base.copy(proof=p.copy(canExchange=false))
        "raw-unapproved"->base.copy(raw=d3Original(n.copy(rawValue="62000.5",rawBits=62000.5.toRawBits())))
        "unproved-instance"->base.copy(proof=p.copy(instanceProven=false))
        "guessed-region"->base.copy(proof=p.copy(regionPolicy="system-locale",claimedRegion="cn"))
        "missing-subject"->base.copy(proof=p.copy(subject=null))
        "window-end"->full(n.copy(observedUtc="2027-01-01T00:00:00Z"))
        "missing-raw"->base.copy(raw=null)
        "raw-invalid-utf8"->{val b=byteArrayOf(0xed.toByte(),0xa0.toByte(),0x80.toByte());base.copy(raw=b,proof=p.copy(rawDigest=sha(b)))}
        "empty-raw"->base.copy(raw=byteArrayOf(),proof=p.copy(rawDigest=sha(byteArrayOf())))
        "invalid-id"->full(n.copy(record="bad id"))
        "invalid-client"->full(n.copy(client="bad client"))
        "overlong-id"->full(n.copy(record="x".repeat(97)))
        "version-null"->full(n.copy(nativeVersion=null))
        "version-zero"->full(n.copy(nativeVersion=0))
        "version-over-safe"->full(n.copy(nativeVersion=MAX_SAFE+1))
        "wrong-unit-full"->full(n.copy(rawUnit="kg"))
        "value-invalid"->full(n.copy(rawValue="061000.0"))
        "value-zero"->full(n.copy(rawValue="0.0",rawBits=0.0.toRawBits()))
        "value-too-large"->full(n.copy(rawValue="1000001.0",rawBits=1000001.0.toRawBits()))
        "wrong-precision-full"->full(n.copy(precision=2))
        "wrong-bits-full"->full(n.copy(rawBits=n.rawBits+1))
        "offset-null-full"->full(n.copy(offsetSeconds=null,offsetMinutes=null))
        "offset-nonminute-full"->full(n.copy(offsetSeconds=28801,offsetMinutes=480))
        "offset-mismatch-full"->full(n.copy(offsetMinutes=0))
        "offset-over-full"->full(n.copy(offsetSeconds=54000,offsetMinutes=900))
        "zone-full"->full(n.copy(originalZone="Asia/Shanghai"))
        "obs-subms-full"->full(n.copy(observedUtc="2026-11-01T06:00:00.0001Z"))
        "obs-invalid-date"->full(n.copy(observedUtc="2026-02-30T06:00:00Z"))
        "saved-subms-full"->full(n.copy(sourceSavedUtc="2026-11-02T06:00:00.0001Z"))
        "saved-missing"->full(n.copy(sourceSavedUtc=null))
        "invalid-metadata"->full(n.copy(recordingMethod=99))
        else->error("unknown D3 fixture $c")
    }
}
private data class D3Fact(val result:Result,val originKey:ByteArray?=null)
private data class D3Projection(val session:D3Session,val value:String?,val unit:String="g")
private data class D3ProjectionPermit(val current:Boolean,val session:D3Session,val value:String?,val unit:String="g")
private fun d3ProjectionFixture(c:String):Pair<D3Projection,D3ProjectionPermit>{
    val session=when(c){"projection-owner-empty"->D3Session(owner="");"projection-space-empty"->D3Session(space="");else->D3Session()};val p=D3Projection(session,if(c=="projection-null")null else "61000.0")
    val proof=D3ProjectionPermit(c!="projection-unapproved",if(c=="projection-wrong-epoch")session.copy(epoch=8)else session,
        if(c=="projection-wrong-value")"62000.0" else p.value)
    return p to proof
}
private fun d3PriorCase(c:String):String?=when(c){
    "same-revision-changed-value"->"valid-value-changed"
    "same-revision-changed-save"->"valid-saved-changed"
    "same-revision-changed-device"->"valid-device-changed"
    "same-value-other-id"->"valid-other-id"
    "same-value-other-issuer"->"valid-other-issuer"
    "same-value-other-subject"->"valid-other-subject"
    "same-value-other-instance"->"valid-other-instance"
    "exact-replay"->"valid"
    else->null
}
private fun d3Relation(a:D3Fact,b:D3Fact):String{
    val x=a.originKey?:return a.result.status;val y=b.originKey?:return b.result.status
    if(!x.contentEquals(y))return "DISTINCT_ORIGIN"
    val ab=a.result.bytes?:return a.result.status;val bb=b.result.bytes?:return b.result.status
    return "SAME_ORIGIN|"+if(ab.contentEquals(bb))"REPLAY" else "REVISION_CONFLICT"
}
private fun d3Evaluate(c:String,eval:(D3Request)->D3Fact,proj:(D3Projection,D3ProjectionPermit)->Result):String{
    if(c.startsWith("projection-")){
        val (p,proof)=d3ProjectionFixture(c)
        // Full raw variants are independent negative-control objects ONLY, not passed to projection().
        val hidden=when(c){"projection-hidden-a"->"hidden-a";"projection-hidden-b"->"hidden-b";else->null}
        val full=d3Original(D3Native(device=hidden))
        val z=proj(p,proof)
        z.bytes?.toString(Charsets.UTF_8)?.let { check(hidden==null||!it.contains(hidden));check(!it.contains(sha(full))) }
        return z.line()
    }
    if(c.startsWith("group-")){
        val next=when(c){"group-time-mismatch"->"mutate-time";"group-exact-replay"->"valid";"group-change-value"->"valid-value-changed";"group-change-save"->"valid-saved-changed";"group-change-device"->"valid-device-changed";else->error("group fixture")}
        fun grouped(f:D3Fact):Result { val b=f.result.bytes?:return f.result;return Result("GROUP",frame("group",listOf("subject" to "subject-opaque","domain" to "measurement","author" to "author-replica","operation" to "op-weight","count" to "1","fact1" to b.toString(Charsets.UTF_8)))) }
        return compareStage(grouped(eval(d3Fixture("valid"))),grouped(eval(d3Fixture(next))),"GROUP_CONFLICT")
    }
    d3PriorCase(c)?.let{return d3Relation(eval(d3Fixture("valid")),eval(d3Fixture(it)))}
    return eval(d3Fixture(c)).result.line()
}
