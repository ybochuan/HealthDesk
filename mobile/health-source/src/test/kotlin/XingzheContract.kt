package org.healthdesk.source

internal fun xingzheJsonContract() {
    val p = sportPermit("xingzhe",Transport.API)
    val begin = bindFrom.toEpochMilli()+1
    val end = bindUntil.toEpochMilli()
    fun item(id: Int) = """{"id":$id,"uuid":"00000000-0000-4000-8000-00000000000$id","start_time":$begin,"end_time":$end,"distance":123.450,"sport":$id}"""
    fun page(i: Int) = """{"count":3,"next":${if(i<3) "\"urn:ignored\"" else "null"},"previous":${if(i>1) "\"urn:ignored\"" else "null"},"results":[${item(i)}]}"""
    val detail = """{"code":0,"data":{"id":3,"start_time":$begin,"end_time":$end,"distance":0,"sport":3,"duration":45,"avg_speed":0,"max_speed":12.9169371862359,"calories":null}}"""
    val writes = mutableListOf<Commit>()
    val owner = Owner.synthetic { writes.add(it); CommitOutcome.COMMITTED }
    var offset = 0
    var body = page(1)
    var context: Permit = p
    var badDigest = false
    var wrongTicket = false
    var issuer = "issuer"
    fun port(detailId: Long?=null) = BoundPort.synthetic(owner,p,
        if (detailId==null) "xingzhe-list-v1" else "xingzhe-detail-v1",setOf("issuer","second"),
        setOf(ReadOperation.BASELINE),bindIssued,bindExpiry,{bindIssued}) { ticket ->
        val bytes = body.toByteArray()
        xingzheJson(ticket,if (wrongTicket) ReadTicket(ticket.context) else ticket,
            ticket.context.copy(permit=context),issuer,offset,detailId,
            if (badDigest) "bad" else fileDigest(bytes),bytes)
    }
    fun reject(raw: String, id: Long?=null) {
        body=raw
        check(testReader(p,owner).bound(port(id))==Status.INVALID && writes.isEmpty())
    }
    val first = page(1)
    for (bad in listOf(first+"{}",first.dropLast(1),first.replace("\"count\":","\"count\":3,\"count\":"),
        first.replace("123.450","\"123\""),first.replace("123.450","1e9"),first.replace("123.450","-1"),
        first.replace("\"sport\":1","\"sport\":7"),first.replace("\"id\":1,",""),
        first.replace("\"id\":1","\"id\":1,\"alien\":2"),first.replace("urn:ignored","x\ny"),
        first.replace("urn:ignored","x\\u0000"),first.replace("$begin","${begin-2}"),
        first.replace(item(1),item(1)+","+item(1)),first.replace(item(1),"[".repeat(10)+"]".repeat(10)),
        first.replace("urn:ignored","x".repeat(70000)))) reject(bad)
    reject(detail,2)
    reject(detail.replace("\"duration\":45","\"duration\":61"),3)
    context=p.copy(account="other")
    reject(first)
    context=sportPermit("igpsport",Transport.API)
    reject(first)
    context=p
    issuer="foreign"
    reject(first)
    issuer="issuer"
    wrongTicket=true
    reject(first)
    wrongTicket=false
    badDigest=true
    reject(first)
    badDigest=false
    body=first
    val r = testReader(p,owner)
    val adapter = port()
    check(r.bound(adapter)==Status.STAGED && r.view()==null)
    check(r.bound(adapter)==Status.INVALID)
    offset=1
    body=page(2).replace("\"count\":3","\"count\":4")
    check(r.bound(adapter)==Status.INVALID)
    body=page(2).replace("000000000002","000000000001")
    check(r.bound(adapter)==Status.INVALID && writes.isEmpty()) { "cross-page duplicate UUID accepted" }
    body=page(2)
    issuer="second"
    check(r.bound(adapter)==Status.INVALID && writes.isEmpty()) { "changed issuer accepted" }
    issuer="issuer"
    check(r.bound(adapter)==Status.STAGED && writes.isEmpty())
    offset=2
    body=page(3)
    check(r.bound(adapter)==Status.STAGED && r.bound(adapter)==Status.COMPLETE && writes.size==1)
    val sessions = r.view()!!.map { (it.value as ExerciseSummary).session }
    check(sessions.map { it.sport } == listOf(Sport.HIKE,Sport.RUN,Sport.CYCLING))
    check(sessions.first().distance!!.raw=="123.450" && sessions.first().cloud!!.uuid!!.endsWith("001"))
    check(sessions.first().cloud!!.digest==fileDigest(first.toByteArray()))
    offset=0
    body=detail
    val d = testReader(p,owner)
    check(d.bound(port(3))==Status.STAGED)
    val s = (d.view()!!.single().value as ExerciseSummary).session
    check(s.cloud!!.durationSeconds==45L && s.timer==null && s.distance==null)
    check(s.unverified==UnverifiedFields("0",null,"12.9169371862359","0"))
    // Synthetic, documented detail envelope and all known extra fields.
    // None of these optional vendor fields grant identity, make network requests or enter typed streams.
    val full = """{"code":0,"msg":"OK","data":{"id":3,"user_id":42,"title":"合成骑行","detail":"","sport":3,"distance":123.450,"duration":45,"device_name":"synthetic","start_time":$begin,"end_time":$end,"upload_time":"2026-12-01 00:01:00","calories":12,"thumbnail":"https://example.invalid/ignore","avg_speed":0,"max_speed":12.9169371862359,"elevation_gain":2,"elevation_loss":3,"max_cadence":80,"avg_cadence":60,"max_grade":10,"min_grade":-3,"max_heart_rate":150,"avg_heart_rate":120,"max_power":200,"avg_power":100,"power_ftp":99,"power_np":102.5,"power_if":0.82,"power_tss":1.5,"power_vi":1.01,"min_alt":-5,"max_alt":23,"weather":[]}}"""
    fun fullDetail(raw: String): Pair<Status,Pair<Int,ExerciseSession?>> {
        var n=0
        val own=Owner.synthetic { n++; CommitOutcome.COMMITTED }
        val reader=testReader(p,own)
        val adapter=BoundPort.synthetic(own,p,"xingzhe-detail-v1",setOf("issuer"),setOf(ReadOperation.BASELINE),bindIssued,bindExpiry,{bindIssued}) { t ->
            val bytes=raw.toByteArray()
            xingzheJson(t,t,t.context,"issuer",0,3,fileDigest(bytes),bytes)
        }
        val status=reader.bound(adapter)
        val result=(reader.view()?.singleOrNull()?.value as? ExerciseSummary)?.session
        return status to (n to result)
    }
    val (status, outcome)=fullDetail(full)
    check(status==Status.STAGED && outcome.first==1) { "documented Xingzhe detail rejected: $status" }
    val fullSession=checkNotNull(outcome.second)
    check(fullSession.distance!!.raw=="123.450" && fullSession.samples.isEmpty() && fullSession.timer==null)
    check(fullSession.cloud!!.durationSeconds==45L && fullSession.unverified==UnverifiedFields("0","12","12.9169371862359",null))
    for (invalid in listOf(full.replace("\"msg\":\"OK\"","\"msg\":1"),
        full.replace("\"user_id\":42","\"user_id\":\"42\""),
        full.replace("\"device_name\":\"synthetic\"","\"device_name\":{}"),
        full.replace("\"avg_power\":100","\"avg_power\":1e2"),
        full.replace("\"min_grade\":-3","\"min_grade\":[]"),
        full.replace("\"weather\":[]","\"weather\":[{}]"),
        full.replace("\"weather\":[]","\"weather\":[],\"alien\":1"),
        full.replace("\"user_id\":42","\"user_id\":42,\"user_id\":43"),
        full.replace("\"code\":0","\"code\":401"))) {
        val (badStatus,badResult)=fullDetail(invalid)
        check(badStatus==Status.INVALID && badResult.first==0 && badResult.second==null)
    }
    println("PASS documented Xingzhe detail and nine strict-field negative cases")
    println("PASS U07i offline Xingzhe JSON, strict list/detail, digest, binding and paging")
}
