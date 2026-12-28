package d0
import c2.Subject
import c2.Lease
import java.time.LocalDate
import java.time.OffsetDateTime

private val nativeId=Regex("[0-9A-Fa-f]{32}")
private val sha256=Regex("[0-9a-f]{64}")
private val decimal=Regex("[0-9]{1,6}(\\.[0-9]{1,4})?")
private val day=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}")
private fun clean(s:String,max:Int):Boolean{
 val cps=s.codePoints().toArray()
 return cps.size<=max&&cps.none{Character.isISOControl(it)||it in 0xD800..0xDFFF}
}
private fun date(s:String):Boolean=day.matches(s)&&!s.startsWith("0000")&&runCatching{LocalDate.parse(s)}.isSuccess
private fun timestamp(s:String):Boolean=runCatching{OffsetDateTime.parse(s)}.isSuccess
fun validRow(r:LabRow,pages:Int,pending:Boolean):Boolean{
 if(pages !in 1..40||r.page !in 1..pages||r.rect.size!=4||r.rect.any{it !in 0..1000})return false
 val (x,y,w,h)=r.rect
 return w>0&&h>0&&x+w<=1000&&y+h<=1000
  &&listOf(r.metric,r.unit,r.context,r.range,r.flag).all{it.trim()==it&&clean(it,96)}
  &&r.metric.isNotEmpty()&&r.unit.isNotEmpty()
  &&(r.confidence==null||r.confidence.isFinite()&&r.confidence in 0f..1f)
  &&decimal.matches(r.value)&&((pending&&r.confidence!=null&&r.date.isEmpty())||date(r.date))
}
private fun snapshot(r:LabRow)=r.copy(rect=r.rect.toList())
private fun sameAnchor(a:LabRow,b:LabRow)=a.page==b.page&&a.rect==b.rect
private fun replay(r:Report):List<ResultHead>?{
 if(!nativeId.matches(r.id)||r.name.trim().isEmpty()||!clean(r.name,255)||r.name.contains('/')||r.name.contains('\\')||r.pages !in 1..40
  ||r.candidates.size>500||r.decisions.size>500||r.audit.size!=r.decisions.size+1||r.audit.any{!timestamp(it)}
  ||r.candidates.any{!validRow(it,r.pages,true)}
  ||r.issues.any{(p,s)->p !in 1..r.pages||s !in setOf("noCandidates","failed")||r.candidates.any{it.page==p}})return null
 val states=linkedMapOf<Int,ResultHead>();var next=r.candidates.size
 r.decisions.forEachIndexed{n,d->
  if(d.index<0||states.containsKey(d.index)||d.index>next||!validRow(d.row,r.pages,d.skip))return null
  val candidate=r.candidates.getOrNull(d.index)
  if(d.index==next){if(d.skip||next>=500)return null;next++}
  else if(d.skip){if(candidate!=d.row)return null}
  else if(candidate!=null&&!sameAnchor(candidate,d.row))return null
  // Initial decision is not a fabricated revision operation. Skipped rows have no native confirmed version.
  val initial=d.copy(row=snapshot(d.row))
  states[d.index]=ResultHead(d.index,initial,r.audit[n+1],candidate?.let(::snapshot),snapshot(d.row),if(d.skip)null else 1L,false,emptyList())
 }
 val operations=mutableSetOf<String>()
 for(c in r.revisions){
  val old=states[c.index]?:return null;val version=old.version?:return null
  if(c.expected!=version||!nativeId.matches(c.operation)||!operations.add(c.operation)||c.reason.trim().isEmpty()||!clean(c.reason,200)||!timestamp(c.at))return null
  val revision=c.copy(row=c.row?.let(::snapshot))
  val result=when(c.action){
   "correct"->if(!old.voided&&c.row!=null&&validRow(c.row,r.pages,false)&&c.row!=old.current&&sameAnchor(c.row,old.current))old.copy(current=snapshot(c.row))else return null
   "voidResult"->if(!old.voided&&c.row==null)old.copy(voided=true)else return null
   "reinstate"->if(old.voided&&c.row==null)old.copy(voided=false)else return null
   else->return null
  }
  states[c.index]=result.copy(version=version+1L,revisions=old.revisions+revision)
 }
 return states.values.toList()
}
fun validReport(r:Report)=replay(r)!=null
private fun authorized(a:Lease,b:Lease,owner:Subject)=a==b&&a.active&&b.active&&a.epoch>=0&&owner==a.subject&&owner.account.isNotBlank()&&owner.member.isNotBlank()
fun gate(a:Lease,b:Lease,owner:Subject,e:OriginalEvidenceFixture?,c:MediaClaim,r:Report):Gate{
 // Fixture authority is external to report metadata, not evidence from a filename, caller self-report or unhashed bytes.
 if(!authorized(a,b,owner)||(e!=null&&!authorized(a,b,e.owner)))return Gate.DENIED_SCOPE
 if(c.kind!="PDF"||c.mime!="application/pdf"||(e!=null&&(e.media.kind!="PDF"||e.media.mime!="application/pdf")))return Gate.MEDIA_NOT_PDF
 if(e==null||!e.pdfStructureVerified||e.media!=c||!sha256.matches(c.digest)||!nativeId.matches(c.id)||c.bytes !in 1L..(8L*1024*1024)||c.pages !in 1..40||c.id!=r.id||c.pages!=r.pages)return Gate.NEEDS_ORIGINAL_PROOF
 if(!validReport(r))return Gate.INVALID_METADATA
 return Gate.READY_SYNTHETIC
}
fun project(a:Lease,b:Lease,owner:Subject,e:OriginalEvidenceFixture?,c:MediaClaim,r:Report):View?{
 if(gate(a,b,owner,e,c,r)!=Gate.READY_SYNTHETIC)return null
 val heads=replay(r)?:return null
 val pending=r.candidates.size-r.decisions.count{it.index<r.candidates.size}
 return View(c.copy(),r.candidates.map(::snapshot),r.issues.toMap(),pending,heads)
}
fun series(v:View):List<Group>{
 // Only confirmed, current, nonvoid rows. No numeric/medical judgement; original row and grouping units/context retained.
 val points=v.heads.filter{!it.initial.skip&&it.version!=null&&!it.voided}.map{Point(it.index,snapshot(it.current))}
 return points.groupBy{GroupKey(it.row.metric,it.row.unit,it.row.context)}
  .map{(key,value)->Group(key,value.sortedBy{it.row.date})}
}
fun fieldState(s:String?):String=when(s?.trim().orEmpty()){
 "原报告未提供"->"notProvided"
 ""->"notRecorded"
 else->"recorded"
}
