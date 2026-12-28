package d1a
import c2.Subject
sealed interface Row{val name:String;val note:String}
data class Course(override val name:String,val source:String,val start:String,val end:String?,override val note:String):Row
data class Symptom(val parent:String,override val name:String,val date:String,val time:String,val zone:String?,val offset:Int,val utc:String,val level:String,override val note:String):Row
// Reference claims are an isolated negative-control input, not a wire field or proposed episode schema.
data class Event(val owner:Subject,val id:String,val operation:String,val sourceRevisionBefore:Long,val action:String,val row:Row?,val at:String,val reason:String,val externalClaims:List<String> = emptyList())
data class Head(val id:String,val row:Row,val history:List<Event>,val voided:Boolean){
 val revision:Long get()=history.size.toLong()
}
data class Case(val course:Head,val points:List<Head>)
enum class Gate{READY_CANDIDATE,DENIED_SCOPE,INVALID_FIELDS,TIME_REVIEW,NATIVE_REFERENCE_REQUIRED}
data class EpisodeSummary(val open:Int,val closed:Int,val total:Int,val durations:Map<String,Long?>)
