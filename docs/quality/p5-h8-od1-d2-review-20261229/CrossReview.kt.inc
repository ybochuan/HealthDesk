
/** Observes the unchanged D2 model only, not production or wire. */
fun smokeCrossReview(){
    var count=0
    fun obs(name:String,actual:String,expected:String){
        check(actual==expected){"$name expected=$expected actual=$actual"}
        println("$name\t$actual")
        count++
    }
    val a=f()
    val n=a.context.native
    fun changed(native:Native)=a.copy(context=a.context.copy(native=native))
    val b=changed(n.copy(utc="2026-11-01T07:00:00Z",offset=0,zone="Etc/UTC"))
    obs("native-clock-changed", if(!evidence(n,true).bytes!!.contentEquals(evidence(b.context.native,true).bytes!!) &&
        fact(a).bytes!!.contentEquals(fact(b).bytes!!)) "EVIDENCE_CHANGED|FACT_UNCHANGED" else "OTHER", "EVIDENCE_CHANGED|FACT_UNCHANGED")
    obs("native-clock-group-changed",compareStage(group(listOf(a)),group(listOf(b)),"GROUP_CONFLICT"),"STAGED|REPLAY_GROUP")
    val v=changed(n.copy(rawValue="62000.00",unit="kg"))
    obs("native-value-unit-changed",if(!evidence(n,true).bytes!!.contentEquals(evidence(v.context.native,true).bytes!!) &&
        fact(a).bytes!!.contentEquals(fact(v).bytes!!)) "EVIDENCE_CHANGED|FACT_UNCHANGED" else "OTHER","EVIDENCE_CHANGED|FACT_UNCHANGED")
    val c=changed(n.copy(space="unbound-synthetic-space"))
    obs("same-proof-new-space",if(origin(a.context).bytes!!.contentEquals(origin(c.context).bytes!!))"ORIGIN_UNCHANGED" else "OTHER","ORIGIN_UNCHANGED")
    obs("missing-vs-empty-raw",fact(a.copy(originalRaw=null)).status+"|"+fact(a.copy(originalRaw="")).status,"REVIEW_NO_RAW|FACT")
    obs("non-P1-token-retained-candidate",fact(f(rec="bad id")).status,"FACT")
    obs("group-limit100",group((1..100).map{f(rec="id-$it")}).status,"GROUP")
    val before=ApprovedProjection(false,"61000.0")
    obs("projection-boundary",projection(before).status+"|"+projection(before.copy(value=null)).status,"DENIED|DENIED")
    // true invalid UTF-16 is synthetic parser negative; no encoder/decoder security claim.
    val invalid=f(rec=String(charArrayOf('\uD800')))
    obs("origin-invalid-unicode",runCatching{origin(invalid.context)}.exceptionOrNull()?.javaClass?.simpleName ?: "RETURNED","MalformedInputException")
    println("OBSERVED $count/9 (current behavior, not final acceptance)")
}
