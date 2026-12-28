package d1a
import c2.Subject
import c2.Lease
import java.time.LocalDate
import java.time.Instant
import java.time.OffsetDateTime
import java.time.temporal.ChronoUnit
import org.healthdesk.care.checkFrozenCareMoment

private val nativeId=Regex("[0-9A-Fa-f]{32}")
private val dayShape=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}")
private val minuteShape=Regex("[0-9]{2}:[0-9]{2}")
// Deliberately common exact minute evidence. Preserve the original string, don't trim/truncate/reformat.
private val utcShape=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:00(\\.0{1,9})?Z")
private val levels=setOf("unknown","mild","moderate","severe","gone")
private fun day(s:String):LocalDate?=if(dayShape.matches(s)&&!s.startsWith("0000"))runCatching{LocalDate.parse(s)}.getOrNull()else null
private fun text(s:String,max:Int,control:Boolean):Boolean {
 val cps=s.codePoints().toArray()
 return cps.size<=max&&cps.none{it==0||it in 0xD800..0xDFFF||(control&&Character.isISOControl(it))}
}
private fun general(r:Row)=r.name.trim().isNotEmpty()&&text(r.name,80,true)&&text(r.note,500,false)
private fun symptom(r:Symptom,requireZone:Boolean):Boolean{
 if(!nativeId.matches(r.parent)||r.level !in levels||day(r.date)==null||!minuteShape.matches(r.time)||!utcShape.matches(r.utc)||r.utc.startsWith("0000"))return false
 if(requireZone&&r.zone==null)return false
 return checkFrozenCareMoment(r.date,r.time,r.zone,r.offset,r.utc)
}
fun validFields(r:Row):Boolean{
 if(!general(r))return false
 return when(r){
  is Course->{
   val start=day(r.start)?:return false
   val end=if(r.end==null)null else day(r.end)?:return false
   r.source in setOf("self","visit")&&(end==null||end>=start)
  }
  is Symptom->symptom(r,true)
 }
}
private fun authorized(a:Lease,b:Lease,owner:Subject)=a==b&&a.active&&b.active&&a.epoch>=0&&owner==b.subject&&owner.account.isNotBlank()&&owner.member.isNotBlank()
fun gate(a:Lease,b:Lease,owner:Subject,r:Row,claims:List<String>):Gate{
 if(!authorized(a,b,owner))return Gate.DENIED_SCOPE
 // No episode field holds report/encounter proof. Unknown relation input must not become an ordinary row.
 if(claims.isNotEmpty())return Gate.NATIVE_REFERENCE_REQUIRED
 // Optional unknown phone zone may be a valid source CareMoment, but doesn't satisfy desktop's Moment.
 // This is a status only, not authorization, raw retention or business projection.
 if(r is Symptom&&r.zone==null&&general(r)&&symptom(r,false))return Gate.TIME_REVIEW
 if(!validFields(r))return Gate.INVALID_FIELDS
 return Gate.READY_CANDIDATE
}
private fun parent(r:Row)=if(r is Symptom)r.parent else null
private fun inRange(p:Symptom,c:Course)=p.date>=c.start&&(c.end==null||p.date<=c.end)
fun project(a:Lease,b:Lease,e:List<Event>):List<Head>?{
 // Read-only synthetic projection; no append API, native store, wire or target CAS.
 if(!authorized(a,b,a.subject)||e.any{!authorized(a,b,it.owner)||it.externalClaims.isNotEmpty()})return null
 val heads=linkedMapOf<String,Head>();val operations=mutableSetOf<String>()
 for(event in e){
  if(!nativeId.matches(event.id)||!nativeId.matches(event.operation)||!operations.add(event.operation))return null
  if(runCatching{OffsetDateTime.parse(event.at)}.isFailure||!text(event.reason,200,true)||
      (event.action=="create"&&event.reason.isNotEmpty())||(event.action!="create"&&event.reason.trim().isEmpty()))return null
  val old=heads[event.id];if(event.sourceRevisionBefore!=(old?.revision?:0L))return null
  val next=event.row?:old?.row?:return null
  if(old!=null&&parent(old.row)!=parent(next))return null
  if(gate(a,b,event.owner,next,event.externalClaims)!=Gate.READY_CANDIDATE)return null
  if(next is Symptom){
   val p=heads[next.parent]?:return null
   val c=p.row as? Course ?:return null
   if(p.voided||event.action!="voidResult"&&!inRange(next,c))return null
  }
  val snapshot=event.copy(externalClaims=emptyList())
  val updated=when(event.action){
   "create"->if(old==null&&event.row!=null)Head(event.id,next,listOf(snapshot),false)else return null
   "correct"->if(old!=null&&!old.voided&&event.row!=null&&event.row!=old.row)old.copy(row=next,history=old.history+snapshot)else return null
   "voidResult"->if(old!=null&&!old.voided&&event.row==null)old.copy(history=old.history+snapshot,voided=true)else return null
   "reinstate"->if(old!=null&&old.voided&&event.row==null)old.copy(history=old.history+snapshot,voided=false)else return null
   else->return null
  }
  heads[event.id]=updated
 }
 // Even when parent is voided, active children remain their own historical facts and range invariant.
 for(h in heads.values)if(!h.voided&&h.row is Symptom){
  val c=heads[h.row.parent]?.row as? Course?:return null
  if(!inRange(h.row,c))return null
 }
 return heads.values.toList()
}
fun ordinaryCases(h:List<Head>):List<Case>{
 val points=h.filter{!it.voided&&it.row is Symptom}.groupBy{(it.row as Symptom).parent}
 val comparator=compareBy<Head>({(it.row as Symptom).date},{Instant.parse((it.row as Symptom).utc)},{it.id})
 // Archived parent hides children from ordinary projection without changing either child's history.
 return h.filter{!it.voided&&it.row is Course}.sortedByDescending{(it.row as Course).start}
  .map{Case(it,points[it.id]?.sortedWith(comparator)?:emptyList())}
}
fun completedDays(r:Course,until:LocalDate):Long?{
 val start=day(r.start)?:return null
 val end=r.end?.let(::day)?:return null
 return if(end>=start&&end<=until)ChronoUnit.DAYS.between(start,end)+1L else null
}
fun summary(c:List<Case>,until:LocalDate):EpisodeSummary{
 val current=c.filter{!it.course.voided&&day((it.course.row as Course).start)?.let{d->d<=until}==true}
 val durations=current.associate{it.course.id to completedDays(it.course.row as Course,until)}
 val closed=durations.values.count{it!=null}
 return EpisodeSummary(current.size-closed,closed,current.size,durations)
}
