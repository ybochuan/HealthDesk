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
    println("PASS U07i offline Xingzhe JSON, strict list/detail, digest, binding and paging")
}
