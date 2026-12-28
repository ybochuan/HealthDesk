package candidate

import java.time.LocalDate
import java.time.temporal.ChronoUnit

// Pure candidate only. This is not a runtime member grant or a wire schema.
data class Period(val start:String,val end:String?,val confirmed:Boolean,val gap:String,val notes:String="",val summary:String="")
data class Command(val scope:String,val record:String,val operation:String,val expected:Int,val action:String,val period:Period?,val reason:String)
data class Head(val period:Period,val version:Int,val voided:Boolean)
class Refused(val code:String):RuntimeException(code)
private fun assure(ok:Boolean,code:String="input.invalid") {if(!ok) throw Refused(code)}
private val datePattern=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}")
private val idPattern=Regex("[0-9a-fA-F]{32}")
private fun day(s:String):LocalDate {
 assure(datePattern.matches(s)&&!s.startsWith("0000"))
 return try{LocalDate.parse(s).also{assure(it.toString()==s)}}catch(_:java.time.DateTimeException){throw Refused("input.invalid")}
}
private fun len(s:String)=s.codePointCount(0,s.length)
private fun valid(p:Period,today:LocalDate) {
 val start=day(p.start);val end=p.end?.let(::day)
 assure(start<=today && (end==null||end>=start&&end<=today))
 assure(p.gap in setOf("complete","missing","uncertain") && listOf(p.notes,p.summary).all{len(it)<=1000&&'\u0000' !in it})
}
private fun overlaps(a:Period,b:Period)=
 (a.end==null||a.end>=b.start)&&(b.end==null||b.end>=a.start)

class Ledger(private val scope:String) {
 private val heads=linkedMapOf<String,Head>()
 private val operations=linkedMapOf<String,Pair<Command,Int>>()
 fun snapshot()=operations.size to heads.values.toList()
 fun activeCount()=heads.values.count{!it.voided}
 fun apply(c:Command,today:String):Int {
  assure(c.scope==scope,"session.locked")
  operations[c.operation]?.let{(prior,v)->assure(prior==c,"operation.conflict");return v}
  assure(idPattern.matches(c.record)&&idPattern.matches(c.operation)&&c.expected>=0)
  val creating=c.action=="create"
  assure(c.action in setOf("create","edit","void","restore"))
  assure(len(c.reason)<=200&&!c.reason.any{it.isISOControl()}&&
   (if(creating)c.reason.isEmpty() else c.reason.isNotBlank())&&
   (c.period!=null)==(c.action in setOf("create","edit")))
  c.period?.let{valid(it,day(today))}
  val previous=heads[c.record]
  assure(creating==(previous==null),"record.stateConflict")
  assure(c.expected==(previous?.version?:0),"record.revisionConflict")
  assure((previous?.voided?:false)==(c.action=="restore"),"record.stateConflict")
  val period=c.period?:previous?.period?:throw Refused("input.invalid")
  if(c.action=="edit") assure(period!=previous?.period)
  val voided=c.action=="void"
  if(!voided) assure(heads.none{(id,head)->id!=c.record&&!head.voided&&overlaps(head.period,period)},"record.stateConflict")
  val next=Math.addExact(c.expected,1)
  heads[c.record]=Head(period,next,voided)
  operations[c.operation]=c to next
  return next
 }
}

private data class Row(val period:Period,val voided:Boolean)
private fun parseFixture(encoded:String):List<Row> = encoded.split(';').map { cell ->
 val (start,end,confirmed,gap,voided)=cell.split(',')
 Row(Period(start,end.takeUnless{it=="_"},confirmed.toBooleanStrict(),gap),voided.toBooleanStrict())
}
fun project(day:String,today:String,encoded:String):String {
 val rows=parseFixture(encoded);val first=rows.first().period
 val through=first.end?:today
 val duration=ChronoUnit.DAYS.between(day(first.start),day(through))+1
 val covered=day>=first.start&&day<=through
 val active=rows.filterNot{it.voided}.map{it.period}.sortedBy{it.start}
 val parts=active.zipWithNext().map{(previous,next)->
   when {
    !previous.confirmed||!next.confirmed -> "cyUnknown"
    next.gap=="missing" -> "cyMissing"
    next.gap=="uncertain" -> "cyUncertain"
    else -> ChronoUnit.DAYS.between(day(previous.start),day(next.start)).toString()
   }
 }
 val known=parts.mapNotNull{it.toLongOrNull()}
 val mean=if(known.isEmpty())"_" else {
  // Round one decimal, matching desktop Math.round for nonnegative calendar differences.
  val tenths=(10L*known.sum()+known.size/2)/known.size
  if(tenths%10L==0L)(tenths/10).toString() else "${tenths/10}.${tenths%10}"
 }
 return listOf(duration.toString(),if(covered)"1" else "0",known.size.toString(),mean,parts.joinToString(",")).joinToString("|")
}
