package od1fixture

// Pure in-memory oracle. No persistence, real grants, wire, or production receipt.
private enum class Phase { STAGED, REJECTED, COMMITTED }
private data class Stream(val protocol:String,val direction:String,val scope:Scope,val binding:String,val generation:Int,val instance:String)
private fun BatchIdentity.stream()=Stream(protocol,direction,scope,binding,generation,sourceInstance)
private data class ScopedOperation(val scope:Scope,val key:OperationKey)
private data class ScopedOrigin(val scope:Scope,val key:OriginKey)
private data class RevisionKey(val origin:ScopedOrigin,val revision:String)
private data class PermitKey(val scope:Scope,val partition:String)
private data class SyntheticProof(val identity:BatchIdentity,val wire:BatchProof,val operation:OperationKey,val group:GroupProof,val members:Set<Revision>)
private data class Record(val batch:Batch,val permit:PermitKey,var phase:Phase=Phase.STAGED,var receipt:SyntheticProof?=null,var historyConfirmed:Boolean=false)

class Ledger {
    private val records=mutableMapOf<BatchIdentity,Record>()
    private val operations=mutableMapOf<ScopedOperation,BatchIdentity>()
    private val reserved=mutableMapOf<PermitKey,BatchIdentity>()
    private val consumed=mutableSetOf<PermitKey>()
    private var heads=mutableMapOf<ScopedOrigin,Revision>()
    private var revisions=mutableMapOf<RevisionKey,Revision>()

    private fun authorized(b:Batch,p:Permit)=p.current && p.identity==b.identity && p.expected==b
    private fun authorized(b:Batch,p:ReadProof)=p.current && p.scope==b.identity.scope &&
        p.originalBinding==b.identity.binding && p.originalGeneration==b.identity.generation
    private fun supported(b:Batch)=b.identity.protocol=="OD1" && b.identity.direction=="upload" &&
        b.domainVersion==1 && b.canonicalVersion==1 && b.mappingVersion==1 && b.proof.version==1 &&
        b.group.proof.version==1 && b.group.members.all { it.raw.version==1 && it.fact.version==1 }
    private fun validGroup(b:Batch)=b.sequence>0 && b.group.members.size in 1..100 &&
        b.group.key.subject==b.identity.scope.subject &&
        b.group.members.all { it.origin.subject==b.group.key.subject && it.origin.domain==b.group.key.domain && it.sourceVersion>0 } &&
        b.group.members.map { it.origin to it.revision }.toSet().size==b.group.members.size
    private fun sameGroup(a:Group,b:Group)=a.key==b.key && a.proof==b.proof &&
        a.members.size==b.members.size && a.members.toSet()==b.members.toSet()
    private fun sameBatch(a:Batch,b:Batch)=a==b // in this exact-fixture model ordering and every version are immutable
    private fun op(b:Batch)=ScopedOperation(b.identity.scope,b.group.key)
    private fun pk(b:Batch,p:Permit)=PermitKey(b.identity.scope,p.partition)
    private fun exact(b:Batch):Record?=records[b.identity]?.takeIf{sameBatch(it.batch,b)}
    private fun syntheticReceipt(r:Record)=SyntheticProof(r.batch.identity,r.batch.proof,r.batch.group.key,
        r.batch.group.proof,r.batch.group.members.toSet())

    fun stage(b:Batch,p:Permit):String {
        if(!authorized(b,p)) return "DENIED" // first; no lookup or disclosure of prior state
        records[b.identity]?.let {
            if(!sameBatch(it.batch,b)) return "BATCH_CONFLICT"
            return if(it.phase==Phase.STAGED) "ALREADY_STAGED" else "ALREADY_TERMINAL"
        }
        if(!supported(b)) return "UNSUPPORTED"
        if(!validGroup(b)) return "INVALID_GROUP"
        operations[op(b)]?.let { key ->
            val old=records.getValue(key)
            if(!sameGroup(old.batch.group,b.group) || old.batch.domainVersion!=b.domainVersion ||
                old.batch.canonicalVersion!=b.canonicalVersion || old.batch.mappingVersion!=b.mappingVersion) return "OP_CONFLICT"
            return when {
                old.phase==Phase.REJECTED -> "TERMINAL_OPERATION"
                old.phase==Phase.COMMITTED && old.historyConfirmed -> "OP_REPLAY"
                else -> "RECONCILE_ORIGINAL"
            }
        }
        // A different operation name/authorization must not repackage an exact unresolved source revision.
        val wanted=b.group.members.map { it.origin to it.revision }.toSet()
        if(records.values.any { prior ->
            prior.batch.identity.scope==b.identity.scope &&
            (prior.phase==Phase.STAGED || prior.phase==Phase.COMMITTED && !prior.historyConfirmed) &&
            prior.batch.group.members.any { (it.origin to it.revision) in wanted }
        }) return "RECONCILE_ORIGINAL"
        val permit=pk(b,p)
        if(permit in consumed) return "PERMIT_CONSUMED"
        if(permit in reserved) return "PERMIT_RESERVED"
        if(records.values.any{it.batch.identity.stream()==b.identity.stream() && it.batch.sequence==b.sequence}) return "SEQUENCE_CONFLICT"
        // Isolate from caller mutation of List; never store references to mutable input collections.
        val frozen=b.copy(group=b.group.copy(members=b.group.members.toList()))
        records[frozen.identity]=Record(frozen,permit)
        operations[op(frozen)]=frozen.identity
        reserved[permit]=frozen.identity
        return "STAGED"
    }

    fun settle(b:Batch,p:Permit,commit:Boolean,failSecond:Boolean):String {
        if(!authorized(b,p)) return "DENIED"
        val r=exact(b) ?: return "NOT_PROVEN"
        if(r.permit!=pk(b,p)) return "DENIED"
        if(r.phase!=Phase.STAGED) return "ALREADY_TERMINAL"
        if(!commit){r.phase=Phase.REJECTED;return "SIM_REJECTED"}
        if(r.permit in consumed) return "PERMIT_CONSUMED"
        // Copy-on-write candidate only. Source versions and target CAS are not interchangeable.
        val newHeads=heads.toMutableMap()
        val newRevisions=revisions.toMutableMap()
        for((index,rev) in r.batch.group.members.withIndex()){
            val origin=ScopedOrigin(r.batch.identity.scope,rev.origin)
            val key=RevisionKey(origin,rev.revision)
            newRevisions[key]?.let{return if(it==rev) "FACT_REPLAY" else "FACT_CONFLICT"}
            val head=newHeads[origin]
            if(head==null && (rev.action!=Action.ADD || rev.parent!=null)) return "MISSING_PARENT"
            if(head!=null && (rev.action!=Action.EDIT || rev.parent!=head.revision || rev.sourceVersion<=head.sourceVersion)) return "FACT_CONFLICT"
            newRevisions[key]=rev
            newHeads[origin]=rev
            if(failSecond && index==1) return "ROLLED_BACK"
        }
        // One synthetic in-memory publication; no durability, transactional DB, signatures or live ACK asserted.
        heads=newHeads;revisions=newRevisions;consumed.add(r.permit)
        r.receipt=syntheticReceipt(r);r.phase=Phase.COMMITTED
        return "SIM_COMMITTED"
    }

    fun lookup(b:Batch,p:ReadProof,reconcile:Boolean):String {
        if(!authorized(b,p)) return "DENIED"
        val r=exact(b) ?: return "NOT_PROVEN"
        if(r.phase!=Phase.COMMITTED || r.receipt!=syntheticReceipt(r)) return "NOT_PROVEN"
        if(reconcile) r.historyConfirmed=true
        return "HISTORICAL_PROOF"
    }

    fun history(b:Batch,p:ReadProof):String {
        if(!authorized(b,p)) return "DENIED"
        return if(exact(b)?.historyConfirmed==true) "CONFIRMED_HISTORY" else "UNRESOLVED"
    }

    fun water(b:Batch,p:ReadProof):String {
        if(!authorized(b,p)) return "DENIED"
        val stream=records.values.filter{it.batch.identity.stream()==b.identity.stream()}.associateBy{it.batch.sequence}
        var staged=0;while(stream.containsKey(staged+1)) staged++
        var processed=0;while(stream[processed+1]?.let{it.phase!=Phase.STAGED}==true) processed++
        val applied=stream.filterValues{it.phase==Phase.COMMITTED}.keys.sorted().joinToString("+").ifEmpty{"-"}
        return "$staged,$processed,$applied"
    }

    // Global counts are test introspection only; not part of the proposed user-visible or wire API.
    fun stats()="${heads.size},${revisions.size},${records.values.count{it.receipt!=null}},${consumed.size}"
}
