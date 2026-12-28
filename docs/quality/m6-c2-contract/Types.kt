package c2
import java.time.LocalDateTime
data class Row(val kind:String,val date:String,val time:String,val teeth:List<Int>,val seconds:Int?,
 val product:String,val detail:String,val note:String,val lot:String?,val visit:String?,val plan:String?)
data class Subject(val account:String,val member:String)
data class Lease(val subject:Subject,val epoch:Long,val active:Boolean=true)
data class Event(val owner:Subject,val id:String,val operation:String,val action:String,val sourceRevisionBefore:Int,val row:Row?)
data class Head(val id:String,val row:Row,val revisions:Int,val voided:Boolean)
data class Stats(val brushes:Int,val floss:Int,val timed:Int,val seconds:Long,val days:List<Int?>) {
 fun signature()=listOf(brushes,floss,timed,seconds).joinToString(",")+","+days.joinToString(","){it?.toString()?:"_"}
}
enum class Gate { READY_CANDIDATE, DENIED_SCOPE, NATIVE_LINK_REQUIRED, INVALID_FIELDS }
// A stopped draft is still not a committed event. No storage or sync entry point.
data class TimerDraft(val lease:Lease,val startMs:Long?,val seconds:Int?)
