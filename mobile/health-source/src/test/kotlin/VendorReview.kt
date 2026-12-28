package org.healthdesk.source

import java.time.Instant
import java.math.BigDecimal
import org.healthdesk.contract.*

private val start=Instant.parse("2026-12-01T00:00:00Z")
private val end=start.plusSeconds(60)
private val cap=Capability(Metric.WEIGHT,changes=true,deletes=true)
private fun permit(provider:String, instance:String, metric:Metric=Metric.WEIGHT,
                   from:Instant=start, until:Instant=end, account:String="partition") : Permit {
    val src=Source(provider,"CN",instance,Transport.API)
    return Permit(src, ReadScope(SpaceLease("A","slot",1,Mode.SELF),Capture.SYSTEM,instance),
        account,1,cap.copy(metric=metric),from,until)
}
private fun row(origin:String="issuer",id:String="r1",version:Long=1,
                value:String="61.2300",unit:String="kg",at:Instant=start,
                zone:String="Asia/Shanghai",offset:String="+08:00") =
    Change(origin,id,"client",version,Point(value,unit,at,zone,offset))
private fun reader(p:Permit, owner:Owner, current:()->Permit?={p}) =
    Reader(Registry(listOf(p.source to p.rights)),p,owner,current)

// Test-only verified adapter: the fixture itself knows the original request and row ownership.
private class VerifiedFixture(p:Permit, owner:Owner, current:()->Permit?={p}) {
    val reader=reader(p,owner,current)
    private var fixture: (ReadTicket)->VerifiedReply = {error("no synthetic response")}
    private val port=testPort(p,owner){fixture(it)}
    fun api(fetch:(String?,String?)->Page):Status {
        fixture={t ->
            val page=fetch(t.context.checkpoint,t.context.continuation)
            goodReply(t,page.rows,page.checkpoint,page.continuation)
        }
        return reader.bound(port)
    }
    fun view()=reader.view()
    fun snapshot()=reader.snapshot()
}

internal fun vendorReview() {
    val h=permit("huawei","hw-app")
    val o=permit("oppo","oppo-app")
    val n=permit("honor","honor-app")
    var commits=0
    val owner=Owner.synthetic { commits++; CommitOutcome.COMMITTED }
    var fetched=0
    val disabled=Reader(Registry(listOf(h.source to h.rights)),h){h}
    check(disabled.api{_,_->fetched++;Page(listOf(row()),"v1")}==Status.UNAVAILABLE)
    check(fetched==0)
    check(reader(h,owner).api(Huawei)==Status.UNAVAILABLE)
    check(reader(o,owner).api(Oppo)==Status.UNAVAILABLE)
    check(reader(n,owner).api(HonorHealthCloud)==Status.UNAVAILABLE)
    check(HonorHealthSdk.changes(null)==Fault.UNAVAILABLE && commits==0)
    println("PASS default disabled and three vendor stubs no writes")

    val hs=VerifiedFixture(h,owner)
    val os=VerifiedFixture(o,owner)
    val ns=VerifiedFixture(n,owner)
    check(hs.api{_,_->Page(listOf(row()),"h1")}==Status.STAGED)
    check(os.api{_,_->Page(listOf(row(value="61230.00",unit="g")),"o1")}==Status.STAGED)
    check(ns.api{_,_->Page(listOf(row()),"n1")}==Status.STAGED)
    check(select(listOf(hs.reader,os.reader,ns.reader),null)==null)
    for ((r,p) in listOf(hs to h,os to o,ns to n)) {
       val s=select(listOf(hs.reader,os.reader,ns.reader),p.source)!!.single()
       check(s.binding.source==p.source && s.binding.account==p.account)
       check((s.value as Scalar).amount.compareTo(BigDecimal("61.23"))==0)
       check(r.view()!!.size==1)
    }
    check((os.view()!!.single().original.body as Point).value=="61230.00")
    val other=permit("honor","other-account",account="other")
    check(select(listOf(hs.reader,reader(other,owner)),h.source)==null)
    println("PASS three sources segregated; exact kg/g; explicit selection; no cross-account grouping")

    val beforeRevoke=commits
    var live:Permit?=n
    val revoked=VerifiedFixture(n,owner){live}
    check(revoked.api{_,_->live=null;Page(listOf(row()),"n2")}==Status.DENIED)
    check(commits==beforeRevoke && revoked.snapshot().phase==Phase.REVOKED && revoked.view()==null)
    live=n
    check(revoked.api{_,_->error("retired grant fetched")}==Status.DENIED)
    println("PASS revocation during provider call prevents write and old grant reuse")

    val replay=VerifiedFixture(h,owner)
    val r=row()
    check(replay.api{_,_->Page(listOf(r),"d1")}==Status.STAGED)
    check(replay.api{_,_->Page(listOf(r),"d2")}==Status.UNCHANGED)
    check(replay.view()!!.size==1)
    check(replay.api{_,_->Page(listOf(row(version=1,value="62")),"d3")}==Status.CONFLICT)
    val deleted=r.copy(version=2,body=Delete)
    check(replay.api{c,_->check(c=="d2");Page(listOf(deleted),"d3")}==Status.STAGED)
    check(replay.view()!!.isEmpty())
    check(replay.api{_,_->Page(listOf(r),"d4")}==Status.UNCHANGED)
    check(replay.view()!!.isEmpty())
    check(replay.api{_,_->Page(listOf(r.copy(version=3)),"d5")}==Status.CONFLICT)
    println("PASS exact replay/same-version conflict/delete tombstone/late replay")

    val perc=VerifiedFixture(h,owner)
    val before=commits
    check(perc.api{_,_->Page(listOf(row(unit="%",value="22.5")),"p1")}==Status.INVALID)
    val pulse=VerifiedFixture(permit("oppo","pulse",Metric.PULSE),owner)
    check(pulse.api{_,_->Page(listOf(row(unit="%",value="22.5")),"p2")}==Status.INVALID && commits==before)
    check(Metric.BODY_FAT_PERCENT in Metric.entries)
    println("PASS percentage is not mistaken for weight/pulse; independent body-fat metric")

}
