package org.healthdesk.source

internal fun sportCloudContract() {
    val p = sportPermit("xingzhe",Transport.API)
    val ig = sportPermit("igpsport",Transport.API)
    val writes = mutableListOf<Commit>()
    val owner = Owner.synthetic(object: Storage {
        override fun commit(batch: Commit): CommitOutcome {
            writes.add(batch)
            return CommitOutcome.UNKNOWN
        }
        override fun reconcile(batch: Commit): CommitOutcome {
            check(batch === writes.single())
            return CommitOutcome.COMMITTED
        }
    })
    check(Xingzhe.read(null,null)==Fault.UNAVAILABLE && IGPSport.read(null,null)==Fault.UNAVAILABLE)
    check(testReader(ig,owner).bound(testPort(ig,owner) { goodReply(it,listOf(testChange(body=session()))) })==Status.INVALID)
    val item = ActivityFixture(p,"issuer","ride",1,Sport.CYCLING,span(0,60),"Asia/Shanghai",
        "+08:00","+08:00","123.450",UnverifiedFields("0","12.0"))
    fun attempt(row: ActivityFixture) = testReader(p,owner).bound(testPort(p,owner) {
        activityPage(it,it.context,0,listOf(item,row),null)
    })
    for (other in listOf(ig,p.copy(account="wrong"),p.copy(generation=2),
        p.copy(scope=p.scope.copy(lease=p.scope.lease.copy(slot="another")))))
        check(attempt(item.copy(observed=other))==Status.INVALID)
    check(attempt(item.copy(issuer="foreign"))==Status.INVALID)
    check(attempt(item.copy(metres="1"))==Status.CONFLICT)
    val r = testReader(p,owner)
    var offset = 0
    var next: Int? = 8
    var calls = 0
    val port = testPort(p,owner) { ticket ->
        calls++
        activityPage(ticket,ticket.context,offset,listOf(item),next)
    }
    check(r.bound(port)==Status.INVALID)
    next=1
    check(r.bound(port)==Status.STAGED && r.view()==null)
    next=null
    check(r.bound(port)==Status.INVALID && writes.isEmpty())
    offset=1
    check(r.bound(port)==Status.COMMIT_UNKNOWN && r.view()==null)
    check(r.bound(port)==Status.COMMIT_UNKNOWN && calls==4 && writes.size==1)
    check(r.reconcile()==Status.UNCHANGED && r.bound(port)==Status.COMPLETE)
    val chosen = select(listOf(r),p.source)!!.single()
    val summary = chosen.value as ExerciseSummary
    check(summary.active==null && summary.session.samples.isEmpty() && summary.session.distance!!.raw=="123.450")
    check(summary.session.unverified==item.unverified && chosen.original.id=="ride")
    check(select(listOf(r),null)==null && chosen.binding==p && chosen.adapterVersion=="sdk-v1")
    println("PASS U07c disabled clouds, bound offset pages, unverified values and reconciliation")
}
