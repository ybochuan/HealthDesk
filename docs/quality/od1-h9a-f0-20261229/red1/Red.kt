package od1fixture
@Suppress("UNUSED_PARAMETER")
class Ledger {
    fun stage(b:Batch,p:Permit)="UNIMPLEMENTED"
    fun settle(b:Batch,p:Permit,commit:Boolean,failSecond:Boolean)="UNIMPLEMENTED"
    fun lookup(b:Batch,p:ReadProof,reconcile:Boolean)="NOT_PROVEN"
    fun history(b:Batch,p:ReadProof)="UNRESOLVED"
    fun water(b:Batch,p:ReadProof)="0,0,-"
    fun stats()="0,0,0,0"
}
