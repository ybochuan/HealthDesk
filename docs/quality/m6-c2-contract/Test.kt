package c2
import java.io.File
import java.time.LocalDateTime
import java.time.LocalDate
import kotlin.system.exitProcess
val cutoff:LocalDateTime=LocalDateTime.parse("2026-12-28T21:00")
val owner=Subject("synthetic-a","member-a")
val another=Subject("synthetic-a","member-b")
val otherAccount=Subject("synthetic-b","member-a")
val current=Lease(owner,7)
fun decode(s:String)=when {
 s=="-" -> "";s=="@nbsp" -> "\u00A0";s=="@nel" -> "\u0085";s=="@tab" -> "\t";s=="@nul" -> "\u0000"
 s=="@id" -> "1".repeat(32);s=="@upperid" -> "A".repeat(32)
 s.startsWith("@emoji")->"😀".repeat(s.substring(6).toInt())
 else->s
}
fun parse(c:List<String>):Row?{
 val teeth=if(c[4]=="-") emptyList() else c[4].split(',').map{it.toIntOrNull()?:return null}
 val duration=if(c[5]=="~") null else c[5].toIntOrNull()?:return null
 fun opt(s:String)=if(s=="~")null else decode(s)
 return Row(c[1],c[2],c[3],teeth,duration,decode(c[6]),decode(c[7]),decode(c[8]),opt(c[9]),opt(c[10]),opt(c[11]))
}
fun main(args:Array<String>){
 val dir=File(args[0]);val out=File(args[1])
 val fields=File(dir,"fields.tsv").readLines().drop(1).map{it.split('\t')}
 val rows=fields.associate{it[0] to parse(it)}
 var fail=0;var total=0
 fun verify(id:String,ok:Boolean){total++;if(!ok){fail++;System.err.println("FAIL $id")}}
 fields.forEach{f->verify("field:"+f[0],rows[f[0]]?.let{validFields(it,cutoff)}==(if(f[13]=="1")true else if(rows[f[0]]==null)null else false))}
 val history=mutableListOf<Event>();val shared=mutableListOf<String>()
 val lineRows=File(dir,"timeline.tsv").readLines().drop(1).map{it.split('\t')}
 lineRows.forEach{c->
  history+=Event(owner,c[1],c[0],c[2],c[3].toInt(),rows[c[4]])
  val heads=project(current,current,history,cutoff)
  val expected=c[5].split(';').map{it.split(':')}
  val detailOk=heads!=null&&heads.size==expected.size&&expected.all{h->
   heads.any{a->a.id==h[0]&&a.row==rows[h[1]]&&a.revisions==h[2].toInt()&&a.voided==(h[3]=="v")}
  }
  val s=heads?.let{stats(it,LocalDate.parse("2026-12-28"),3)}?.signature()
  verify("timeline:"+c[0],detailOk&&s==c[6])
  shared+=c[0]+":"+(if(detailOk)c[5] else "BAD_HEADS")+":"+(s?:"NO_STATS")
 }
 val sample=rows.getValue("brushUnknown")!!
 val linked=listOf("careLot","careVisit","carePlan","uppercaseLink").map{rows.getValue(it)!!}
 verify("gate-own-no-links",gate(current,current,owner,sample,cutoff)==Gate.READY_CANDIDATE)
 verify("gate-member",gate(current,current,another,sample,cutoff)==Gate.DENIED_SCOPE)
 verify("gate-account",gate(current,current,otherAccount,sample,cutoff)==Gate.DENIED_SCOPE)
 verify("gate-locked",gate(current,current.copy(active=false),owner,sample,cutoff)==Gate.DENIED_SCOPE)
 verify("gate-old-epoch",gate(current,current.copy(epoch=8),owner,sample,cutoff)==Gate.DENIED_SCOPE)
 verify("gate-old-owner",gate(current,current.copy(subject=another),owner,sample,cutoff)==Gate.DENIED_SCOPE)
 verify("gate-negative-epoch",gate(current.copy(epoch=-1),current.copy(epoch=-1),owner,sample,cutoff)==Gate.DENIED_SCOPE)
 verify("gate-captured-inactive",gate(current.copy(active=false),current,owner,sample,cutoff)==Gate.DENIED_SCOPE)
 verify("gate-invalid",gate(current,current,owner,rows.getValue("brushOver")!!,cutoff)==Gate.INVALID_FIELDS)
 linked.forEachIndexed{i,row->verify("external-write-$i",gate(current,current,owner,row,cutoff)==Gate.NATIVE_LINK_REQUIRED)}
 val wrong=history.first().copy(owner=another)
 verify("external-read-wrong-member",project(current,current,listOf(wrong),cutoff)==null)
 verify("external-read-wrong-account",project(current,current,listOf(wrong.copy(owner=otherAccount)),cutoff)==null)
 verify("external-read-stale",project(current,current.copy(epoch=8),history,cutoff)==null)
 verify("external-read-locked",project(current,current.copy(active=false),history,cutoff)==null)
 verify("external-read-mixed-all-or-none",project(current,current,history+wrong,cutoff)==null)
 linked.forEachIndexed{i,row->verify("external-read-$i",project(current,current,listOf(history.first().copy(row=row)),cutoff)==null)}
 // Past events are facts (subject only), not current access authority. New session must authorize.
 val newLease=current.copy(epoch=9)
 verify("history-reauthorized",project(newLease,newLease,history,cutoff)!=null)
 val mutableTeeth=sample.teeth.toMutableList()
 val frozen=project(current,current,listOf(history.first().copy(row=sample.copy(teeth=mutableTeeth))),cutoff)
 mutableTeeth.clear()
 verify("projection-snapshots-teeth",frozen?.singleOrNull()?.row?.teeth==sample.teeth)
 val first=history.first()
 val edited=history[3]
 verify("history-missing-parent",project(current,current,listOf(edited),cutoff)==null)
 verify("history-wrong-revision",project(current,current,listOf(first,edited.copy(sourceRevisionBefore=2)),cutoff)==null)
 verify("history-duplicate-op",project(current,current,listOf(first,first.copy(id="8")),cutoff)==null)
 verify("history-restore-active",project(current,current,listOf(first,Event(owner,"1","new","restore",1,null)),cutoff)==null)
 verify("history-void-with-row",project(current,current,listOf(first,Event(owner,"1","new","void",1,sample)),cutoff)==null)
 verify("history-edit-identity",project(current,current,listOf(first,edited.copy(row=sample)),cutoff)==null)
 verify("history-unknown-action",project(current,current,listOf(first.copy(action="delete")),cutoff)==null)
 // Timer preparation can produce only a draft duration, never a persisted or visible event.
 val empty=project(current,current,emptyList(),cutoff)
 val running=startTimer(current,current,1000)
 verify("timer-start",running?.startMs==1000L&&running.seconds==null)
 verify("timer-start-stale",startTimer(current,current.copy(epoch=8),1000)==null)
 verify("timer-start-negative",startTimer(current,current,-1)==null)
 val stopped=running?.let{stopTimer(it,current,90500)}
 verify("timer-stop",stopped?.startMs==null&&stopped?.seconds==89)
 verify("timer-stop-zero",running?.let{stopTimer(it,current,1300)}?.seconds==0)
 verify("timer-rollback",running!=null&&stopTimer(running,current,999)==null)
 verify("timer-over",running!=null&&stopTimer(running,current,86402000)==null)
 verify("timer-one-ms-over",running!=null&&stopTimer(running,current,86401001)==null)
 verify("timer-limit",running?.let{stopTimer(it,current,86401000)}?.seconds==86400)
 verify("timer-repeat",stopped!=null&&stopTimer(stopped,current,100000)==null)
 verify("timer-stale",running!=null&&stopTimer(running,current.copy(epoch=8),90500)==null)
 verify("timer-other-member",running!=null&&stopTimer(running,current.copy(subject=another),90500)==null)
 verify("timer-locked",running!=null&&stopTimer(running,current.copy(active=false),90500)==null)
 verify("timer-no-auto-save",empty?.isEmpty()==true&&project(current,current,emptyList(),cutoff)?.isEmpty()==true&&stopped?.seconds==89)
 verify("draft-running-not-ready",running!=null&&prepareTimedDraft(running,current,sample,cutoff)==null)
 verify("draft-explicit-ready",stopped!=null&&prepareTimedDraft(stopped,current,sample,cutoff)?.seconds==89)
 verify("draft-no-supply-time",stopped!=null&&prepareTimedDraft(stopped,current,rows.getValue("supplyOpen")!!,cutoff)==null)
 verify("draft-old-member",stopped!=null&&prepareTimedDraft(stopped,current.copy(subject=another),sample,cutoff)==null)
 verify("draft-forged-negative-time",prepareTimedDraft(TimerDraft(current,null,-1),current,sample,cutoff)==null)
 verify("draft-link-required",stopped!=null&&prepareTimedDraft(stopped,current,linked.first(),cutoff)==null)
 out.writeText(shared.joinToString("\n",postfix="\n"))
 println("Kotlin C2 assertions=$total failed=$fail (fields=${fields.size}, timeline=${lineRows.size})")
 if(fail!=0)exitProcess(1)
}
