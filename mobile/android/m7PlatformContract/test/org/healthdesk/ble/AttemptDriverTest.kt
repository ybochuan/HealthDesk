package org.healthdesk.ble

import org.junit.Assert.*
import org.junit.Test

class AttemptDriverTest {
    private class Ref
    private val p=Ref(); private val c=Ref(); private val s=Ref(); private val h=Ref(); private val d=Ref()
    private val owner=Ref();private val lease=Ref()
    private var grants:GrantView<Ref>?=GrantView(owner,lease,1,p,true,true,true,true,true)
    private var security:LinkView<Ref,Ref>?=LinkView(p,c,true,true,0,true,16)
    private var now=0L
    private var cancel: (() -> Unit)?=null
    private var timer:(()->Unit)->(()->Unit)? = { task -> cancel=task;{cancel=null} }
    private val seen=mutableListOf<String>()
    private val a=SubscriptionLifecycle<Ref,Ref,Ref,Ref,Ref>(p,Profile.WEIGHT,owner,lease,1,
        {grants},{security},{now},{seen+="close"})
    private val drv=AttemptDriver(a,p,Profile.WEIGHT,{timer(it)})
    private val graph=listOf(ServiceNode(s,sigUuid(Profile.WEIGHT.service),true,listOf(
        CharacteristicNode(h,s,sigUuid(Profile.WEIGHT.characteristic),false,true,listOf(DescriptorNode(d,h,sigUuid(0x2902)))))))
    private fun begin(){drv.start({seen+="connect";c},{p},{seen+="orphan"})}
    private fun connected(){a.connected(p,c,true);drv.discover(p,c){seen+="discover";true}}
    private fun services(){a.services(p,c,true){graph}}
    private fun subscribe(local:Boolean=true,write:Boolean=true){
        drv.subscribe(p,c,{g,k->assertSame(c,g);assertSame(h,k);seen+="notify";local},
            {g,k,v->assertSame(c,g);assertSame(d,k);assertArrayEquals(byteArrayOf(2,0),v);seen+="write";write})
    }
    @Test fun grantMustPrecedeConnect(){grants=null;begin();assertTrue(seen.isEmpty());assertNull(cancel)}
    @Test fun noTimerNoConnection(){timer={null};begin();assertTrue(seen.isEmpty());assertTrue(a.terminal)}
    @Test fun synchronousTimerCannotGrantConnection(){timer={it();{}};begin();assertTrue(seen.isEmpty());assertTrue(a.terminal)}
    @Test fun exactlyOneStartAndCallbackChainedDiscovery(){
        begin();begin();drv.discover(p,c){fail("no connected receipt");false};connected()
        assertEquals(listOf("connect","discover"),seen);drv.close();assertNull(cancel);assertEquals("close",seen.last())
    }
    @Test fun cachedGraphCannotStartSubscriptionBeforeSuccessfulDiscoveryReceipt(){
        begin();connected();subscribe();assertEquals(listOf("connect","discover"),seen)
    }
    @Test fun exactOriginalGraphAndWriteReceipt(){
        begin();connected();services();subscribe()
        val b=byteArrayOf(0,1,0)
        assertEquals(Packet.IGNORED,a.packet(p,c,s,h,b));a.descriptor(p,c,d,true){_,_,_->true}
        assertEquals(Packet.FORMAT_VALID,a.packet(p,c,s,h,b))
        assertEquals(listOf("connect","discover","notify","write"),seen)
    }
    @Test fun missingCurrentLinkNeverStartsDiscovery(){begin();security=null;connected();assertEquals(listOf("connect","close"),seen)}
    @Test fun failedRegistrationNeverWrites(){begin();connected();services();subscribe(false);assertEquals(listOf("connect","discover","notify","close"),seen)}
    @Test fun revokedBetweenRegisterAndWriteStopsSecondOperation(){begin();connected();services()
        drv.subscribe(p,c,{_,_->grants=null;true},{_,_,_->fail("revoked");false})
        assertTrue(a.terminal);assertEquals("close",seen.last())
    }
    @Test fun foreignClientCannotStartSideEffects(){begin();connected();services()
        drv.subscribe(p,Ref(),{_,_->fail("foreign");false},{_,_,_->false});subscribe()
        assertEquals(listOf("connect","discover","notify","write"),seen)
    }
    @Test fun immediateReturnDoesNotResurrectRevokedClient(){
        drv.start({drv.close();c},{p},{seen+="orphan"});assertEquals(listOf("orphan"),seen)
        begin();assertEquals(listOf("orphan"),seen)
    }
    @Test fun idleDeadlineAndRevocationCloseOnlyOnce(){begin();now=30_000;cancel!!.invoke();drv.close()
        assertEquals(listOf("connect","close"),seen);assertNull(cancel)}
    @Test fun discoveryFailureClosesClient(){begin();a.connected(p,c,true);drv.discover(p,c){throw SecurityException()}
        assertEquals(listOf("connect","close"),seen)}
    @Test fun originalClientReadFailureReleasesUnhandedClientOnce(){drv.start({c},{throw SecurityException()},{seen+="orphan"})
        drv.close();assertEquals(listOf("orphan"),seen)}
    @Test fun prematureSingleDeadlineCannotLeaveUnboundedPendingAttempt(){
        begin();now=100;cancel!!.invoke();assertNull(cancel);assertTrue(a.terminal);assertEquals(listOf("connect","close"),seen)
    }
    @Test fun completedSubscriptionSurvivesOrdinaryDeadline(){
        begin();connected();services();subscribe();a.descriptor(p,c,d,true){_,_,_->true}
        now=30_000;cancel!!.invoke();assertFalse(a.terminal);drv.close()
    }
    @Test fun failureToReleaseOrphanIsObservable(){drv.start({c},{throw SecurityException()},{throw SecurityException()})
        assertTrue(drv.releaseFailed)}
}
