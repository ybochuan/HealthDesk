package healthdesk.b2.x2.synthetic

import org.healthdesk.contract.CredentialWindow
import org.healthdesk.contract.LeaseArbiter

// TEST-ONLY: no actual identity, password, crypto, data, authorization or product registry.
enum class Role { SELF_PROVEN_IN_FIXTURE, DELEGATE, UNKNOWN }
enum class Module { B2, OTHER }
enum class Purpose { READ, WRITE, SUMMARY, RESTORE, ARCHIVE, DELETE, DISABLE, CHANGE_CREDENTIAL }
enum class ProofKind { PRIVATE_FIXTURE_VERIFIED, ORDINARY_FIXTURE_ONLY, OTHER_PRIVATE_FIXTURE, X1_VALID_PAYLOAD_ONLY }
data class FixtureScope(val slot:String,val space:String,val container:String,val role:Role,val module:Module)
data class DeviceSignals(val window:CredentialWindow=CredentialWindow(true,true,true,true),
                         val interactive:Boolean=true,val secure:Boolean=true,val locked:Boolean=false) {
    val eligible:Boolean get()=window.eligible&&interactive&&secure&&!locked
}
class OwnerRef internal constructor(val scope:FixtureScope,val lease:LeaseArbiter.Request<String>)
class ReadGrant internal constructor(val owner:OwnerRef,val generation:Long,val deadline:Long)
data class RestorePlan(val archiveFormat:String,val originSpace:String,val sourceContainer:String,
                       val targetSpace:String,val targetContainer:String,val manifestDigest:String,
                       val verifiedFixture:Boolean,val targetIsEmpty:Boolean,
                       val containsActiveGrant:Boolean,val containsKeyMaterial:Boolean)
data class Intent(val purpose:Purpose,val operation:String,val digest:String,val expectedVersion:Long,
                  val restorePlan:RestorePlan?=null)
class Challenge internal constructor(val owner:OwnerRef,val generation:Long,val deadline:Long,
                                   val grant:ReadGrant?,val intent:Intent?)
class FixtureProof internal constructor(val challenge:Challenge,val owner:OwnerRef,val kind:ProofKind)
class PurposeTicket internal constructor(val owner:OwnerRef,val grant:ReadGrant,val intent:Intent,
                                        val deadline:Long,val generation:Long)
class MetadataReceipt internal constructor(val owner:OwnerRef,val grant:ReadGrant,val generation:Long,
                                           val intent:Intent,val version:Long)
data class RecoveryDecision(val originSpace:String,val targetSpace:String,val targetContainer:String,
                            val restoredLiveGrant:Boolean=false,val restoredKeyMaterial:Boolean=false)

/**
 * Standalone synthetic contract. The ordinary lease/window are the exact
 * current pure product primitives; open/proof/device signals are artificial
 * fixtures, never native authentication. Metadata operations are in-memory
 * counters only. There are no health values, files, keys, passwords, SQL,
 * provider calls, export or transport functions.
 *
 * Lock order for this model: this monitor -> actual LeaseArbiter. No external
 * I/O in this monitor. The checkpoint argument is a SYNTHETIC test hook only;
 * future native composition must prove its own actual owner/revocation and
 * commit/delivery ordering (this synthetic ordering is not that proof).
 */
class GateFixture(private val clock:()->Long) {
    private val parent=LeaseArbiter<String>(clock)
    private var current:OwnerRef?=null
    private var signals=DeviceSignals()
    private var lastClock=0L
    private var generation=0L
    private var pendingChallenge:Challenge?=null
    private var activeRead:ReadGrant?=null
    private var activeTicket:PurposeTicket?=null
    private data class ScopeKey(val space:String,val container:String)
    private val ledger=mutableMapOf<ScopeKey,LinkedHashMap<String,MetadataReceipt>>()
    private fun key(s:FixtureScope)=ScopeKey(s.space,s.container)
    private fun rowVersion(owner:OwnerRef)=ledger[key(owner.scope)]?.size?.toLong()?:0L

    private fun clearPrivate(){
        generation=Math.incrementExact(generation)
        pendingChallenge=null;activeRead=null;activeTicket=null
    }
    private fun clearParent(){
        current?.let { parent.revoke(it.lease) }
        current=null
        clearPrivate()
    }
    private fun monotonic(): Long? {
        val now=clock()
        if(now<0 || now<lastClock) {
            clearParent()
            return null
        }
        lastClock=now
        return now
    }
    private fun expiry(now:Long,ttl:Long):Long?=try { Math.addExact(now,ttl) }
        catch (_: ArithmeticException) { clearPrivate();null }

    /** A simulated successful parent-only authentication. Never a real PIN,
     * account proof, owner proof or private credential. */
    @Synchronized fun open(scope:FixtureScope):OwnerRef? {
        clearParent()
        if(!signals.eligible || scope.slot.isBlank() || scope.space.isBlank() || scope.container.isBlank())return null
        if(monotonic()==null)return null
        return try {
            val request=parent.begin(scope.slot,false)
            if(!parent.approve(request)||!parent.deliver(request)){
                parent.revoke(request);null
            }else OwnerRef(scope,request).also { current=it }
        } catch (_: ArithmeticException) {
            clearParent();null
        } catch (_: IllegalStateException) {
            clearParent();null
        }
    }

    @Synchronized fun parentLive(owner:OwnerRef):Boolean {
        // Stale requests cannot close or alter a newer legitimate owner.
        if(current !== owner)return false
        if(monotonic()==null)return false
        if(!signals.eligible || !parent.active(owner.lease)){
            clearParent();return false
        }
        return true
    }

    @Synchronized fun touchParent(owner:OwnerRef):Boolean {
        if(!parentLive(owner))return false
        return try { parent.touch(owner.lease) }
        catch (_: ArithmeticException) { clearParent();false }
    }

    @Synchronized fun setSignals(s:DeviceSignals){
        signals=s
        if(!s.eligible)clearParent()
    }

    @Synchronized fun routeOrPoseChanged(){ clearPrivate() }

    @Synchronized fun revokePrivate(owner:OwnerRef):Boolean {
        if(current !== owner)return false
        clearPrivate()
        return true
    }

    private fun isPrivateOwner(o:OwnerRef)=
        parentLive(o) && o.scope.role==Role.SELF_PROVEN_IN_FIXTURE && o.scope.module==Module.B2

    @Synchronized fun beginRead(owner:OwnerRef):Challenge? {
        if(!isPrivateOwner(owner))return null
        clearPrivate()
        val now=monotonic()?:return null
        val end=expiry(now,90_000)?:return null  // fixture-only challenge deadline
        return Challenge(owner,generation,end,null,null).also{pendingChallenge=it}
    }

    private fun checkProof(c:Challenge,p:FixtureProof):Long? {
        if(c.owner !== p.owner || c !== p.challenge || c.generation!=generation ||
            p.kind!=ProofKind.PRIVATE_FIXTURE_VERIFIED || !isPrivateOwner(c.owner))return null
        val now=monotonic()?:return null
        return now.takeIf{it<c.deadline}
    }

    @Synchronized fun finishRead(challenge:Challenge,proof:FixtureProof):ReadGrant? {
        if(pendingChallenge !== challenge)return null
        pendingChallenge=null  // exact challenge consumed even on a wrong proof
        if(challenge.grant!=null||challenge.intent!=null)return null
        val now=checkProof(challenge,proof)?:return null
        val end=expiry(now,300_000)?:return null
        return ReadGrant(challenge.owner,generation,end).also{activeRead=it}
    }

    private fun readLive(owner:OwnerRef,grant:ReadGrant?):Boolean {
        if(grant==null || activeRead !== grant || grant.owner !== owner || grant.generation!=generation)return false
        if(!isPrivateOwner(owner))return false
        val now=monotonic()?:return false
        if(now>=grant.deadline){
            // Only the current exact grant can trigger clearance.
            clearPrivate();return false
        }
        return true
    }

    @Synchronized fun canRead(owner:OwnerRef,grant:ReadGrant?)=readLive(owner,grant)

    private fun validIntent(owner:OwnerRef,intent:Intent):Boolean {
        if(intent.purpose==Purpose.READ || intent.operation.isBlank() || intent.digest.isBlank() ||
            intent.expectedVersion!=rowVersion(owner))return false
        if((intent.purpose==Purpose.RESTORE)!=(intent.restorePlan!=null))return false
        if(intent.purpose==Purpose.WRITE && ledger[key(owner.scope)]?.containsKey(intent.operation)==true)return false
        return true
    }

    @Synchronized fun requestPurpose(owner:OwnerRef,grant:ReadGrant?,intent:Intent):Challenge? {
        if(!readLive(owner,grant)||grant==null||!validIntent(owner,intent))return null
        // New request retires old pending challenge and ticket, not the read grant.
        pendingChallenge=null;activeTicket=null
        val now=monotonic()?:return null
        val end=minOf(expiry(now,90_000)?:return null,grant.deadline)
        if(now>=end)return null
        return Challenge(owner,generation,end,grant,intent).also{pendingChallenge=it}
    }

    @Synchronized fun finishPurpose(challenge:Challenge,proof:FixtureProof):PurposeTicket? {
        if(pendingChallenge !== challenge)return null
        pendingChallenge=null
        val grant=challenge.grant?:return null
        val intent=challenge.intent?:return null
        val now=checkProof(challenge,proof)?:return null
        if(!readLive(challenge.owner,grant)||!validIntent(challenge.owner,intent))return null
        val end=minOf(expiry(now,120_000)?:return null,grant.deadline)
        if(now>=end)return null
        return PurposeTicket(challenge.owner,grant,intent,end,generation).also{activeTicket=it}
    }

    /** Exact object consumed before comparing purpose/operation/version/digest.
     * A forged or stale object cannot consume a newer live ticket. */
    private fun take(owner:OwnerRef,t:PurposeTicket,i:Intent):Boolean {
        if(activeTicket !== t)return false
        activeTicket=null
        if(t.owner !== owner || t.generation!=generation || t.intent!=i || !readLive(owner,t.grant))return false
        val now=monotonic()?:return false
        return now<t.deadline && validIntent(owner,i)
    }

    /** Only a synthetic SUMMARY-purpose token consumption, no summary exposure. */
    @Synchronized fun consumeReadPurpose(owner:OwnerRef,ticket:PurposeTicket,intent:Intent):Boolean =
        take(owner,ticket,intent) && intent.purpose==Purpose.SUMMARY

    /** Synthetic metadata-only commit, ordered by actual LeaseArbiter primitive.
     * No real persistence; no claim of native transaction durability. */
    @Synchronized fun commitSyntheticChange(owner:OwnerRef,ticket:PurposeTicket,intent:Intent,
                                            failBeforeCommit:Boolean=false,checkpoint:()->Unit={}):MetadataReceipt? {
        if(!take(owner,ticket,intent)||intent.purpose!=Purpose.WRITE||failBeforeCommit)return null
        return try {
            parent.commit(owner.lease,{signals.eligible&&current===owner}){
                checkpoint() // test hook: no external I/O, never a production callback
                // Re-check independent grant, exact scope and original CAS after hook.
                val now=monotonic()
                if(now==null||now>=ticket.deadline||ticket.generation!=generation||!readLive(owner,ticket.grant)||
                    !validIntent(owner,intent))null
                else {
                    val state=ledger.getOrPut(key(owner.scope)){linkedMapOf()}
                    val receipt=MetadataReceipt(owner,ticket.grant,generation,intent,Math.incrementExact(rowVersion(owner)))
                    state[intent.operation]=receipt
                    receipt
                }
            }
        } catch (_: IllegalStateException) { null }
          catch (_: ArithmeticException) { null }
    }

    @Synchronized fun deliver(owner:OwnerRef,grant:ReadGrant,receipt:MetadataReceipt):Boolean =
        receipt.owner===owner && receipt.grant===grant && receipt.generation==generation &&
            readLive(owner,grant) && ledger[key(owner.scope)]?.get(receipt.intent.operation)===receipt

    /** Test observation only. Never expose such a count in a real ordinary UI,
     * backup, diagnostic or source API. */
    @Synchronized fun fixtureOperations(scope:FixtureScope)=ledger[key(scope)]?.size?:0

    /**
     * Merely validate an artificial recovery lineage shape. It does NOT open a
     * backup, verify crypto, copy facts, write a database, restore credentials,
     * delete anything or enable future authorization.
     */
    @Synchronized fun admitRestore(owner:OwnerRef,ticket:PurposeTicket,intent:Intent,plan:RestorePlan):RecoveryDecision? {
        if(!take(owner,ticket,intent)||intent.purpose!=Purpose.RESTORE||intent.restorePlan!=plan)return null
        if(!plan.verifiedFixture||plan.archiveFormat!="fixture-private-archive/1"||
            plan.originSpace.isBlank()||plan.sourceContainer.isBlank()||plan.manifestDigest!=intent.digest||
            plan.targetSpace!=owner.scope.space||plan.targetContainer!=owner.scope.container||
            plan.originSpace==plan.targetSpace||plan.sourceContainer==plan.targetContainer||
            !plan.targetIsEmpty||rowVersion(owner)!=0L||plan.containsActiveGrant||plan.containsKeyMaterial)return null
        if(!isPrivateOwner(owner)||!readLive(owner,ticket.grant))return null
        val now=monotonic()?:return null
        if(now>=ticket.deadline)return null
        val result=RecoveryDecision(plan.originSpace,plan.targetSpace,plan.targetContainer)
        // Even this simulated admission must leave any old private access dead.
        clearPrivate()
        return result
    }
}
