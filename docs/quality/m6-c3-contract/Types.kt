package c3
import c2.Subject
data class Food(val name:String,val drink:Boolean,val amount:String?,val unit:String)
data class Origin(val id:String,val revision:Long)
data class Timing(val start:String,val end:String?,val day:String,val origin:Origin?,val links:List<String>)
data class Row(val kind:String,val name:String?,val meal:Timing?,val foods:List<Food>,val tags:List<String>,val source:String,val note:String)
data class Event(val owner:Subject,val id:String,val operation:String,val action:String,val sourceRevisionBefore:Long,val row:Row?)
data class Head(val owner:Subject,val id:String,val row:Row,val revisions:Long,val voided:Boolean)
enum class Gate { READY_CANDIDATE,DENIED_SCOPE,INVALID_FIELDS,NATIVE_LINK_REQUIRED }
data class MealStats(val count:Int,val drinks:Int,val days:List<List<String>>,val drinkMeals:Int,val dinnerMeals:Int){
 fun signature()=listOf(count,drinks,days.count{it.isNotEmpty()}).joinToString(",")+"|"+days.joinToString("|"){if(it.isEmpty())"_" else it.joinToString(",")}+"|$drinkMeals,$dinnerMeals"
}
// A read-only projection from independently authorized C4 facts. No water store or generated reading.
data class WaterTemplate(val owner:Subject,val metricId:String,val kind:String,val unit:String,val enabled:Boolean)
data class WaterEntry(val owner:Subject,val id:String,val metricId:String,val date:String,val time:String,val value:String?,val voided:Boolean)
data class WaterDay(val value:String?,val unknown:Int,val originals:List<String>){
 fun signature()=(value?:"_")+":"+unknown+":"+if(originals.isEmpty())"_" else originals.joinToString(",")
}
