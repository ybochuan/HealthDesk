package org.healthdesk.source

import org.healthdesk.contract.*
import java.time.LocalDate

internal fun scalarQualityContract() {
    fun case(metric: Metric, raw: String, unit: String, expected: Status) {
        val p=testPermit("quality",metric,transport=Transport.SDK)
        var writes=0
        val own=Owner.synthetic { writes++; CommitOutcome.COMMITTED }
        val reader=testReader(p,own)
        val sourceValue=Point(raw,unit,bindFrom,"Asia/Shanghai","+08:00")
        val port=testPort(p,own){ goodReply(it,listOf(testChange(body=sourceValue)),"c1") }
        val state=reader.bound(port)
        check(state==expected) { "$metric $raw $unit: expected $expected got $state" }
        check(writes==(if(expected==Status.STAGED) 1 else 0))
        if(expected==Status.STAGED) check(reader.view()!!.single().original.body==sourceValue)
        else check(reader.view()==null && reader.snapshot().phase==Phase.REVIEW_REQUIRED)
    }
    for ((raw, unit) in listOf("0" to "kg","0" to "g","1000.001" to "kg","1000001" to "g","999999999" to "kg"))
        case(Metric.WEIGHT,raw,unit,Status.REVIEW_REQUIRED)
    for ((raw,unit) in listOf("61.20" to "kg","1000" to "kg","1000000" to "g","0.001" to "kg"))
        case(Metric.WEIGHT,raw,unit,Status.STAGED)
    for (raw in listOf("0","301","999999999")) case(Metric.PULSE,raw,"bpm",Status.REVIEW_REQUIRED)
    for (raw in listOf("1","72","300")) case(Metric.PULSE,raw,"bpm",Status.STAGED)
    println("PASS scalar quality: 8 REVIEW_REQUIRED, 7 valid positives, zero writes on review")
}

internal fun dailyIdentityContract() {
    val window=DailyStepRules.window(LocalDate.parse("2026-12-01"),"UTC")!!
    val p=testPermit("quality",Metric.DAILY_STEPS,transport=Transport.SDK)
        .copy(from=window.start.instant,until=window.end.instant,observedAt=window.end.instant)
    val srcs=listOf(StepOrigin("issuer",null,StepOriginKind.VENDOR_APP,1,"UTC"))
    fun fact(value:Long,rule:String=DailyStepRules.PLATFORM_RULE)=DaySteps(StepSample(window.date,window.start,window.end,value,StepPresence.VALUE,"count",rule,true,srcs))
    fun row(id:String, count:Long, rev:Long=1L,rule:String=DailyStepRules.PLATFORM_RULE)=testChange(id,fact(count,rule)).copy(version=rev)
    val issued=window.end.instant.plusSeconds(1)
    val commits=mutableListOf<Commit>()
    val own=Owner.synthetic { commits.add(it); CommitOutcome.COMMITTED }
    val reader=testReader(p,own)
    var input=listOf(row("day-A",1000),row("day-B",1200))
    var checkpoint="d1"
    val port=BoundPort.synthetic(own,p,"quality-v1",setOf("issuer"),ReadOperation.entries.toSet(),issued,issued.plusSeconds(60),{issued}) { t ->
        goodReply(t,input,checkpoint)
    }
    check(reader.bound(port)==Status.CONFLICT && commits.isEmpty()) { "distinct source IDs in same closed day committed" }
    input=listOf(row("day-A",1000))
    check(reader.bound(port)==Status.STAGED && commits.size==1)
    checkpoint="d2"; input=listOf(row("day-B",1200))
    check(reader.bound(port)==Status.CONFLICT && commits.size==1 && reader.view()==null)
    input=listOf(row("day-B",1200,rule=DailyStepRules.RULE))
    check(reader.bound(port)==Status.CONFLICT && commits.size==1)
    input=listOf(row("day-A",1100,rev=2))
    check(reader.bound(port)==Status.STAGED && commits.size==2)
    check((reader.view()!!.single().value as DayTotal).fact.count==1100L)
    checkpoint="d3"
    // Explicit old-key tombstone and legitimate reissue in one transaction; final effective day is unique.
    input=listOf(row("day-B",1200),row("day-A",1100,rev=3).copy(body=Delete))
    check(reader.bound(port)==Status.STAGED && commits.size==3)
    check((reader.view()!!.single().value as DayTotal).fact.count==1200L)
    check(commits.last().rows.any{it.id=="day-A" && it.body==Delete})
    val api=p.copy(source=p.source.copy(transport=Transport.API))
    var apiWrites=0
    val apiOwner=Owner.synthetic{apiWrites++;CommitOutcome.COMMITTED}
    val paged=testReader(api,apiOwner)
    var page=0
    val apiPort=BoundPort.synthetic(apiOwner,api,"quality-v1",setOf("issuer"),ReadOperation.entries.toSet(),issued,issued.plusSeconds(60),{issued}) { t ->
        when(page) {
            0 -> goodReply(t,listOf(row("day-A",1000)),next="page2")
            1 -> {
                check(t.context.continuation=="page2")
                goodReply(t,listOf(row("day-B",1200)),"cursor")
            }
            else -> {
                check(t.context.continuation=="page2")
                goodReply(t,emptyList(),"cursor")
            }
        }
    }
    check(paged.bound(apiPort)==Status.STAGED && apiWrites==0 && paged.view()==null)
    page=1
    check(paged.bound(apiPort)==Status.CONFLICT && apiWrites==0 && paged.view()==null)
    page=2
    // Empty final page is UNCHANGED relative to the page, but commits the staged
    // first page and publishes DATA (the existing documented Reader semantics).
    check(paged.bound(apiPort)==Status.UNCHANGED && apiWrites==1 && paged.snapshot().phase==Phase.DATA)
    check((paged.view()!!.single().value as DayTotal).fact.count==1000L)
    println("PASS closed-day identity: same-page, cross-page, same day/different rule; revision/reissue atomic")
}

internal fun callbackQualityContract() {
    val p=testPermit("quality",Metric.WEIGHT,transport=Transport.SDK)
    var writes=0
    val own=Owner.synthetic{writes++;CommitOutcome.COMMITTED}
    val reader=testReader(p,own)
    var step=0
    val port=testPort(p,own) { ticket ->
        when(step) {
            0 -> throw IllegalStateException("synthetic provider failure")
            1 -> throw IllegalArgumentException("synthetic format failure")
            else -> goodReply(ticket,listOf(testChange()),"c1")
        }
    }
    val first=runCatching{reader.bound(port)}
    check(first.getOrNull()==Status.RETRY && writes==0 && reader.snapshot().phase==Phase.RETRY) { "unexpected callback was not normalized: $first" }
    step=1
    check(reader.bound(port)==Status.INVALID && writes==0)
    step=2
    check(reader.bound(port)==Status.STAGED && writes==1)
    var fail=false
    val scoped=testReader(p,own){ if(fail) throw IllegalStateException("synthetic owner failure") else p }
    val scopedPort=testPort(p,own){goodReply(it,listOf(testChange()),"c2")}
    check(scoped.bound(scopedPort)==Status.STAGED && writes==2)
    fail=true
    check(runCatching{scoped.snapshot()}.getOrNull()?.phase==Phase.REVOKED)
    fail=false
    check(scoped.view()==null && scoped.bound(scopedPort)==Status.DENIED && writes==2)
    println("PASS callback exception mapping, retry, invalid input and owner fail-closed")
}

internal fun fileBindingQualityContract() {
    val p=testPermit("quality-file",Metric.WEIGHT,transport=Transport.FILE)
    val bytes="61.20".toByteArray()
    val digest=fileDigest(bytes)
    var writes=0
    val own=Owner.synthetic{writes++;CommitOutcome.COMMITTED}
    val reader=testReader(p,own)
    var ticketDigest:String?=null
    val port=BoundPort.synthetic(own,p,"quality-file-v1",setOf(digest),setOf(ReadOperation.FILE),bindIssued,bindExpiry,{bindIssued}) { ticket ->
        ticketDigest=ticket.context.selectedDigest
        goodReply(ticket,listOf(testChange().copy(origin=digest)))
    }
    val status=reader.bound(port)
    check(status==Status.INVALID && writes==0 && ticketDigest==digest) { "non-sport file digest not proven: $status, digest bound=${ticketDigest==digest}" }
    var goodWrites=0
    val verifier=Owner.synthetic{goodWrites++;CommitOutcome.COMMITTED}
    val valid=testReader(p,verifier)
    var mode=0
    var decoded=0
    val adapter=BoundPort.synthetic(verifier,p,"quality-file-v1",setOf(digest),setOf(ReadOperation.FILE),bindIssued,bindExpiry,{bindIssued}) { t ->
        val input=if(mode==0) "99".toByteArray() else bytes
        val result=selectedRecordFile(t,input) { copy ->
            decoded++
            if(mode==1) copy[0]='9'.code.toByte()
            val value=copy.decodeToString()
            val row=FileRecord("row-1",Point(value,"kg",bindFrom,"Asia/Shanghai","+08:00"))
            if(mode==2) listOf(row,row) else listOf(row)
        }
        if(mode==3 && result.result is VerifiedPage) {
            val page=result.result as VerifiedPage
            VerifiedReply(t,t.context,VerifiedPage(page.rows),result.proof)
        } else result
    }
    check(valid.bound(adapter)==Status.INVALID && goodWrites==0 && decoded==0) // wrong bytes, no parser call
    for(m in 1..3) { mode=m; check(valid.bound(adapter)==Status.INVALID && goodWrites==0) }
    mode=4
    check(valid.bound(adapter)==Status.STAGED && goodWrites==1)
    check(valid.bound(adapter)==Status.UNCHANGED && goodWrites==1)
    check(valid.view()!!.single().original.origin==digest)
    check((valid.view()!!.single().original.body as Point).value=="61.20")
    val wrongIssuer=testReader(p,verifier)
    val notDigest=BoundPort.synthetic(verifier,p,"quality-file-v1",setOf("unknown"),setOf(ReadOperation.FILE),bindIssued,bindExpiry,{bindIssued}) { error("unbound file fetched") }
    check(wrongIssuer.bound(notDigest)==Status.INVALID && goodWrites==1)
    val large=ByteArray(4_194_305)
    val largeDigest=fileDigest(large)
    val tooLarge=testReader(p,verifier)
    val largePort=BoundPort.synthetic(verifier,p,"quality-file-v1",setOf(largeDigest),setOf(ReadOperation.FILE),bindIssued,bindExpiry,{bindIssued}) { t ->
        selectedRecordFile(t,large){error("oversized bytes passed to decoder")}
    }
    check(tooLarge.bound(largePort)==Status.INVALID && goodWrites==1)
    val tooMany=testReader(p,verifier)
    val manyPort=BoundPort.synthetic(verifier,p,"quality-file-v1",setOf(digest),setOf(ReadOperation.FILE),bindIssued,bindExpiry,{bindIssued}) { t ->
        selectedRecordFile(t,bytes){ List(101){ i -> FileRecord("row-$i",Point("61","kg",bindFrom,"Asia/Shanghai","+08:00")) } }
    }
    check(tooMany.bound(manyPort)==Status.INVALID && goodWrites==1)
    val fat=p.copy(rights=Capability(Metric.BODY_FAT_PERCENT))
    val fatBytes="21.25".toByteArray()
    val fatHash=fileDigest(fatBytes)
    val fatReader=testReader(fat,verifier)
    val fatPort=BoundPort.synthetic(verifier,fat,"quality-file-v1",setOf(fatHash),setOf(ReadOperation.FILE),bindIssued,bindExpiry,{bindIssued}) { t ->
        selectedRecordFile(t,fatBytes){ listOf(FileRecord("fat-1",BodyFatPoint(it.decodeToString(),"%",bindFrom,"Asia/Shanghai","+08:00","measurement-1"))) }
    }
    check(fatReader.bound(fatPort)==Status.STAGED && goodWrites==2)
    check((fatReader.view()!!.single().value as BodyFatPercent).amount.toPlainString()=="21.25")
    println("PASS file binding: weight/body-fat, 8 strict negative cases incl. bytes/rows caps; replay unchanged")
}
