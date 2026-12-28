package c3
import c2.Subject
import c2.Lease
import java.time.LocalDate
import java.time.LocalDateTime
import java.math.BigDecimal
private val kinds=setOf("breakfast","lunch","dinner","snack","drink","other")
private val nativeId=Regex("[0-9A-Fa-f]{32}")
private val externalLink=Regex("(symptom|dose|oral):[0-9A-Fa-f]{32}")
private val decimal=Regex("[0-9]{1,12}(\\.[0-9]{1,6})?")
private val wall=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}")
private fun clean(s:String,max:Int):Boolean{
 val cps=s.codePoints().toArray()
 return cps.size<=max&&cps.none{Character.isISOControl(it)||it in 0xD800..0xDFFF}
}
private fun parse(s:String):LocalDateTime?{
 if(!wall.matches(s)||s.startsWith("0000"))return null
 return runCatching{LocalDateTime.parse(s)}.getOrNull()
}
fun validFields(r:Row,cutoff:LocalDateTime):Boolean{
 if(r.kind !in kinds||r.foods.size !in 1..40||r.tags.size>20||!clean(r.source,100)||!clean(r.note,1000))return false
 if(r.foods.any{!clean(it.name,100)||it.name.trim().isEmpty()||!clean(it.unit,20)||
     (if(it.amount==null)it.unit.isNotEmpty() else !decimal.matches(it.amount)||it.unit.trim().isEmpty())})return false
 if(r.tags.any{!clean(it,32)||it.trim().isEmpty()}||r.tags.map{it.trim()}.toSet().size!=r.tags.size)return false
 if(r.meal==null)return r.name!=null&&r.name.trim().isNotEmpty()&&clean(r.name,60)
 if(r.name!=null)return false
 val m=r.meal;val start=parse(m.start)?:return false
 val end=if(m.end==null)start else parse(m.end)?:return false
 val ownerDay=parse(m.day+"T00:00")?:return false
 // Assigned day is user-selected, not recomputed from wall start or end.
 if(end<start||end>cutoff||ownerDay>cutoff)return false
 if(m.links.size>30||m.links.toSet().size!=m.links.size||m.links.any{!externalLink.matches(it)})return false
 // Native full push also requires existing current exact revision of a template at creation.
 return m.origin==null||(nativeId.matches(m.origin.id)&&m.origin.revision>0)
}
private fun authorized(a:Lease,b:Lease,owner:Subject):Boolean=a==b&&a.active&&b.active&&a.epoch>=0&&owner==b.subject&&owner.account.isNotBlank()&&owner.member.isNotBlank()
fun gate(a:Lease,b:Lease,owner:Subject,row:Row,cutoff:LocalDateTime):Gate{
 if(!authorized(a,b,owner))return Gate.DENIED_SCOPE
 if(!validFields(row,cutoff))return Gate.INVALID_FIELDS
 if(row.meal?.links?.isNotEmpty()==true)return Gate.NATIVE_LINK_REQUIRED
 return Gate.READY_CANDIDATE
}
private fun snapshot(row:Row)=row.copy(foods=row.foods.map{it.copy()},tags=row.tags.toList(),meal=row.meal?.let{it.copy(links=it.links.toList())})
fun project(a:Lease,b:Lease,events:List<Event>,cutoff:LocalDateTime):List<Head>?{
 // Read-only synthetic history fold (local source revisions), not a separate native journal or target CAS.
 if(!authorized(a,b,a.subject)||events.any{!authorized(a,b,it.owner)})return null
 val heads=linkedMapOf<String,Head>();val seen=mutableSetOf<String>()
 for(e in events){
  if(!nativeId.matches(e.id)||!nativeId.matches(e.operation)||!seen.add(e.operation))return null
  val old=heads[e.id]
  if(e.sourceRevisionBefore!=(old?.revisions?:0L))return null
  if(e.row!=null&&gate(a,b,e.owner,e.row,cutoff)!=Gate.READY_CANDIDATE)return null
  val row=e.row?.let(::snapshot)
  val next=when(e.action){
   "create"->{
    if(old!=null||row==null)return null
    val origin=row.meal?.origin
    if(origin!=null){
     val t=heads[origin.id]?:return null
     if(t.owner!=e.owner||t.voided||t.row.name==null||t.row.meal!=null||t.revisions!=origin.revision)return null
    }
    Head(e.owner,e.id,row,1,false)
   }
   "edit"->{
    if(old==null||old.voided||row==null||row==old.row||(row.name!=null)!=(old.row.name!=null)||row.meal?.origin!=old.row.meal?.origin)return null
    old.copy(row=row,revisions=old.revisions+1)
   }
   "void"->if(old!=null&&!old.voided&&row==null)old.copy(revisions=old.revisions+1,voided=true)else return null
   "restore"->if(old!=null&&old.voided&&row==null)old.copy(revisions=old.revisions+1,voided=false)else return null
   else->return null
  }
  heads[e.id]=next
 }
 return heads.values.toList()
}
fun useTemplate(a:Lease,b:Lease,h:Head,start:String,cutoff:LocalDateTime):Row?{
 if(!authorized(a,b,h.owner)||h.voided||h.row.meal!=null||h.row.name==null||h.revisions<=0||!nativeId.matches(h.id)||!validFields(h.row,cutoff))return null
 val parsed=parse(start)?:return null
 val row=snapshot(h.row).copy(name=null,meal=Timing(start,null,parsed.toLocalDate().toString(),Origin(h.id,h.revisions),emptyList()))
 return row.takeIf{gate(a,b,h.owner,it,cutoff)==Gate.READY_CANDIDATE}
}
fun statistics(h:List<Head>,end:LocalDate,days:Int):MealStats{
 require(days in 1..366)
 val start=end.minusDays((days-1).toLong())
 val rows=h.filter{!it.voided}.map{it.row}.filter{it.meal?.let{m->val d=LocalDate.parse(m.day);d>=start&&d<=end}==true}
 val times=rows.groupBy{it.meal!!.day}
 return MealStats(rows.size,rows.sumOf{r->r.foods.count{it.drink}},List(days){i->times[start.plusDays(i.toLong()).toString()]?.map{it.meal!!.start.substring(11)}?.sorted()?:emptyList()},
  rows.count{it.kind=="drink"},rows.count{it.kind=="dinner"})
}
// This function has NO meal input. Only already supplied, same-member C4 data can make water view values.
// It cannot create, convert, edit, or save any water fact; stable template binding is an independent fixture proof.
fun waterView(a:Lease,b:Lease,registered:String,t:WaterTemplate,e:List<WaterEntry>,end:LocalDate,days:Int,cutoff:LocalDateTime):List<WaterDay>?{
 if(!authorized(a,b,t.owner)||t.metricId!=registered||!nativeId.matches(registered)||t.kind!="quantity"||t.unit!="mL"||days !in 1..366)return null
 if(e.any{!authorized(a,b,it.owner)}||e.map{it.id}.toSet().size!=e.size)return null
 val selected=e.filter{it.metricId==registered}
 if(selected.any{val dt=parse(it.date+"T"+it.time);dt==null||dt>cutoff||(it.value!=null&&!decimal.matches(it.value))})return null
 val active=if(t.enabled)selected.filter{!it.voided}else emptyList()
 val start=end.minusDays((days-1).toLong());val perDay=active.groupBy{it.date}
 return List(days){i->
  val rows=perDay[start.plusDays(i.toLong()).toString()]?:emptyList()
  val values=rows.mapNotNull{it.value}
  // Derived total is decimal arithmetic only; original input text and unknown count remain separate.
  val total=values.takeIf{it.isNotEmpty()}?.fold(BigDecimal.ZERO){s,v->s.add(BigDecimal(v))}?.stripTrailingZeros()?.toPlainString()
  WaterDay(total,rows.size-values.size,values)
 }
}
