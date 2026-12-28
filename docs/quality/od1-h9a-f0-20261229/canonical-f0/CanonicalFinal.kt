package od1canonical

import java.io.ByteArrayOutputStream
import java.nio.CharBuffer
import java.nio.charset.CodingErrorAction
import java.security.MessageDigest

private const val MAX_SAFE=9007199254740991L
private fun utf8(s:String):ByteArray {
    val buf=Charsets.UTF_8.newEncoder().onMalformedInput(CodingErrorAction.REPORT).onUnmappableCharacter(CodingErrorAction.REPORT).encode(CharBuffer.wrap(s))
    return ByteArray(buf.remaining()).also(buf::get)
}
private fun hex(b:ByteArray)=b.joinToString(""){"%02x".format(it)}
private fun sha(b:ByteArray)=hex(MessageDigest.getInstance("SHA-256").digest(b))
private fun frame(layer:String,fields:List<Pair<String,String?>>):ByteArray {
    val out=ByteArrayOutputStream()
    fun put(s:String){out.write(utf8(s))}
    put("HDOD1-F0/1:$layer;")
    for((name,value) in fields){
        put("$name=")
        if(value==null)put("N;")else{
            val bytes=utf8(value)
            put("T${bytes.size}:");out.write(bytes);put(";")
        }
    }
    return out.toByteArray()
}
private data class Result(val status:String,val bytes:ByteArray?=null){
    fun line()=bytes?.let{"$status|${it.size}|${sha(it)}|${hex(it)}"}?:status
}
private data class Native(
    val space:String="space",val kind:String="weight",val issuer:String="o",val record:String="id",
    val client:String?="client",val version:Long?=2L,val rawValue:String="61000.0",val unit:String="g",
    val utc:String="2026-11-01T06:00:00Z",val offset:Int?=28800,val zone:String?=null
)
private data class Proof(val current:Boolean=true,val subject:String?="subject-opaque",val originalInstance:String?="verified-hc-origin-instance",val verified:Boolean=true,val expectedKind:String="weight",val expectedIssuer:String="o",val expectedRecord:String="id")
private data class Context(val native:Native,val proof:Proof,val transportHint:String="bridge-a",val regionHint:String?=null)
private fun evidence(n:Native,current:Boolean):Result {
    if(!current)return Result("DENIED")
    val status=when{
        n.issuer.isBlank()||n.record.isBlank() -> "REVIEW_UNKNOWN_SOURCE"
        n.client.isNullOrBlank() -> "REVIEW_UNKNOWN_CLIENT"
        n.version==null||n.version<=0L -> "REVIEW_UNKNOWN_VERSION"
        n.version>MAX_SAFE||utf8(n.record).size>96 -> "REVIEW_NONPORTABLE"
        else -> "LOCAL_EVIDENCE_ONLY"
    }
    // Source evidence, never raw proof or a shared identity. No current locale/transport.
    return Result(status,frame("native-evidence",listOf("space" to n.space,"namespace" to "android.hc.v1","kind" to n.kind,
        "issuer" to n.issuer,"record" to n.record,"client" to n.client,"nativeVersion" to n.version?.toString(),
        "rawValue" to n.rawValue,"unit" to n.unit,"utc" to n.utc,"offsetSeconds" to n.offset?.toString(),"zone" to n.zone)))
}
private fun origin(c:Context):Result{
    val p=c.proof;val n=c.native
    if(!p.current)return Result("DENIED")
    if(!p.verified||p.subject.isNullOrBlank()||p.originalInstance.isNullOrBlank()||n.issuer.isBlank()||n.record.isBlank()||
        p.expectedKind!=n.kind||p.expectedIssuer!=n.issuer||p.expectedRecord!=n.record)return Result("REVIEW_NO_ORIGIN")
    return Result("ORIGIN",frame("origin",listOf("subject" to p.subject,"domain" to "measurement","sourceType" to "HC",
        "namespace" to "android.hc.v1","kind" to n.kind,"issuer" to n.issuer,"originalInstance" to p.originalInstance,"record" to n.record)))
}
private fun raw(s:String?):Result{
    if(s==null)return Result("REVIEW_NO_RAW")
    return try{Result("RAW",frame("raw",listOf("rawEvidenceType" to "fixture-exact-original-utf8","bytes" to s)))}
    catch(_:java.nio.charset.CharacterCodingException){Result("REVIEW_INVALID_UTF8")}
}
private data class Revision(val context:Context,val revision:String,val parent:String?,val originalRaw:String?)
private fun f(rec:String="id",rev:String="r1",parent:String?=null,version:Long?=1L,client:String?="client",
              value:String?="体重|61000.0;g\r\n",kind:String="weight")=
    Revision(Context(Native(record=rec,kind=kind,client=client,version=version),Proof(expectedKind=kind,expectedRecord=rec)),rev,parent,value)
private fun key(r:Revision):Pair<String,String>?=origin(r.context).bytes?.let{hex(it) to r.revision}
private fun fact(r:Revision):Result{
    val o=origin(r.context);if(o.bytes==null)return o
    val n=r.context.native
    if(utf8(n.record).size>96)return Result("REVIEW_NONPORTABLE")
    if(n.client.isNullOrBlank()||n.version==null||n.version !in 1L..MAX_SAFE)return Result("REVIEW_NATIVE_VERSION")
    val raw=raw(r.originalRaw);if(raw.bytes==null)return raw
    return Result("FACT",frame("fact",listOf("origin" to o.bytes.toString(Charsets.UTF_8),"revision" to r.revision,"parent" to r.parent,
        "action" to if(r.parent==null)"ADD" else "EDIT","sourceNativeVersion" to n.version.toString(),"clientAnchor" to n.client,
        "rawDigest" to sha(raw.bytes))))
}
private fun group(members:List<Revision>,op:String="op-a"):Result{
    if(members.any{!it.context.proof.current})return Result("DENIED")
    if(members.size !in 1..100)return Result("REVIEW_GROUP")
    if(members.any{it.context.proof.subject!="subject-opaque"})return Result("REVIEW_SCOPE")
    if(members.any{it.context.native.kind!="weight"})return Result("REVIEW_DOMAIN")
    val byKey=linkedMapOf<Pair<String,String>,Revision>()
    val proofs=mutableMapOf<Pair<String,String>,ByteArray>()
    for(r in members){
        val proof=fact(r);if(proof.bytes==null)return proof
        val k=checkNotNull(key(r))
        if(byKey.put(k,r)!=null)return Result("REVIEW_DUPLICATE")
        proofs[k]=proof.bytes
    }
    // Single-root linear chain per origin, deterministic topological ordering across independent chains.
    for((k,r) in byKey){
        val p=r.parent
        if(p!=null){
            val parent=byKey[k.first to p]?:return Result("REVIEW_PARENT")
            if(parent.context.native.client!=r.context.native.client)return Result("REVIEW_ANCHOR")
        }
    }
    if(byKey.values.groupBy{checkNotNull(key(it)).first to it.parent}.values.any{it.size>1})return Result("REVIEW_FORK")
    val remaining=byKey.keys.toMutableSet();val done=mutableSetOf<Pair<String,String>>()
    val ordered=mutableListOf<ByteArray>()
    while(remaining.isNotEmpty()){
        val ready=remaining.filter { k ->
            val p=byKey.getValue(k).parent
            p==null || (k.first to p) in done
        }.minWithOrNull(compareBy<Pair<String,String>>{it.first}.thenBy{hex(utf8(it.second))})
            ?:return Result("REVIEW_CYCLE")
        val r=byKey.getValue(ready)
        if(r.parent!=null){
            val p=byKey.getValue(ready.first to r.parent)
            if(checkNotNull(r.context.native.version)<=checkNotNull(p.context.native.version))return Result("REVIEW_NATIVE_VERSION")
        }
        ordered.add(proofs.getValue(ready));remaining.remove(ready);done.add(ready)
    }
    val fields=mutableListOf<Pair<String,String?>>("subject" to "subject-opaque","domain" to "measurement","author" to "author-replica",
        "operation" to op,"count" to ordered.size.toString())
    ordered.forEachIndexed{i,b->fields.add("fact${i+1}" to b.toString(Charsets.UTF_8))}
    return Result("GROUP",frame("group",fields))
}
private data class BatchIdentity(val binding:String="binding-a",val generation:Int=1)
private fun identity(id:BatchIdentity)=frame("batch-identity",listOf("protocol" to "OD1","direction" to "upload","target" to "target-opaque",
    "subject" to "subject-opaque","binding" to id.binding,"generation" to id.generation.toString(),"sourceInstance" to "verified-hc-origin-instance","batchId" to "batch-a"))
private fun batch(g:Result,id:BatchIdentity):Result{
    val b=g.bytes?:return g
    return Result("CANDIDATE_BATCH",frame("candidate-batch",listOf("identity" to identity(id).toString(Charsets.UTF_8),"domainVersion" to "1",
        "mappingVersion" to "1","sequence" to "1","groupDigest" to sha(b),"group" to b.toString(Charsets.UTF_8))))
}
// Selection-only input: no unapproved full fields, rawDigest, hidden presence, or original object.
private data class ApprovedProjection(val current:Boolean,val value:String?)
private fun projection(p:ApprovedProjection):Result{
    if(!p.current)return Result("DENIED")
    return Result("PROJECTION",frame("projection",listOf("projectionVersion" to "1","schema" to "weight-summary","approvedLineage" to "opaque-approved-lineage","value" to p.value,"unit" to "g")))
}
private fun compareStage(first:Result,second:Result,label:String):String{
    // Exact canonical bytes, not just digest, and one fixed logical ID in these two input samples.
    val a=first.bytes?:return first.status
    val b=second.bytes?:return second.status
    return "STAGED|"+if(a.contentEquals(b))"REPLAY_GROUP" else label
}
private fun nativeCase(id:String):Result{
    val t=Native()
    val n=when(id){
        "native-valid","native-no-grant","native-zone-hint"->t
        "native-empty-source"->t.copy(record="")
        "native-client-empty"->t.copy(client="")
        "native-beyond-int"->t.copy(version=2147483648L)
        "native-negative"->t.copy(version=-1L)
        "native-offset-null"->t.copy(offset=null)
        "native-offset-zero"->t.copy(offset=0)
        "native-explicit-zone"->t.copy(zone="Asia/Shanghai")
        "native-max-safe"->t.copy(version=MAX_SAFE)
        "native-over-safe"->t.copy(version=MAX_SAFE+1)
        "native-max-long"->t.copy(version=Long.MAX_VALUE)
        "native-null-version"->t.copy(version=null)
        "native-no-client"->t.copy(client=null,version=null)
        "native-long-id"->t.copy(record="x".repeat(97))
        "native-space-different"->t.copy(space="restored-space")
        "native-null-not-zero"->t.copy(version=0)
        else->error("unknown native case")
    }
    return evidence(n,id!="native-no-grant")
}
private fun originCase(id:String):Result{
    val t=Context(Native(),Proof())
    val c=when(id){
        "origin-verified"->t
        "origin-transport-change"->t.copy(transportHint="bridge-b")
        "origin-space-change"->t.copy(native=t.native.copy(space="restored-space"))
        "origin-region-hint-change"->t.copy(regionHint="cn")
        "origin-client-change"->t.copy(native=t.native.copy(client="other-client"))
        "origin-other-issuer"->t.copy(native=t.native.copy(issuer="other"),proof=t.proof.copy(expectedIssuer="other"))
        "origin-other-instance"->t.copy(proof=t.proof.copy(originalInstance="other-verified-instance"))
        "origin-other-subject"->t.copy(proof=t.proof.copy(subject="subject-b"))
        "origin-other-kind"->t.copy(native=t.native.copy(kind="sleep"),proof=t.proof.copy(expectedKind="sleep"))
        "origin-no-proof"->t.copy(proof=t.proof.copy(verified=false))
        "origin-provider-hint"->t.copy(proof=t.proof.copy(originalInstance=null),regionHint="cn")
        "origin-no-subject"->t.copy(proof=t.proof.copy(subject=null))
        "origin-unbound-issuer"->t.copy(native=t.native.copy(issuer="other"))
        "origin-unbound-record"->t.copy(native=t.native.copy(record="wrong"))
        "origin-unbound-kind"->t.copy(native=t.native.copy(kind="sleep"))
        "origin-denied"->t.copy(proof=t.proof.copy(current=false))
        else->error("unknown origin case")
    }
    return origin(c)
}
private fun facts(id:String):List<Revision>{
    val a=f();val b=f(rev="r2",parent="r1",version=2);val c=f(rec="id-b",rev="p1")
    return when(id){
        "group-ordered"->listOf(a,b,c)
        "group-reversed"->listOf(c,b,a)
        "group-permuted"->listOf(b,c,a)
        "group-raw-change"->listOf(a,b.copy(originalRaw="体重|62000.0;g\r\n"),c)
        "group-dup"->listOf(a,a)
        "group-missing-parent"->listOf(b,c)
        "group-cross-origin-parent"->listOf(a,c.copy(parent="r1"))
        "group-kind-mismatch"->listOf(a,c.copy(context=c.context.copy(native=c.context.native.copy(kind="sleep"))))
        "group-cycle"->listOf(a.copy(parent="r2"),b)
        "group-fork"->listOf(a,b,b.copy(revision="r3"))
        "group-client-changed"->listOf(a,b.copy(context=b.context.copy(native=b.context.native.copy(client="other-client"))),c)
        "group-other-subject"->listOf(a,c.copy(context=c.context.copy(proof=c.context.proof.copy(subject="subject-b"))))
        "group-empty"->emptyList()
        "group-limit101"->(1..101).map { f(rec="id-$it") }
        "group-stale"->listOf(a,b.copy(context=b.context.copy(native=b.context.native.copy(version=1))),c)
        else->error("unknown group")
    }
}
fun evaluate(id:String):String{
    fun g(name:String)=group(facts(name))
    if(id.startsWith("native-"))return nativeCase(id).line()
    if(id.startsWith("origin-"))return originCase(id).line()
    if(id.startsWith("group-"))return g(id).line()
    if(id=="stage-forward-reverse")return compareStage(g("group-ordered"),g("group-reversed"),"GROUP_CONFLICT")
    if(id=="stage-reverse-forward")return compareStage(g("group-reversed"),g("group-ordered"),"GROUP_CONFLICT")
    if(id=="stage-change")return compareStage(g("group-ordered"),g("group-raw-change"),"GROUP_CONFLICT")
    if(id=="batch-same-id-content-conflict")return compareStage(batch(g("group-ordered"),BatchIdentity()),batch(g("group-raw-change"),BatchIdentity()),"BATCH_CONFLICT")
    val rr=when(id){
        "sha-abc"->Result("SHA",utf8("abc"))
        "raw-utf8"->raw("体重|61000.0;g\r\n")
        "raw-delimiter"->raw("a=;:N;\u0000")
        "raw-unicode-composed"->raw("\u00e9")
        "raw-unicode-decomposed"->raw("e\u0301")
        "raw-no-bytes"->raw(null)
        "raw-invalid-unicode"->raw(String(charArrayOf('\uD800')))
        "fact-valid"->fact(f())
        "fact-advance"->fact(f(rev="r2",parent="r1",version=2))
        "fact-raw-change"->fact(f(value="体重|62000.0;g\r\n"))
        "fact-anchor-change"->fact(f(client="other-client"))
        "fact-raw-lexical-change"->fact(f(value="体重|61000;g\r\n"))
        "fact-beyond-int"->fact(f(version=2147483648L))
        "fact-max-safe"->fact(f(version=MAX_SAFE))
        "fact-over-safe"->fact(f(version=MAX_SAFE+1))
        "fact-null-version"->fact(f(version=null))
        "fact-long-id"->fact(f(rec="x".repeat(97)))
        "fact-empty-client"->fact(f(client=""))
        "fact-no-client"->fact(f(client=null))
        "fact-native-only"->fact(f(value=null))
        "batch-identity","batch-identity-payload-change"->Result("IDENTITY",identity(BatchIdentity()))
        "batch-identity-generation-change"->Result("IDENTITY",identity(BatchIdentity("binding-new",2)))
        "batch-ordered"->batch(g("group-ordered"),BatchIdentity())
        "batch-reordered"->batch(g("group-reversed"),BatchIdentity())
        "batch-content-change"->batch(g("group-raw-change"),BatchIdentity())
        "batch-generation-change"->batch(g("group-ordered"),BatchIdentity("binding-new",2))
        "projection-hidden-a","projection-hidden-b","projection-hidden-none"->{
            val hidden=when(id){"projection-hidden-a"->"synthetic-secret-a";"projection-hidden-b"->"synthetic-secret-b";else->null}
            val full="61000.0"+(hidden?:"")
            val z=projection(ApprovedProjection(true,"61000.0"))
            // Test-negative only: independently changed full bytes/hash must be absent from restricted projection.
            val rendered=checkNotNull(z.bytes).toString(Charsets.UTF_8)
            check(hidden==null||!rendered.contains(hidden));check(!rendered.contains(sha(checkNotNull(raw(full).bytes))))
            z
        }
        "projection-visible-change"->projection(ApprovedProjection(true,"62000.0"))
        "projection-authorized-null"->projection(ApprovedProjection(true,null))
        "projection-unauthorized-null"->projection(ApprovedProjection(false,null))
        "projection-unauthorized"->projection(ApprovedProjection(false,"61000.0"))
        else->error("unknown fixture $id")
    }
    return rr.line()
}
