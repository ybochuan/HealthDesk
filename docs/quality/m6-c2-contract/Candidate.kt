package c2
import java.time.LocalDate
import java.time.LocalDateTime

private val care=setOf("brush","floss","rinse","otherCare")
private val supplies=setOf("open","replace")
private val clinical=setOf("profile","symptom","cleaning","checkup","treatment","review")
private val day=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}")
private val minute=Regex("[0-9]{2}:[0-9]{2}")
private val desktopLink=Regex("[0-9A-Fa-f]{32}")
private fun tooth(n:Int)=when(n/10){in 1..4 -> n%10 in 1..8;in 5..8 -> n%10 in 1..5;else->false}
private fun text(s:String,max:Int):Boolean {
 val points=s.codePoints().toArray()
 return points.size<=max&&points.none{Character.isISOControl(it)||it in 0xD800..0xDFFF}
}
fun validFields(row:Row,cutoff:LocalDateTime):Boolean {
 val r=row
 if(r.kind !in care&&r.kind !in supplies&&r.kind !in clinical)return false
 // Approved common wall-local grammar: exactly four positive ASCII year digits.
 // Desktop's chrono also accepts some negative years; such a source is not projected as a valid mobile fact.
 if(!day.matches(r.date)||r.date.startsWith("0000")||!minute.matches(r.time))return false
 val d=runCatching{LocalDateTime.parse(r.date+"T"+r.time)}.getOrNull()?:return false
 if(d>cutoff)return false
 val c=r.kind in care;val s=r.kind in supplies
 return r.teeth.size<=52&&r.teeth.all(::tooth)&&r.teeth.zipWithNext().all{(a,b)->a<b}
  &&(r.seconds==null||(c&&r.seconds in 0..86400))
  &&text(r.product,120)&&text(r.detail,200)&&text(r.note,1000)
  &&(!s||r.product.trim().isNotEmpty())&&(c||s||r.detail.trim().isNotEmpty())
  &&(r.kind!="profile"||r.teeth.isNotEmpty())&&(c||s||(r.product.isEmpty()&&r.lot==null))
  &&listOf(r.lot,r.visit,r.plan).all{it==null||desktopLink.matches(it)}
}
private fun authorized(captured:Lease,current:Lease,subject:Subject):Boolean=
 captured.active&&current.active&&captured.epoch>=0&&current.epoch>=0&&captured==current&&subject==current.subject
 &&subject.account.isNotBlank()&&subject.member.isNotBlank()
fun gate(captured:Lease,current:Lease,subject:Subject,row:Row,cutoff:LocalDateTime):Gate {
 if(!authorized(captured,current,subject))return Gate.DENIED_SCOPE
 if(!validFields(row,cutoff))return Gate.INVALID_FIELDS
 // A syntactically correct ID is not proof of same-member/active relationship.
 // No cabinet/encounter/follow access in this candidate. Never return a stripped row as complete.
 if(listOf(row.lot,row.visit,row.plan).any{it!=null})return Gate.NATIVE_LINK_REQUIRED
 return Gate.READY_CANDIDATE
}
fun project(captured:Lease,current:Lease,events:List<Event>,cutoff:LocalDateTime):List<Head>? {
 // Pure read-only projection of synthetic history. This map is not a journal, write store,
 // source->target ID mapping, or receipt; source revision is purely local input history.
 if(!authorized(captured,current,captured.subject)||events.any{!authorized(captured,current,it.owner)})return null
 val items=linkedMapOf<String,Head>()
 val seen=mutableSetOf<String>()
 for(e in events){
  if(e.id.isBlank()||e.operation.isBlank()||!seen.add(e.operation))return null
  val old=items[e.id]
  if(e.sourceRevisionBefore!=(old?.revisions?:0))return null
  if(e.row!=null&&gate(captured,current,e.owner,e.row,cutoff)!=Gate.READY_CANDIDATE)return null
  val snapshot=e.row?.let{it.copy(teeth=it.teeth.toList())}
  val next=when(e.action){
   "create" -> if(old==null&&snapshot!=null) Head(e.id,snapshot,1,false) else return null
   "edit" -> if(old!=null&&!old.voided&&snapshot!=null&&snapshot!=old.row) old.copy(row=snapshot,revisions=old.revisions+1) else return null
   "void" -> if(old!=null&&!old.voided&&snapshot==null) old.copy(revisions=old.revisions+1,voided=true) else return null
   "restore" -> if(old!=null&&old.voided&&snapshot==null) old.copy(revisions=old.revisions+1,voided=false) else return null
   else -> return null
  }
  items[e.id]=next
 }
 return items.values.toList()
}
fun stats(heads:List<Head>,end:LocalDate,days:Int):Stats {
 require(days in 1..366)
 val from=end.minusDays((days-1).toLong())
 val selected=heads.asSequence().filter{!it.voided}.map{it.row}
  .filter{val d=LocalDate.parse(it.date);d>=from&&d<=end}.toList()
 val brushes=selected.filter{it.kind=="brush"}
 // Unknown seconds are not a 0-second measurement. A no-record day has null count.
 val timed=brushes.mapNotNull{it.seconds}
 val counts=brushes.groupingBy{it.date}.eachCount()
 return Stats(brushes.size,selected.count{it.kind=="floss"},timed.size,timed.sumOf{it.toLong()},
  List(days){counts[from.plusDays(it.toLong()).toString()]})
}
fun startTimer(captured:Lease,current:Lease,nowMs:Long):TimerDraft?=
 if(authorized(captured,current,current.subject)&&nowMs>=0)TimerDraft(captured,nowMs,null)else null
fun stopTimer(draft:TimerDraft,current:Lease,nowMs:Long):TimerDraft? {
 if(!authorized(draft.lease,current,draft.lease.subject))return null
 val start=draft.startMs?:return null
 if(start<0||draft.seconds!=null||nowMs<start)return null
 val elapsed=nowMs-start
 if(elapsed>86_400_000)return null
 return TimerDraft(draft.lease,null,(elapsed/1000).toInt())
}
fun prepareTimedDraft(draft:TimerDraft,current:Lease,row:Row,cutoff:LocalDateTime):Row? {
 if(!authorized(draft.lease,current,draft.lease.subject)||draft.startMs!=null||draft.seconds==null)return null
 val candidate=row.copy(seconds=draft.seconds,teeth=row.teeth.toList())
 return candidate.takeIf{gate(draft.lease,current,draft.lease.subject,it,cutoff)==Gate.READY_CANDIDATE}
}
