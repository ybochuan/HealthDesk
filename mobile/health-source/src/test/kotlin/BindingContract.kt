package org.healthdesk.source

import java.time.Instant
import org.healthdesk.contract.*

internal val bindFrom=Instant.parse("2026-12-01T00:00:00Z")
internal val bindUntil=bindFrom.plusSeconds(60)
internal val bindIssued=bindUntil.plusSeconds(1)
internal val bindExpiry=bindIssued.plusSeconds(300)
internal fun testPermit(provider:String="honor", metric:Metric=Metric.WEIGHT, instance:String="scale-app",
                        transport:Transport=Transport.API):Permit {
    val source=Source(provider,"CN",instance,transport)
    val capability=Capability(metric,changes=transport in setOf(Transport.API,Transport.SDK),
        deletes=transport in setOf(Transport.API,Transport.SDK))
    return Permit(source,ReadScope(SpaceLease("A","slot",1,Mode.SELF),Capture.SYSTEM,instance),
        "partition",1,capability,bindFrom,bindUntil)
}
internal fun testReader(p:Permit, owner:Owner, current:()->Permit?={p})=
    Reader(Registry(listOf(p.source to p.rights)),p,owner,current)
internal fun testChange(id:String="r",body:Body=Point("61.20","kg",bindFrom,"Asia/Shanghai","+08:00")) =
    Change("issuer",id,"client",1,body)
internal fun goodReply(ticket:ReadTicket, rows:List<Change>, advance:String?=null,
                       next:String?=null):VerifiedReply =
    VerifiedReply(ticket,ticket.context,VerifiedPage(rows.map { VerifiedRow(ticket.context.permit,it.origin,it) },advance,next))
internal fun testPort(p:Permit,owner:Owner,ops:Set<ReadOperation> = ReadOperation.entries.toSet(),
                      clock:()->Instant={bindIssued}, fetch:(ReadTicket)->VerifiedReply):BoundPort =
    BoundPort.synthetic(owner,p,"sdk-v1",setOf("issuer"),ops,bindIssued,bindExpiry,clock,fetch)

internal fun bindingContract(){
    val p=testPermit()
    val writes=mutableListOf<Commit>()
    val owner=Owner.synthetic { writes.add(it);CommitOutcome.COMMITTED }
    val r=testReader(p,owner)
    check(runCatching { Registry.legacyFixture(listOf(p.source to p.rights)) }.exceptionOrNull() is IllegalArgumentException)
    check(runCatching { Registry.legacyFixture(listOf(p.source.copy(provider="fixture") to Capability(Metric.BODY_FAT_PERCENT))) }.exceptionOrNull() is IllegalArgumentException)
    var calls=0
    check(r.api{_,_->calls++;Page(listOf(testChange()),"c1")}==Status.UNAVAILABLE)
    check(calls==0 && writes.isEmpty())

    val wrong=listOf(
        p.copy(source=p.source.copy(provider="huawei")),
        p.copy(source=p.source.copy(region="GLOBAL")),
        p.copy(source=p.source.copy(instance="other"),scope=p.scope.copy(sourceInstance="other")),
        p.copy(account="other"),
        p.copy(generation=2),
        p.copy(scope=p.scope.copy(lease=p.scope.lease.copy(epoch=2))),
        p.copy(rights=p.rights.copy(metric=Metric.PULSE)),
        p.copy(source=p.source.copy(transport=Transport.SDK))
    )
    for (other in wrong) {
        val x=testPort(other,owner){calls++;error("wrong binding fetched")}
        check(r.bound(x)==Status.INVALID)
    }
    val wrongOwner=testPort(p,Owner.synthetic { error("wrong owner wrote") }){calls++;error("wrong owner fetched")}
    check(r.bound(wrongOwner)==Status.INVALID && calls==0 && writes.isEmpty())

    var mode=0
    var first:VerifiedReply?=null
    var expectedTicket:ReadTicket?=null
    val port=testPort(p,owner){ticket->
        calls++
        expectedTicket=ticket
        when(mode){
            0 -> goodReply(ticket,listOf(testChange()),"c1").also{first=it}
            1 -> first!!
            2 -> VerifiedReply(ticket,ticket.context.copy(version="other"),VerifiedPage(emptyList(),"c2"))
            3 -> VerifiedReply(ticket,ticket.context.copy(continuation="bad"),VerifiedPage(emptyList(),"c2"))
            4 -> VerifiedReply(ticket,ticket.context.copy(operation=ReadOperation.BASELINE),VerifiedPage(emptyList(),"c2"))
            5 -> VerifiedReply(ticket,ticket.context,VerifiedPage(listOf(VerifiedRow(p,"issuer",testChange("good")),VerifiedRow(wrong[0],"issuer",testChange("other"))),"c2"))
            6 -> VerifiedReply(ticket,ticket.context,VerifiedPage(listOf(VerifiedRow(p,"foreign",testChange("other").copy(origin="foreign"))),"c2"))
            7 -> VerifiedReply(ticket,ticket.context,VerifiedPage(listOf(VerifiedRow(p.copy(rights=p.rights.copy(metric=Metric.PULSE)),"issuer",testChange("other"))),"c2"))
            8 -> VerifiedReply(ticket,ticket.context.copy(permit=p.copy(generation=2)),VerifiedPage(emptyList(),"c2"))
            9 -> VerifiedReply(ticket,ticket.context.copy(checkpoint="wrong"),VerifiedPage(emptyList(),"c2"))
            10 -> VerifiedReply(ticket,ticket.context,VerifiedPage(listOf(VerifiedRow(p,"issuer",testChange("other").copy(origin="foreign"))),"c2"))
            else -> goodReply(ticket,listOf(testChange("r2")),"c2")
        }
    }
    check(r.bound(port)==Status.STAGED)
    check(writes.size==1 && writes[0].adapterVersion=="sdk-v1" && writes[0].readRequestId==expectedTicket!!.id)
    check(r.view()!!.single().adapterVersion=="sdk-v1")
    for(i in 1..10){
        mode=i
        check(r.bound(port)==Status.INVALID)
        check(writes.size==1 && r.view()==null && r.snapshot().lastComplete!!.single().original.id=="r")
        check(expectedTicket!!.context.checkpoint=="c1")
    }
    mode=11
    check(r.bound(port)==Status.STAGED && writes.size==2 && r.view()!!.size==2)
    val copy=testPort(p,owner){error("replacement adapter fetched")}
    check(r.bound(copy)==Status.INVALID)
    check(testReader(p,owner).bound(port)==Status.INVALID)
    check(r.api{_,_->error("legacy bypass")}==Status.UNAVAILABLE)
    val transportCalls = calls
    val unissued = ReadTicket(ReadContext(p,"sdk-v1",ReadOperation.BASELINE,null,null))
    check(port.retrieve(unissued)==Fault.INVALID_SOURCE && calls==transportCalls)
    check(port.retrieve(expectedTicket!!)==Fault.INVALID_SOURCE && calls==transportCalls)
    println("PASS bound request/owner/permit/version/operation/cursor/issuer/row identity and replay; adapter cannot move reader")

    var now=bindIssued
    var revoked:Permit?=p
    var count=0
    val expiring=testReader(p,owner){revoked}
    val expPort=testPort(p,owner,clock={now}){ticket->
        count++
        now=bindExpiry
        goodReply(ticket,listOf(testChange()),"z")
    }
    val before=writes.size
    check(expiring.bound(expPort)==Status.DENIED && expiring.view()==null && writes.size==before)
    now=bindIssued
    check(expiring.bound(expPort)==Status.DENIED && count==1)

    now=bindIssued
    val liveReader=testReader(p,owner){revoked}
    val livePort=testPort(p,owner,clock={now}){ticket->goodReply(ticket,listOf(testChange()),"z")}
    check(liveReader.bound(livePort)==Status.STAGED)
    now=bindExpiry
    check(liveReader.snapshot().phase==Phase.REVOKED && liveReader.view()==null)
    now=bindIssued
    val retiredReader=testReader(p,owner){revoked}
    val retiredPort=testPort(p,owner){ticket->revoked=null;goodReply(ticket,listOf(testChange()),"zz")}
    val after=writes.size
    check(retiredReader.bound(retiredPort)==Status.DENIED && writes.size==after)
    revoked=p
    check(retiredReader.bound(retiredPort)==Status.DENIED)
    now=bindIssued.plusSeconds(10)
    val rollbackReader=testReader(p,owner)
    val rollbackPort=testPort(p,owner,clock={now}){t->goodReply(t,listOf(testChange()),"clock")}
    check(rollbackReader.bound(rollbackPort)==Status.STAGED)
    now=bindIssued.plusSeconds(5)
    check(rollbackReader.snapshot().phase==Phase.REVOKED)
    now=bindIssued.plusSeconds(20)
    check(rollbackReader.bound(rollbackPort)==Status.DENIED)
    println("PASS expiry during fetch and after publication; revoke/clock rollback stop commit and old grant reuse")

    val limited=testReader(p,owner)
    var n=0
    val limitedPort=testPort(p,owner,ops=setOf(ReadOperation.BASELINE)){ticket->n++;goodReply(ticket,listOf(testChange()),"l1")}
    check(limited.bound(limitedPort)==Status.STAGED)
    check(limited.bound(limitedPort)==Status.DENIED && n==1)
    val noDelete=testReader(p,owner)
    var noDeleteCalls=0
    val noDeletePort=testPort(p,owner,ops=setOf(ReadOperation.BASELINE,ReadOperation.CHANGES)){ticket->noDeleteCalls++;goodReply(ticket,listOf(testChange()),"l1")}
    check(noDelete.bound(noDeletePort)==Status.STAGED)
    check(noDelete.bound(noDeletePort)==Status.DENIED && noDeleteCalls==1)
    println("PASS read-operation and combined delete authorization before fetch")

    // Four transport paths keep distinct operation and identity rules.
    for (transport in listOf(Transport.SDK,Transport.BLE,Transport.FILE)) {
        val route=testPermit("honor",instance="fixture-"+transport.name,transport=transport)
        val rr=testReader(route,owner)
        val op=when(transport) {
            Transport.SDK -> ReadOperation.BASELINE
            Transport.BLE -> ReadOperation.DEVICE
            Transport.FILE -> ReadOperation.FILE
            Transport.API -> error("API exercised above")
        }
        val selectedBytes="61.20".toByteArray()
        val issuer=if(transport==Transport.FILE) fileDigest(selectedBytes) else "issuer"
        val port2=BoundPort.synthetic(owner,route,"fixture-v1",setOf(issuer),setOf(op),bindIssued,bindExpiry,{bindIssued}){t->
            check(t.context.operation==op)
            if (transport==Transport.FILE) selectedRecordFile(t,selectedBytes) { bytes ->
                listOf(FileRecord("r",Point(bytes.decodeToString(),"kg",bindFrom,"Asia/Shanghai","+08:00")))
            } else goodReply(t,listOf(testChange().copy(origin=issuer)),if(route.rights.changes)"token" else null)
        }
        check(rr.bound(port2)==Status.STAGED && rr.view()!!.single().binding.source.transport==transport)
    }
    println("PASS independently bound SDK/BLE/file read operations")

    var commit:Commit?=null
    var attempts=0
    var fetched=0
    val uncertainOwner=Owner.synthetic(object:Storage{
        override fun commit(batch:Commit):CommitOutcome {
            attempts++;commit=batch;return CommitOutcome.UNKNOWN
        }
        override fun reconcile(batch:Commit):CommitOutcome {
            check(batch===commit && batch.adapterVersion=="sdk-v1" && batch.readRequestId!=null)
            return CommitOutcome.COMMITTED
        }
    })
    val uncertain=testReader(p,uncertainOwner)
    val uncertainPort=testPort(p,uncertainOwner){t->fetched++;goodReply(t,listOf(testChange()),"u1")}
    check(uncertain.bound(uncertainPort)==Status.COMMIT_UNKNOWN)
    check(uncertain.bound(uncertainPort)==Status.COMMIT_UNKNOWN && fetched==1 && attempts==1)
    check(uncertain.reconcile()==Status.STAGED && uncertain.view()!!.single().adapterVersion=="sdk-v1")
    println("PASS bound unknown commit reconciles exact operation without new fetch/write")
}
