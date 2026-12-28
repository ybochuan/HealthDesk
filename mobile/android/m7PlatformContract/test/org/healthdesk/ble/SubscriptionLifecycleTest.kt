package org.healthdesk.ble

import org.junit.Assert.*
import org.junit.Test
import java.util.UUID

class SubscriptionLifecycleTest {
    private data class Ref(val value: Int = 1)
    private val p=Ref(); private val c=Ref(); private val s=Ref(); private val h=Ref(); private val d=Ref()
    private val owner=Any(); private val lease=Any()
    private var live: GrantView<Ref>?=GrantView(owner,lease,7,p,true,true,true,true,true)
    private var link: LinkView<Ref,Ref>?=LinkView(p,c,true,true,0,true,16)
    private var now=100L
    private var closes=0
    private fun run(profile: Profile=Profile.WEIGHT, epoch:Long=7, cleanup: (Ref)->Unit={assertSame(c,it);closes++}) =
        SubscriptionLifecycle<Ref,Ref,Ref,Ref,Ref>(p,profile, owner,lease,epoch,
            {live}, {link}, {now}, cleanup)
    private fun graph(profile:Profile=Profile.WEIGHT) =
        ServiceNode(s,sigUuid(profile.service),true,listOf(
            CharacteristicNode(h,s,sigUuid(profile.characteristic),profile.notify,!profile.notify,
                listOf(DescriptorNode(d,h,sigUuid(0x2902))))))
    private fun SubscriptionLifecycle<Ref,Ref,Ref,Ref,Ref>.connect() {
        assertTrue(returned(p,c)); connected(p,c,true)
    }
    private fun SubscriptionLifecycle<Ref,Ref,Ref,Ref,Ref>.discover(
        profile:Profile=Profile.WEIGHT, graph:List<ServiceNode<Ref,Ref,Ref>> = listOf(graph(profile))) {
        connect(); discoveryStarted(p,c,true); services(p,c,true,graph)
    }
    private fun SubscriptionLifecycle<Ref,Ref,Ref,Ref,Ref>.write(profile:Profile=Profile.WEIGHT) {
        discover(profile); localRegistered(p,c,h,true)
        writeStarted(p,c,d,if(profile.notify) byteArrayOf(1,0) else byteArrayOf(2,0),true)
    }
    private fun SubscriptionLifecycle<Ref,Ref,Ref,Ref,Ref>.services(p:Ref,c:Ref,ok:Boolean,g:List<ServiceNode<Ref,Ref,Ref>>) = services(p,c,ok) { g }
    private fun SubscriptionLifecycle<Ref,Ref,Ref,Ref,Ref>.descriptor(p:Ref,c:Ref,d:Ref,ok:Boolean) = descriptor(p,c,d,ok) { _,_,_->true }
    private val bytes = byteArrayOf(0,1,0)
    @Test fun waitForSuccessfulOriginalDescriptorReceipt() {
        val a=run(); a.write()
        assertEquals(Packet.IGNORED,a.packet(p,c,s,h,bytes)); a.descriptor(p,c,d,true)
        assertEquals(Packet.FORMAT_VALID,a.packet(p,c,s,h,bytes)); a.close()
        assertEquals(1,closes)
    }
    @Test fun subscriptionsOfFourProfilesUseOriginalParser() {
        for ((profile,raw) in listOf(Profile.HEART to byteArrayOf(0,72),Profile.PRESSURE to byteArrayOf(0,120,0,80,0,93,0),
            Profile.TEMPERATURE to byteArrayOf(0,37,0,0,0), Profile.WEIGHT to bytes)) {
            val a=run(profile); a.write(profile); a.descriptor(p,c,d,true)
            assertEquals(Packet.FORMAT_VALID,a.packet(p,c,s,h,raw)); assertEquals(Packet.MALFORMED,a.packet(p,c,s,h,byteArrayOf(0))); a.close()
        }
    }
    @Test fun snapshotEveryGrantFieldIncludingIdentityAndPeerSelection() {
        val base=live!!
        for (bad in listOf(null,base.copy(owner=Any()),base.copy(lease=Any()),base.copy(epoch=8),
                base.copy(peer=Ref()),base.copy(explicit=false),base.copy(self=false),base.copy(trusted=false),base.copy(foreground=false),base.copy(permitted=false))) {
            live=bad; val a=run(); assertFalse(a.returned(p,c)); live=base; assertFalse(a.returned(p,c)); a.close()
        }; assertEquals(0,closes)
    }
    @Test fun epochSwitchCannotReviveAndReleaseIsOnce() {
        val base=live!!; val a=run(); a.write(); live=base.copy(epoch=8); a.descriptor(p,c,d,true); live=base
        a.descriptor(p,c,d,true); assertEquals(Packet.IGNORED,a.packet(p,c,s,h,bytes)); a.close(); a.close(); assertEquals(1,closes)
    }
    @Test fun bondAloneMissingOrOtherClientLinkProofRejected() {
        val proof=link!!
        for(bad in listOf(null,proof.copy(enabled=false),proof.copy(enabled=null),proof.copy(peer=Ref()),
            proof.copy(client=Ref()),proof.copy(le=false),proof.copy(status=5),proof.copy(aes=null),
            proof.copy(keyBytes=7))) {
            link=bad; val a=run(); a.connect(); assertTrue(a.terminal); a.close()
        }; assertEquals(9,closes)
    }
    @Test fun lossOfSecureLinkAfterReceiptDropsPacketAndRetires() {
        val a=run(); a.write(); a.descriptor(p,c,d,true); link=null
        assertEquals(Packet.IGNORED,a.packet(p,c,s,h,bytes)); assertTrue(a.terminal); assertEquals(1,closes)
    }
    @Test fun ambiguousOrInconsistentGraphRejected() {
        val n=graph(); val ch=n.chars.single(); val desc=ch.descriptors.single()
        val wrong=UUID(0,0)
        val invalid=listOf(emptyList(),listOf(n,n),listOf(n.copy(primary=false)),listOf(n.copy(uuid=wrong)),
            listOf(n.copy(chars=listOf(ch,ch))),listOf(n.copy(chars=listOf(ch.copy(uuid=wrong)))),
            listOf(n.copy(chars=listOf(ch.copy(parent=Ref())))),listOf(n.copy(chars=listOf(ch.copy(indicate=false,notify=true)))),
            listOf(n.copy(chars=listOf(ch.copy(descriptors=emptyList())))),listOf(n.copy(chars=listOf(ch.copy(descriptors=listOf(desc,desc))))),
            listOf(n.copy(chars=listOf(ch.copy(descriptors=listOf(desc.copy(parent=Ref())))))),
            listOf(n.copy(chars=listOf(ch.copy(descriptors=listOf(desc.copy(uuid=wrong)))))))
        for(g in invalid) { val a=run(); a.discover(graph=g); assertTrue(a.terminal) }
        assertEquals(invalid.size,closes)
    }
    @Test fun duplicateReceiptAndWrongDescriptorPoisonOriginalOnly() {
        val a=run(); a.write(); a.descriptor(p,c,Ref(),true); a.descriptor(p,c,d,true); assertTrue(a.terminal)
        val b=run(); b.write(); b.descriptor(p,c,d,true); b.descriptor(p,c,d,true); assertTrue(b.terminal)
    }
    @Test fun staleClientCannotCompleteOrCloseNewSession() {
        val a=run(); a.write(); a.descriptor(p,Ref(),d,true); a.connected(p,Ref(),false)
        assertEquals(Packet.IGNORED,a.packet(p,c,s,h,bytes)); a.descriptor(p,c,d,true); assertEquals(Packet.FORMAT_VALID,a.packet(p,c,s,h,bytes)); a.close()
    }
    @Test fun callbackBeforeHandoffNeverTransfersOwnership() {
        val a=run(); a.connected(p,c,true); assertFalse(a.returned(p,c)); a.close(); assertEquals(0,closes)
    }
    @Test fun errorsReorderingOrEarlyCallbackNeverSubscribe() {
        val cases=listOf<(SubscriptionLifecycle<Ref,Ref,Ref,Ref,Ref>)->Unit>(
            {it.connect();it.discoveryStarted(p,c,false)}, {it.connect();it.services(p,c,true,listOf(graph()))},
            {it.connect();it.discoveryStarted(p,c,true);it.services(p,c,false,listOf(graph()))},
            {it.discover();it.localRegistered(p,c,Ref(),true)}, {it.discover();it.localRegistered(p,c,h,false)},
            {it.discover();it.writeStarted(p,c,d,byteArrayOf(2,0),true)}, {it.discover();it.descriptor(p,c,d,true)},
            {it.discover();it.localRegistered(p,c,h,true);it.writeStarted(p,c,d,byteArrayOf(1,0),true)},
            {it.discover();it.localRegistered(p,c,h,true);it.writeStarted(p,c,Ref(),byteArrayOf(2,0),true)},
            {it.discover();it.localRegistered(p,c,h,true);it.writeStarted(p,c,d,byteArrayOf(2,0),false)},
            {it.write();it.descriptor(p,c,d,false)}, {it.write();it.changed(p,c)})
        for (act in cases) { val a=run(); act(a); assertTrue(a.terminal); a.descriptor(p,c,d,true); assertEquals(Packet.IGNORED,a.packet(p,c,s,h,bytes)) }
        assertEquals(cases.size,closes)
    }
    @Test fun timeoutWithoutCallbacksOrLateSuccessDisposes() {
        val a=run(); a.connect(); now+=30_000; a.tick(); assertTrue(a.terminal)
        val b=run(); b.write(); now+=30_000; b.descriptor(p,c,d,true); assertTrue(b.terminal); assertEquals(2,closes)
    }
    @Test fun monotonicRegressionCannotExtendDeadline() {
        val a=run(); a.connect(); now--; a.tick(); assertTrue(a.terminal)
    }
    @Test fun closeFailureExposedAndNeverRetried() {
        val a=run(cleanup={closes++;throw SecurityException()}); a.write(); a.close(); a.close()
        assertTrue(a.terminal); assertTrue(a.releaseFailed); assertEquals(1,closes)
    }
    @Test fun revokedAfterSubscriptionAndWrongEndpointProduceNoRecord() {
        val a=run(); a.write(); a.descriptor(p,c,d,true)
        assertEquals(Packet.IGNORED,a.packet(p,c,Ref(),h,bytes)); assertEquals(Packet.IGNORED,a.packet(p,c,s,Ref(),bytes))
        a.close(); assertEquals(Packet.IGNORED,a.packet(p,c,s,h,bytes))
    }
    @Test fun unauthorizedOrForeignGraphCannotEvenBeInspected() {
        var reads=0
        val a=run(); a.connect(); a.discoveryStarted(p,c,true)
        a.services(p,Ref(),true) { reads++; listOf(graph()) }
        live=null
        a.services(p,c,true) { reads++; listOf(graph()) }
        assertEquals(0,reads); assertTrue(a.terminal); assertEquals(1,closes)
    }
    @Test fun changedDescriptorParentAtReceiptCannotArm() {
        val a=run(); a.write(); a.descriptor(p,c,d,true) { _,_,_-> false }
        assertTrue(a.terminal); assertEquals(Packet.IGNORED,a.packet(p,c,s,h,bytes))
    }
    @Test fun changedGraphPermissionFailsClosedWithoutLeakingException() {
        val a=run(); a.connect(); a.discoveryStarted(p,c,true)
        a.services(p,c,true) { throw SecurityException() }; assertTrue(a.terminal); assertEquals(1,closes)
    }
    @Test fun nonpositiveEpochCannotTransferReturnedClient() {
        live=live!!.copy(epoch=0); val a=run(epoch=0)
        assertFalse(a.returned(p,c)); assertTrue(a.terminal); assertEquals(0,closes)
    }
    @Test fun failedPeerHandoffCannotBeReusedForAnotherReturn() {
        val a=run(); assertFalse(a.returned(Ref(),c)); assertFalse(a.returned(p,Ref()))
        assertTrue(a.terminal); assertEquals(0,closes)
    }
}
