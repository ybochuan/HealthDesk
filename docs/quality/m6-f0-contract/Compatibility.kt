package f0
import java.time.*
/** Test-only compatibility, not an OD1 envelope, runtime grant, or repository.
 * Future callers must use actual native validated evidence and independently inspected scope.
 */
object Compatibility {
 private const val MAX_SOURCE_VERSION=9_007_199_254_740_991L
 private val dayShape=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}")
 private val minuteShape=Regex("[0-9]{2}:[0-9]{2}")
 private val decimal=Regex("[0-9]{1,12}(\\.[0-9]{1,6})?")
 private val minutes=Regex("[0-9]{1,4}")
 fun wallValid(kind:String,date:String,time:String,value:String?,cutoff:String):Boolean{
   if(kind !in setOf("quantity","duration","state","event")||!dayShape.matches(date)||date.startsWith("0000")||!minuteShape.matches(time))return false
   return runCatching {
     val start=LocalDate.parse(date).atTime(LocalTime.parse(time))
     val limit=LocalDateTime.parse(cutoff)
     var duration=0L
     if(value!=null){
       if(value.isBlank()||value.codePointCount(0,value.length)>100||value.any{it.isISOControl()})return false
       when(kind){
         "quantity" -> if(!decimal.matches(value))return false
         "duration" -> {if(!minutes.matches(value))return false;duration=value.toLong();if(duration>1440)return false}
       }
     }
     start.plusMinutes(duration)<=limit
   }.getOrDefault(false)
 }
 fun admission(source:Boolean,target:Boolean,scope:Boolean,known:Boolean,wall:Boolean,raw:String):String{
   if(!source||!scope)return "DENIED"
   val status=if(!target||!wall&&!known)"REVIEW" else if(wall)"WALL_LOCAL" else "ELIGIBLE"
   return "$status|$raw"
 }
 fun targetCas(target:String,source:Long,approved:Long,reviewed:Int,actual:Int,record:Int,journal:Int,parent:String,current:String):String{
   if(target !in setOf("ANDROID","DESKTOP")||source !in 1L..MAX_SOURCE_VERSION||approved !in 1L..MAX_SOURCE_VERSION||
      listOf(reviewed,actual,record,journal).any{it<0}||target=="ANDROID"&&record>journal)return "DENIED"
   if(source!=approved||reviewed!=actual||parent!=current||target=="ANDROID"&&record>0&&parent=="_")return "REVIEW"
   // Never use the source version as the target's CAS.
   val expected=if(target=="ANDROID") journal else record
   val mappedParent=if(target=="ANDROID")current else "_"
   return "ELIGIBLE:$source:$expected:$mappedParent"
 }
 fun planCapacity(old:Int,new:Int):String{
   if(old<0||new<0)return "DENIED"
   val total=try{Math.addExact(old,new)}catch(_:ArithmeticException){return "DENIED"}
   // Includes disabled definitions; no mutation/truncation and no auto-re-enable.
   val status=if(total>100)"REVIEW" else "ELIGIBLE"
   return "$status:$old:$total"
 }
}
