package healthdesk.b2.x2.synthetic

import healthdesk.b2.x1.synthetic.Candidate
import org.healthdesk.contract.CredentialWindow
import org.junit.Assert.*
import org.junit.Test
import java.io.File
import java.time.LocalDate
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread

class SafetyContractTest {
    private class Clock(var now:Long=1000L): ()->Long { override fun invoke()=now; fun advance(delta:Long){now+=delta} }
    private val clock=Clock()
    private val gate=GateFixture(clock)
    private fun scope(slot:String="A",space:String="fixture-space-A",container:String="fixture-private-A",
                      role:Role=Role.SELF_PROVEN_IN_FIXTURE,module:Module=Module.B2) =
        FixtureScope(slot,space,container,role,module)
    private fun owner(s:FixtureScope=scope()):OwnerRef {
        val result=gate.open(s)
        assertNotNull("synthetic actual parent arbiter lease",result)
        return result!!
    }
    private fun proof(c:Challenge, kind:ProofKind=ProofKind.PRIVATE_FIXTURE_VERIFIED,
                      o:OwnerRef=c.owner)=FixtureProof(c,o,kind)
    private fun read(o:OwnerRef):ReadGrant {
        val challenge=gate.beginRead(o)
        assertNotNull("independent read challenge",challenge)
        val g=gate.finishRead(challenge!!,proof(challenge))
        assertNotNull("fixture independent read proof must create fixed read grant",g)
        return g!!
    }
    private fun intent(p:Purpose=Purpose.WRITE, op:String="fixture-op", hash:String="fixture-body", version:Long=0,
                       plan:RestorePlan?=null)=Intent(p,op,hash,version,plan)
    private fun ticket(o:OwnerRef,g:ReadGrant,i:Intent):PurposeTicket {
        val c=gate.requestPurpose(o,g,i)
        assertNotNull("purpose-bound independent challenge",c)
        val t=gate.finishPurpose(c!!,proof(c))
        assertNotNull("independent one-time purpose ticket",t)
        return t!!
    }
    private fun validPlan(o:OwnerRef)=RestorePlan("fixture-private-archive/1","fixture-origin-space","fixture-old-container",
        o.scope.space,o.scope.container,"fixture-archive-digest",true,true,false,false)

    @Test fun realParentLeaseAloneDoesNotCreatePrivateGrant() {
        val o=owner()
        assertTrue(gate.parentLive(o))
        assertFalse(gate.canRead(o,null))
        assertNull(gate.requestPurpose(o,null,intent()))
    }
    @Test fun correctFixtureProofCreatesIndependentReadGrant() {
        val o=owner();val r=read(o)
        assertEquals(clock.now+300_000,r.deadline)
        assertTrue(gate.canRead(o,r))
    }
    @Test fun roleAndModuleNotSlotAreNecessary() {
        for(s in listOf(scope(role=Role.DELEGATE),scope(role=Role.UNKNOWN),scope(module=Module.OTHER))){
            val o=owner(s);assertTrue(gate.parentLive(o));assertNull(gate.beginRead(o))
        }
    }
    @Test fun forgedOwnerIdentityEvenWithIdenticalLeaseAndFieldsFails() {
        val o=owner(); val fake=OwnerRef(o.scope,o.lease)
        assertFalse(gate.parentLive(fake))
        assertNull(gate.beginRead(fake))
        val r=read(o); assertFalse(gate.canRead(fake,r))
        assertNull(gate.requestPurpose(fake,r,intent()))
    }
    @Test fun ordinaryCredentialDoesNotSatisfyIndependentProofAndConsumesChallenge() {
        val o=owner();val c=gate.beginRead(o)
        assertNotNull(c)
        assertNull(gate.finishRead(c!!,proof(c,ProofKind.ORDINARY_FIXTURE_ONLY)))
        assertNull(gate.finishRead(c,proof(c)))
    }
    @Test fun otherPrivateDomainProofDoesNotSatisfyB2() {
        val o=owner();val c=gate.beginRead(o);assertNotNull(c)
        assertNull(gate.finishRead(c!!,proof(c,ProofKind.OTHER_PRIVATE_FIXTURE)))
        assertFalse(gate.canRead(o,null))
    }
    @Test fun fixtureProofOfAnotherChallengeOrOwnerCannotBeReplayed() {
        val a=owner();val first=gate.beginRead(a);assertNotNull(first)
        val firstProof=proof(first!!)
        val b=owner(scope("B","fixture-space-B","fixture-private-B"))
        val second=gate.beginRead(b);assertNotNull(second)
        assertNull(gate.finishRead(second!!,firstProof))
        assertNull(gate.finishRead(second,proof(second)))
        assertNull(gate.finishRead(first,firstProof))
        assertTrue(gate.canRead(b,read(b)))
    }
    @Test fun readChallengeSingleUseAndStaleCallbackCannotKillNewGrant() {
        val o=owner();val old=gate.beginRead(o);assertNotNull(old)
        val first=gate.finishRead(old!!,proof(old));assertNotNull(first)
        assertNull(gate.finishRead(old,proof(old)))
        val fresh=read(o)
        assertFalse(gate.canRead(o,first))
        assertNull(gate.finishRead(old,proof(old)))
        assertTrue(gate.canRead(o,fresh))
    }
    @Test fun challengeClockBoundaryIsExclusive() {
        val o=owner();val c=gate.beginRead(o);assertNotNull(c)
        clock.advance(89_999)
        assertNotNull(gate.finishRead(c!!,proof(c)))
        val next=gate.beginRead(o);assertNotNull(next)
        clock.advance(90_000)
        assertNull(gate.finishRead(next!!,proof(next)))
    }
    @Test fun readDeadlineFixedDespiteParentTouchAndRepeatedRead() {
        val o=owner();val r=read(o);val original=r.deadline
        clock.advance(299_999)
        assertTrue(gate.touchParent(o));assertTrue(gate.canRead(o,r))
        assertEquals(original,r.deadline)
        clock.advance(1)
        assertTrue(gate.parentLive(o));assertFalse(gate.canRead(o,r))
        assertNull(gate.requestPurpose(o,r,intent()))
    }
    @Test fun clockRollbackClearsPrivateAndParentAuthority() {
        val o=owner();val r=read(o);clock.advance(1);assertTrue(gate.canRead(o,r))
        clock.advance(-1);assertFalse(gate.canRead(o,r))
        clock.advance(2);assertFalse(gate.canRead(o,r));assertFalse(gate.parentLive(o))
    }
    @Test fun sameSlotDifferentLocalSpaceAndABARevokeOldProofs() {
        val a=owner();val r1=read(a);val t1=ticket(a,r1,intent())
        val b=owner(scope("A","fixture-space-B","fixture-private-B"))
        assertFalse(gate.canRead(a,r1));assertNull(gate.commitSyntheticChange(b,t1,intent()))
        val next=owner();val r2=read(next)
        assertFalse(gate.canRead(next,r1));assertFalse(gate.revokePrivate(a))
        assertTrue(gate.canRead(next,r2));assertNotSame(a,next)
    }
    @Test fun eachRealCredentialWindowSignalAndDeviceSignalLossClearsOldRead() {
        val good=DeviceSignals()
        val bad=listOf(
            good.copy(window=good.window.copy(observedFocus=false)),
            good.copy(window=good.window.copy(actualFocus=false)),
            good.copy(window=good.window.copy(topResumed=false)),
            good.copy(window=good.window.copy(resumed=false)),
            good.copy(interactive=false),good.copy(secure=false),good.copy(locked=true))
        for(s in bad){
            val o=owner();val r=read(o)
            gate.setSignals(s)
            assertFalse(gate.canRead(o,r));assertNull(gate.beginRead(o))
            assertNull(gate.open(scope()))
            gate.setSignals(good)
            assertFalse("regaining focus must not revive old authority",gate.canRead(o,r))
        }
    }
    @Test fun routeAndPoseChangeRevokePrivateEvenWhenParentStillCurrent() {
        val o=owner();val r=read(o);val t=ticket(o,r,intent())
        gate.routeOrPoseChanged()
        assertTrue(gate.parentLive(o));assertFalse(gate.canRead(o,r))
        assertNull(gate.commitSyntheticChange(o,t,intent()))
        val fresh=read(o);assertTrue(gate.canRead(o,fresh))
    }
    @Test fun privateRevocationIsIndependentOfOrdinaryLeaseAndClearsPendingProof() {
        val o=owner();val r=read(o);val c=gate.requestPurpose(o,r,intent());assertNotNull(c)
        assertTrue(gate.revokePrivate(o));assertTrue(gate.parentLive(o))
        assertFalse(gate.canRead(o,r));assertNull(gate.finishPurpose(c!!,proof(c)))
    }
    @Test fun readProofIsNotSecondPurposeProof() {
        val o=owner();val rc=gate.beginRead(o);assertNotNull(rc)
        val p=proof(rc!!);val r=gate.finishRead(rc,p);assertNotNull(r)
        val c=gate.requestPurpose(o,r,intent());assertNotNull(c)
        assertNull(gate.finishPurpose(c!!,p))
        assertNull(gate.finishPurpose(c,proof(c)))
    }
    @Test fun purposeReadCannotBeIssuedAsWriteTicket() {
        val o=owner();val r=read(o)
        assertNull(gate.requestPurpose(o,r,intent(Purpose.READ)))
    }
    @Test fun purposeTicketExpiryAt120SecondsConsumesOneTimeOpportunity() {
        val o=owner();val r=read(o);val i=intent();val t=ticket(o,r,i)
        assertEquals(clock.now+120_000,t.deadline)
        clock.advance(119_999);assertTrue(gate.canRead(o,r))
        assertNotNull(gate.commitSyntheticChange(o,t,i))
        assertNull(gate.commitSyntheticChange(o,t,i))
        val second=intent(op="fixture-op-2",version=1);val t2=ticket(o,r,second)
        clock.advance(120_000)
        assertTrue(gate.canRead(o,r));assertNull(gate.commitSyntheticChange(o,t2,second))
        assertEquals(1,gate.fixtureOperations(o.scope))
    }
    @Test fun ticketAndPurposeChallengeCannotOutliveFixedReadGrant() {
        val o=owner();val r=read(o);clock.advance(295_000)
        val c=gate.requestPurpose(o,r,intent());assertNotNull(c);assertEquals(r.deadline,c!!.deadline)
        val t=gate.finishPurpose(c,proof(c));assertNotNull(t);assertEquals(r.deadline,t!!.deadline)
        clock.advance(5_000);assertNull(gate.commitSyntheticChange(o,t,intent()))
        assertEquals(0,gate.fixtureOperations(o.scope))
    }
    @Test fun pendingTicketReplacementOnlyNewExactTicketMayAct() {
        val o=owner();val r=read(o);val old=ticket(o,r,intent())
        val i=intent(op="fixture-second");val new=ticket(o,r,i)
        assertNull(gate.commitSyntheticChange(o,old,intent()))
        assertNotNull(gate.commitSyntheticChange(o,new,i))
    }
    @Test fun invalidDigestConsumesEvenWhenOperationAndVersionMatch() {
        val o=owner();val r=read(o);val i=intent();val t=ticket(o,r,i)
        assertNull(gate.commitSyntheticChange(o,t,i.copy(digest="fixture-other")))
        assertNull(gate.commitSyntheticChange(o,t,i))
        assertEquals(0,gate.fixtureOperations(o.scope))
    }
    @Test fun invalidOperationConsumesTicketEvenWhenDigestMatches() {
        val o=owner();val r=read(o);val i=intent();val t=ticket(o,r,i)
        assertNull(gate.commitSyntheticChange(o,t,i.copy(operation="fixture-other")))
        assertNull(gate.commitSyntheticChange(o,t,i))
        assertEquals(0,gate.fixtureOperations(o.scope))
    }
    @Test fun summaryTicketNeverWritesOrAdmitsArchiveOrDelete() {
        val o=owner();val r=read(o);val i=intent(Purpose.SUMMARY);val t=ticket(o,r,i)
        assertFalse(gate.consumeReadPurpose(o,t,i.copy(purpose=Purpose.DELETE)))
        assertFalse(gate.consumeReadPurpose(o,t,i));assertEquals(0,gate.fixtureOperations(o.scope))
        val fresh=ticket(o,r,i);assertTrue(gate.consumeReadPurpose(o,fresh,i))
        assertFalse(gate.consumeReadPurpose(o,fresh,i))
        val del=intent(Purpose.DELETE,op="fixture-delete");val td=ticket(o,r,del)
        assertFalse(gate.consumeReadPurpose(o,td,del));assertNull(gate.commitSyntheticChange(o,td,del))
    }
    @Test fun forgedTicketCopyCannotConsumeActualTicket() {
        val o=owner();val r=read(o);val i=intent();val t=ticket(o,r,i)
        val fake=PurposeTicket(t.owner,t.grant,t.intent,t.deadline,t.generation)
        assertNull(gate.commitSyntheticChange(o,fake,i))
        assertNotNull(gate.commitSyntheticChange(o,t,i))
    }
    @Test fun staleBookVersionRejectedBeforeTicketAndNotSilentlyRewritten() {
        val o=owner();val r=read(o);val i=intent();assertNotNull(gate.commitSyntheticChange(o,ticket(o,r,i),i))
        assertNull(gate.requestPurpose(o,r,intent(op="new-but-stale",version=0)))
        assertEquals(1,gate.fixtureOperations(o.scope))
    }
    @Test fun operationReuseWithSameOrDifferentDigestDoesNotWriteTwice() {
        val o=owner();val r=read(o);val i=intent();assertNotNull(gate.commitSyntheticChange(o,ticket(o,r,i),i))
        for(d in listOf(i.digest,"fixture-other")){
            val retry=i.copy(digest=d,expectedVersion=1)
            val c=gate.requestPurpose(o,r,retry)
            if(c!=null) {
                val t=gate.finishPurpose(c,proof(c))
                if(t!=null)assertNull(gate.commitSyntheticChange(o,t,retry))
            }
        }
        assertEquals(1,gate.fixtureOperations(o.scope))
    }
    @Test fun syntheticFailureBeforeMetadataCommitConsumesTicketAndWritesNothing() {
        val o=owner();val r=read(o);val i=intent();val t=ticket(o,r,i)
        assertNull(gate.commitSyntheticChange(o,t,i,failBeforeCommit=true))
        assertNull(gate.commitSyntheticChange(o,t,i));assertEquals(0,gate.fixtureOperations(o.scope))
        assertNotNull(gate.commitSyntheticChange(o,ticket(o,r,i),i))
    }
    @Test fun privateRevocationBeforeCommitPreventsMetadataWrite() {
        val o=owner();val r=read(o);val i=intent();val t=ticket(o,r,i)
        gate.revokePrivate(o);assertNull(gate.commitSyntheticChange(o,t,i))
        assertEquals(0,gate.fixtureOperations(o.scope))
    }
    @Test fun legitimateMetadataCommitBeforeRevocationStaysButDeliveryDenied() {
        val o=owner();val r=read(o);val i=intent();val result=gate.commitSyntheticChange(o,ticket(o,r,i),i)
        assertNotNull(result);assertTrue(gate.deliver(o,r,result!!))
        gate.revokePrivate(o)
        assertEquals(1,gate.fixtureOperations(o.scope));assertFalse(gate.deliver(o,r,result))
        val fresh=read(o);assertFalse("old result cannot attach to fresh grant",gate.deliver(o,fresh,result))
    }
    @Test fun reentrantFixtureSignalBeforeCommitIsRevalidated() {
        val o=owner();val r=read(o);val i=intent();val t=ticket(o,r,i)
        assertNull(gate.commitSyntheticChange(o,t,i,checkpoint={gate.routeOrPoseChanged()}))
        assertEquals(0,gate.fixtureOperations(o.scope))
    }
    @Test fun concurrentCommitAndPrivateRevocationHaveOrderedMetadataAndNoStaleDelivery() {
        val o=owner();val r=read(o);val i=intent();val t=ticket(o,r,i)
        val entered=CountDownLatch(1);val attempted=CountDownLatch(1)
        val revoker=thread {
            if(entered.await(4,TimeUnit.SECONDS)){
                attempted.countDown();gate.revokePrivate(o)
            }
        }
        try {
            val result=gate.commitSyntheticChange(o,t,i,checkpoint={
                entered.countDown();check(attempted.await(4,TimeUnit.SECONDS))
            })
            assertNotNull(result);revoker.join(5000);assertFalse(revoker.isAlive)
            assertEquals(1,gate.fixtureOperations(o.scope))
            assertFalse(gate.deliver(o,r,result!!))
        } finally {entered.countDown();revoker.join(5000)}
    }
    @Test fun processReplacementDoesNotRestoreAnyLiveAuthority() {
        val o=owner();val r=read(o);val i=intent();val t=ticket(o,r,i)
        val fresh=GateFixture(clock);val n=fresh.open(o.scope);assertNotNull(n)
        assertFalse(fresh.canRead(n!!,r));assertNull(fresh.commitSyntheticChange(n,t,i))
        assertNull(fresh.beginRead(o))
    }
    @Test fun exactRecoveryAdmissionIsOnlyLineageDecisionAndClearsLivePrivateAuthority() {
        val o=owner();val r=read(o);val p=validPlan(o);val i=intent(Purpose.RESTORE,hash=p.manifestDigest,plan=p)
        val t=ticket(o,r,i);val decision=gate.admitRestore(o,t,i,p)
        assertNotNull(decision);assertEquals(p.originSpace,decision!!.originSpace)
        assertEquals(o.scope.space,decision.targetSpace);assertEquals(o.scope.container,decision.targetContainer)
        assertFalse(decision.restoredLiveGrant);assertFalse(decision.restoredKeyMaterial)
        assertFalse(gate.canRead(o,r));assertTrue(gate.parentLive(o))
        assertNull(gate.admitRestore(o,t,i,p));assertEquals(0,gate.fixtureOperations(o.scope))
    }
    @Test fun recoveryRejectsUnverifiedOrWrongFormatOrOldIdentityOrSecretsOrNonemptyTarget() {
        val baseOwner=owner()
        val good=validPlan(baseOwner)
        val bad=listOf(good.copy(verifiedFixture=false),good.copy(archiveFormat="ordinary-HDMB"),
            good.copy(sourceContainer=baseOwner.scope.container),good.copy(targetContainer="other"),
            good.copy(targetSpace="other"),good.copy(targetIsEmpty=false),
            good.copy(containsActiveGrant=true),good.copy(containsKeyMaterial=true))
        for((idx,p) in bad.withIndex()){
            val o=owner();val r=read(o);val i=intent(Purpose.RESTORE,op="fixture-restore-$idx",hash=p.manifestDigest,plan=p)
            val c=gate.requestPurpose(o,r,i)
            if(c!=null){val t=gate.finishPurpose(c,proof(c));if(t!=null)assertNull(gate.admitRestore(o,t,i,p))}
            assertEquals(0,gate.fixtureOperations(o.scope))
        }
    }
    @Test fun recoveryPlanReplacementOrWrongPurposeConsumesTicketWithoutAdmission() {
        val o=owner();val r=read(o);val p=validPlan(o);val i=intent(Purpose.RESTORE,hash=p.manifestDigest,plan=p)
        val t=ticket(o,r,i)
        assertNull(gate.admitRestore(o,t,i,p.copy(originSpace="changed")))
        assertNull(gate.admitRestore(o,t,i,p))
        val readIntent=intent(Purpose.SUMMARY);val summary=ticket(o,r,readIntent)
        assertNull(gate.admitRestore(o,summary,readIntent,p))
        assertFalse(gate.consumeReadPurpose(o,summary,readIntent))
    }
    @Test fun acceptedFrozenX1PayloadAndItsVersionAreNotPrivateCredentials() {
        val schema=File(System.getProperty("synthetic.b2.schema"))
        val validator=Candidate(schema,LocalDate.parse("2024-03-01"))
        val raw="""{"section":1,"details":{},"date":"2024-02-29","count":1,"protection":"notRecorded","consent":"unknown","discomfort":"no","testState":"notTested","durationMinutes":0}"""
        assertNotNull(validator.validate(raw.toByteArray(),"new","b2-desktop-event-v15/1"))
        assertNull(validator.validate(raw.replace("Minutes\":0","Minutes\":-0").toByteArray(),"new","b2-desktop-event-v15/1"))
        val o=owner();val c=gate.beginRead(o);assertNotNull(c)
        assertNull(gate.finishRead(c!!,proof(c,ProofKind.X1_VALID_PAYLOAD_ONLY)))
        assertFalse(gate.canRead(o,null))
        val fresh=read(o);assertTrue(gate.canRead(o,fresh))
    }

    @Test fun recoveryRequiresActualSyntheticLedgerEmptyEvenIfFixtureClaimsEmpty() {
        val o=owner();val r=read(o);val write=intent()
        assertNotNull(gate.commitSyntheticChange(o,ticket(o,r,write),write))
        val plan=validPlan(o);assertTrue(plan.targetIsEmpty)
        val restore=intent(Purpose.RESTORE,op="fixture-restore-after-write",hash=plan.manifestDigest,version=1,plan=plan)
        val t=ticket(o,r,restore)
        assertNull(gate.admitRestore(o,t,restore,plan))
        assertEquals(1,gate.fixtureOperations(o.scope))
    }
    @Test fun forgedMetadataReceiptWithAllSameFieldsCannotBeDelivered() {
        val o=owner();val r=read(o);val i=intent()
        val receipt=gate.commitSyntheticChange(o,ticket(o,r,i),i)
        assertNotNull(receipt);assertTrue(gate.deliver(o,r,receipt!!))
        val fake=MetadataReceipt(receipt.owner,receipt.grant,receipt.generation,receipt.intent,receipt.version)
        assertNotSame(receipt,fake);assertFalse(gate.deliver(o,r,fake))
        assertTrue(gate.deliver(o,r,receipt))
    }
    @Test fun recoveryManifestDigestMustMatchApprovedIntentEvenIfAllOtherFieldsAgree() {
        val o=owner();val r=read(o);val plan=validPlan(o)
        val claimed=intent(Purpose.RESTORE,hash="wrong-fixture-digest",plan=plan)
        val t=ticket(o,r,claimed)
        assertNull(gate.admitRestore(o,t,claimed,plan))
        assertNull(gate.admitRestore(o,t,claimed,plan))
        assertTrue(gate.canRead(o,r))
    }

}
