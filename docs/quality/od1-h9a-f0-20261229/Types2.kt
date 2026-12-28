package od1fixture

enum class Domain { OBSERVATION, SESSION }
sealed interface Source {
    data class Manual(val replica:String,val originalId:String):Source
    data class Provider(val provider:String,val region:String,val issuer:String,val instance:String,val originalId:String):Source
    data class File(val rawByteId:String,val locator:String):Source
}
data class OriginKey(val subject:String,val domain:Domain,val source:Source)
data class OperationKey(val subject:String,val domain:Domain,val authorReplica:String,val operationId:String)
data class Scope(val target:String,val subject:String)
data class BatchIdentity(val protocol:String,val direction:String,val scope:Scope,val binding:String,val generation:Int,val sourceInstance:String,val batchId:String)
data class RawProof(val version:Int,val token:String)
data class FactProof(val version:Int,val token:String)
data class GroupProof(val version:Int,val token:String)
data class BatchProof(val version:Int,val token:String)
enum class Action { ADD, EDIT }
data class Revision(val origin:OriginKey,val revision:String,val parent:String?,val action:Action,val sourceVersion:Int,val raw:RawProof,val fact:FactProof)
data class Group(val key:OperationKey,val proof:GroupProof,val members:List<Revision>)
data class Batch(val identity:BatchIdentity,val sequence:Int,val domainVersion:Int,val canonicalVersion:Int,val mappingVersion:Int,val proof:BatchProof,val group:Group)
data class Permit(val current:Boolean,val identity:BatchIdentity,val partition:String,val expected:Batch)
data class ReadProof(val current:Boolean,val scope:Scope,val originalBinding:String,val originalGeneration:Int)
