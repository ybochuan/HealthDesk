package f0
object Compatibility {
 fun wallValid(kind:String,date:String,time:String,value:String?,cutoff:String):Boolean=false
 fun admission(source:Boolean,target:Boolean,scope:Boolean,known:Boolean,wall:Boolean,raw:String)="DENIED"
 fun targetCas(target:String,source:Long,approved:Long,reviewed:Int,actual:Int,record:Int,journal:Int,parent:String,current:String)="DENIED"
 fun planCapacity(old:Int,new:Int)="DENIED"
}
