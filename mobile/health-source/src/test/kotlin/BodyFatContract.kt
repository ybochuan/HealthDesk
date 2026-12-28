package org.healthdesk.source

import java.math.BigDecimal

internal fun bodyFatContract(){
    val p=testPermit(metric=Metric.BODY_FAT_PERCENT)
    val writes=mutableListOf<Commit>()
    val owner=Owner.synthetic { writes.add(it);CommitOutcome.COMMITTED }
    val r=testReader(p,owner)
    val raw=BodyFatPoint("22.500","%",bindFrom,"Asia/Shanghai","+08:00","measurement-1")
    var input=listOf(testChange(body=raw))
    var checkpoint="bf1"
    val port=testPort(p,owner){ticket->goodReply(ticket,input,checkpoint)}
    check(r.bound(port)==Status.STAGED)
    val sample=r.view()!!.single()
    val value=sample.value as BodyFatPercent
    check(value.amount==BigDecimal("22.500") && value.unit=="%")
    check(sample.original.body==raw && value.measurementGroup=="measurement-1")
    check(writes.size==1 && writes.single().rows.single().body==raw)
    val cases=listOf<Body>(
        raw.copy(value="-1"),raw.copy(value="0.225",unit="ratio"),
        raw.copy(value="1e-2"),raw.copy(value=""),raw.copy(measurementGroup="wrong group"),
        Point("22.5","%",bindFrom,"Asia/Shanghai","+08:00"),
        Point("61","kg",bindFrom,"Asia/Shanghai","+08:00")
    )
    checkpoint="bf2"
    for ((i,b) in cases.withIndex()){
        input=listOf(testChange("invalid"+i,b))
        check(r.bound(port)==Status.INVALID)
        check(writes.size==1 && r.view()==null)
    }
    input=listOf(testChange("outlier",raw.copy(value="100.000000001")))
    check(r.bound(port)==Status.REVIEW_REQUIRED && writes.size==1 && r.view()==null)
    input=listOf(testChange("nano",raw.copy(at=bindFrom.plusNanos(1))))
    check(r.bound(port)==Status.REVIEW_REQUIRED && writes.size==1 && r.view()==null)
    input=listOf(testChange("zero",raw.copy(value="0")),testChange("hundred",raw.copy(value="100.0")))
    check(r.bound(port)==Status.STAGED && writes.size==2 && r.view()!!.size==3)
    val weight=testPermit()
    val w=testReader(weight,owner)
    val wp=testPort(weight,owner){ticket->goodReply(ticket,listOf(testChange(body=raw)),"w1")}
    check(w.bound(wp)==Status.INVALID && writes.size==2)
    val pulse=testPermit(metric=Metric.PULSE)
    val pr=testReader(pulse,owner)
    val pp=testPort(pulse,owner){ticket->goodReply(ticket,listOf(testChange(body=raw)),"p1")}
    check(pr.bound(pp)==Status.INVALID && writes.size==2)
    check(select(listOf(r,w),p.source)==null)
    // Shared verified measurement-group is retained, but never used for cross-metric merge.
    val linkedWeight=testReader(weight,owner)
    val linkedPoint=Point("61.20","kg",bindFrom,"Asia/Shanghai","+08:00",measurementGroup="measurement-1")
    val linkedPort=testPort(weight,owner){t->goodReply(t,listOf(testChange(body=linkedPoint)),"linked")}
    check(linkedWeight.bound(linkedPort)==Status.STAGED && (linkedWeight.view()!!.single().original.body as Point).measurementGroup=="measurement-1")
    check(select(listOf(r,linkedWeight),p.source)==null)
    val badGroup=testReader(weight,owner)
    val badPort=testPort(weight,owner){t->goodReply(t,listOf(testChange(body=linkedPoint.copy(measurementGroup="bad group"))),"bad")}
    check(badGroup.bound(badPort)==Status.INVALID)
    val missing=testReader(p,owner)
    val mp=testPort(p,owner){ticket->goodReply(ticket,emptyList(),"empty")}
    check(missing.bound(mp)==Status.UNCHANGED && missing.snapshot().phase==Phase.EMPTY && missing.view()!!.isEmpty())
    println("PASS typed body-fat percentage lexical/range/time/source/metric checks; no inferred missing or cross-metric selection")
}
