package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import org.healthdesk.contract.*
import org.healthdesk.preview.transport.r3.*
import org.junit.Test
import java.io.File
import java.security.SecureRandom
import java.time.Instant

/** A synthetic desktop approves each named scope; no UI authority is conferred by a QR. */
class DeliveryLabTest {
    private val ctx=InstrumentationRegistry.getInstrumentation().targetContext
    private fun fixture(name:String)=File(ctx.filesDir,name)
    private fun openInvite(raw:String,pin:String)=Invite.read(raw,pin,Instant.now().epochSecond)
    @Test fun oneWeight() {
        val raw=fixture("offer").readText()
        val invite=openInvite(raw,fixture("confirmed").readText())
        val label=fixture("label").readText()
        check(label=="A" || label=="B")
        val slot=Slot.valueOf(label)
        val slotId=label.lowercase().repeat(32)
        val instance=(if(label=="A") "1" else "2").repeat(32)
        val device=Device.open(label,fixture("run").readText())
        val root=certificate(fixture("root.der").readBytes())
        val leaf=certificate(fixture("leaf.der").readBytes())
        val live={ Instant.now().epochSecond < invite.expires }
        val approval=ApprovedWeight(fixture("receiver").readText(),slotId,
            if(slot==Slot.A) "self" else "delegate",instance,
            "2026-01-18T00:00:00.000Z","2026-01-18T23:59:59.999Z",hash(leaf.encoded))
        for(other in listOf(approval.copy(receiver="0".repeat(32)),approval.copy(mode=if(slot==Slot.A)"delegate" else "self"),
            approval.copy(instance="9".repeat(32)),approval.copy(until="2026-01-19T00:00:00.000Z")))
            check(runCatching { other.requireMatch(invite) }.isFailure)
        val channel=LabChannel(invite,device,root,leaf,approval,live)
        // Wrong server pin cannot publish even the first pairing request.
        val badFields=raw.split('|').toMutableList().apply { this[5]="0".repeat(64) }
        val provisional=badFields.joinToString("|").let { openInvite(it,hash(it.toByteArray())) }
        badFields[8]=approval.digestFor(provisional)
        val badRaw=badFields.joinToString("|")
        val bad=LabChannel(openInvite(badRaw,hash(badRaw.toByteArray())),device,root,leaf,approval,live)
        val start=R3Call.Start(invite.challenge,slotId)
        check(runCatching { bad.exchange(start) }.isFailure)
        val started=channel.exchange(start) as R3Reply.Started
        val done=channel.exchange(R3Call.Complete(started.pairingId,started.bindingId,started.generation)) as R3Reply.Credential
        val credentials=channel.exchange(R3Call.Renew(done.bindingId,done.generation)) as R3Reply.Credential
        val grant=WeightGrant(instance,slot,slotId,credentials.bindingId,credentials.generation,
            Instant.parse(approval.from),Instant.parse(approval.until),true)
        System.loadLibrary("sqlcipher")
        val db=File(ctx.noBackupFilesDir,newId())
        val key=ByteArray(32).also(SecureRandom()::nextBytes)
        fun open(create:Boolean)=MemberStore.attach(ctx, db.path, slot, instance, key.copyOf(),create)
        try {
            val id=open(true).use { m ->
                val box=m.outbox(grant,live)
                val record=m.writeWeight(live) {
                    val start=beginDraft(null,WeightUnit.kg,null)
                    val draft=saveDraft(start.copy(version=start.version+1,operation=newId(),fields=
                        WeightFields("62.40",WeightUnit.kg,"2026-01-18","12:00","Asia/Shanghai",480,"fixture-local-only")))
                    change(WeightChange(draft.operation,draft.record,draft.parent,WeightAction.ADD,draft))
                }
                val id=box.freeze(record.record,record.revision)
                val task=box.claim(id)
                val wire=task.bytes
                try {
                    val pending=channel.exchange(R3Call.Upload(id,credentials.credential,ManualBatch.parse(wire))) as R3Reply.Receipt
                    check(pending.key==id && pending.state==ReceiptState.PENDING)
                } finally {wire.fill(0)}
                // Deliberately lose the returned 202 before recording any response.
                id
            }
            open(false).use { m ->
                val box=m.outbox(grant,live)
                check(box.state(id)==DeliveryState.UNKNOWN && runCatching { box.claim(id) }.isFailure)
                val query=box.query(id)
                val receipt=channel.exchange(R3Call.Lookup(id,credentials.credential)) as R3Reply.Receipt
                check(box.finish(query,receipt)==DeliveryState.COMMITTED)
                check(runCatching { box.query(id) }.isFailure)
                fixture("verified").writeText(id.batch+"|"+id.digest)
            }
        } finally {key.fill(0)}
    }
}
