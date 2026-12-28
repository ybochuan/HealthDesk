package d1a
import c2.Subject
import c2.Lease
import java.io.File
import java.time.LocalDate
import org.healthdesk.care.checkFrozenCareMoment
import kotlin.system.exitProcess
val member=Subject("fixture-a","member-a")
val other=Subject("fixture-a","member-b")
val otherAccount=Subject("fixture-b","member-a")
val lease=Lease(member,7)
fun refId(s:String)=s.toLongOrNull()?.toString(16)?.padStart(32,'0')?:s
fun shortId(s:String)=s.toLong(16).toString()
fun text(s:String)=when{
 s=="-"->"";s=="@nbsp"->"\u00a0";s=="@newline"->"fixture\nline";s=="@nul"->"\u0000"
 s.startsWith("@emoji")->"😀".repeat(s.substring(6).toInt())
 else->s
}
fun opt(s:String)=if(s=="~")null else text(s)
fun row(c:List<String>):Row=if(c[1]=="course")Course(text(c[2]),text(c[3]),text(c[4]),opt(c[5]),text(c[13]))
 else Symptom(refId(c[6]),text(c[2]),text(c[7]),text(c[8]),opt(c[9]),c[10].toInt(),text(c[11]),text(c[12]),text(c[13]))
fun EpisodeSummary.fixtureSignature()=listOf(open,closed,total).joinToString(",")+"|"+durations.entries.sortedBy{it.key}.joinToString(";"){shortId(it.key)+":"+(it.value?.toString()?:"_")}
fun tbl(d:File,n:String)=File(d,n).readLines().drop(1).map{it.split('\t')}
fun make(id:String,op:String,rev:Long,action:String,row:Row?,owner:Subject=member)=Event(owner,refId(id),refId(op),rev,action,row,"2026-12-29T00:00:00.000Z",if(action=="create")"" else "fixture")
fun main(args:Array<String>){
 val d=File(args[0]);val out=File(args[1]);var total=0;var failed=0
 fun check(key:String,ok:Boolean){total++;if(!ok){failed++;System.err.println("FAIL $key")}}
 val field=tbl(d,"fields.tsv");val rows=field.associate{it[0] to row(it)}
 field.forEach{c->check("field:"+c[0],validFields(rows.getValue(c[0]))==(c[15]=="1"))}
 // Actual already-existing Kotlin CareMoment: D1a target-specific observation (not old B1/F0 counts).
 val momentCases=mapOf("foldEarly" to true,"foldLate" to true,"foldEarlyZeros" to true,"zoneNull" to true,
   "zoneEmpty" to false,"zoneOpaque" to false,"zoneMismatch" to false,"gap" to false,"utcWrong" to false,
   "utcNonzeroFrac" to false,"utcLongZeros" to false,"utcBeyondNanos" to false,"utcSpace" to false,"utcOffsetZero" to true)
 momentCases.forEach{(key,want)->val s=rows.getValue(key) as Symptom;check("actual-moment:$key",checkFrozenCareMoment(s.date,s.time,s.zone,s.offset,s.utc)==want)}
 val events=mutableListOf<Event>();val transcript=mutableListOf<String>()
 val until=LocalDate.parse("2026-11-10")
 val timeline=tbl(d,"timeline.tsv")
 timeline.forEach{c->
  events+=make(c[1],(100+c[0].toInt()).toString(),c[3].toLong(),c[2],rows[c[4]])
  val heads=project(lease,lease,events);val expected=c[5].split(';').map{it.split(':')}
  val headOk=heads!=null&&heads.size==expected.size&&expected.all{h->heads.any{a->
   a.id==refId(h[0])&&a.row==rows[h[1]]&&a.revision==h[2].toLong()&&a.voided==(h[3]=="v")&&a.history==events.filter{it.id==a.id}
  }}
  val cases=heads?.let(::ordinaryCases)
  val visible=cases?.sortedBy{it.course.id}?.joinToString(";"){a->shortId(a.course.id)+":"+(a.points.joinToString(","){shortId(it.id)}.ifEmpty{"_"})}
  val summary=cases?.let{summary(it,until).fixtureSignature()}
  check("timeline:"+c[0],headOk&&visible==c[6]&&summary==c[7])
  transcript+=c[0]+":"+(if(headOk)c[5]else"BAD_HEADS")+":"+(visible?:"NO_VIEW")+":"+(summary?:"NO_SUMMARY")
 }
 val course=rows.getValue("courseOpen");val point=rows.getValue("foldEarly")
 check("scope-own",gate(lease,lease,member,course,emptyList())==Gate.READY_CANDIDATE)
 check("scope-wrong-member",gate(lease,lease,other,course,emptyList())==Gate.DENIED_SCOPE)
 check("scope-wrong-account",gate(lease,lease,otherAccount,course,emptyList())==Gate.DENIED_SCOPE)
 check("scope-stale",gate(lease,lease.copy(epoch=8),member,course,emptyList())==Gate.DENIED_SCOPE)
 check("scope-locked",gate(lease,lease.copy(active=false),member,course,emptyList())==Gate.DENIED_SCOPE)
 check("source-visit-label-not-link",gate(lease,lease,member,rows.getValue("courseVisit"),emptyList())==Gate.READY_CANDIDATE)
 check("zone-null-review",gate(lease,lease,member,rows.getValue("zoneNull"),emptyList())==Gate.TIME_REVIEW)
 check("zone-null-wrong-scope",gate(lease,lease,other,rows.getValue("zoneNull"),emptyList())==Gate.DENIED_SCOPE)
 check("bad-level-invalid",gate(lease,lease,member,rows.getValue("level0"),emptyList())==Gate.INVALID_FIELDS)
 val claims=listOf("report:"+refId("9"),"encounter:"+refId("10"),"plan:"+refId("11"))
 claims.forEach{check("unproved-claim:$it",gate(lease,lease,member,course,listOf(it))==Gate.NATIVE_REFERENCE_REQUIRED)}
 val a=events[0];val late=events[4];val close=events[5];val voidA=events[7];val b=events[2];val voidLate=events[9];val narrow=events[10]
 claims.forEach{check("unproved-read:$it",project(lease,lease,listOf(a.copy(externalClaims=listOf(it))))==null)}
 check("mixed-scope-read",project(lease,lease,events+a.copy(owner=other))==null)
 check("wrong-account-read",project(lease,lease,listOf(a.copy(owner=otherAccount)))==null)
 check("old-lease-read",project(lease,lease.copy(epoch=8),events)==null)
 check("new-lease-historical-facts",project(lease.copy(epoch=8),lease.copy(epoch=8),events)!=null)
 check("missing-parent",project(lease,lease,listOf(b))==null)
 check("outside-parent",project(lease,lease,listOf(a,b.copy(row=rows["outsideParent"])))==null)
 check("inactive-parent",project(lease,lease,listOf(a,close,voidA,b))==null)
 check("child-void-inactive-parent",project(lease,lease,listOf(a,late,close,voidA,voidLate))==null)
 check("shrink-active-child",project(lease,lease,listOf(a,late,close,narrow.copy(sourceRevisionBefore=2)))==null)
 check("restore-outside-narrowed",project(lease,lease,listOf(a,late,close,voidLate,narrow.copy(sourceRevisionBefore=2),make("5","999",2,"reinstate",null)))==null)
 check("reparent",project(lease,lease,listOf(a,b,events[3],make("2","999",1,"correct",rows["parentOther"])))==null)
 check("same-edit",project(lease,lease,listOf(a,b,make("2","999",1,"correct",point)))==null)
 check("stale-record-cas",project(lease,lease,listOf(a,b,late,make("2","999",3,"correct",rows["foldEarlyGone"])))==null)
 check("duplicate-operation",project(lease,lease,listOf(a,b.copy(operation=a.operation)))==null)
 check("void-with-row",project(lease,lease,listOf(a,b,make("2","999",1,"voidResult",point)))==null)
 check("unknown-action",project(lease,lease,listOf(a,b,make("2","999",1,"delete",null)))==null)
 check("missing-reason",project(lease,lease,listOf(a,b,make("2","999",1,"voidResult",null).copy(reason="")))==null)
 // Explicit raw UTC text survives; chronological ordering compares actual instant then stable ID.
 val tie=project(lease,lease,listOf(a,b,make("3","999",0,"create",rows["foldEarlyZeros"])))?.let(::ordinaryCases)
 check("equal-instant-id-order",tie?.singleOrNull()?.points?.map{shortId(it.id)}==listOf("2","3"))
 check("zero-fraction-preserved",tie?.singleOrNull()?.points?.lastOrNull()?.row==rows["foldEarlyZeros"])
 val fold=project(lease,lease,events.take(3))?.let(::ordinaryCases)?.singleOrNull()?.points
 check("dst-fold-absolute-order",fold?.map{shortId(it.id)}==listOf("2","3")&&(fold?.firstOrNull()?.row as? Symptom)?.offset==-240&&(fold?.lastOrNull()?.row as? Symptom)?.offset==-300)
 check("open-days-null",completedDays(course as Course,until)==null)
 check("same-day-one",completedDays(rows.getValue("courseVisit") as Course,until)==1L)
 check("closed-three",completedDays(rows.getValue("courseClosed") as Course,until)==3L)
 check("future-end-no-completed-duration",completedDays(rows.getValue("courseClosed") as Course,LocalDate.parse("2026-11-02"))==null)
 check("level-unknown-is-string", (point as Symptom).level=="unknown"&&(rows.getValue("foldEarlyGone") as Symptom).level=="gone"&&!validFields(rows.getValue("level0")))
 val future=project(lease,lease,listOf(make("8","999",0,"create",rows["courseFuture"])))?.let(::ordinaryCases)
 check("future-course-no-current-count",future!=null&&summary(future,until).fixtureSignature()=="0,0,0|")
 val hidden=project(lease,lease,events.take(8))
 check("archived-child-history-preserved",hidden?.any{it.id==refId("2")&&it.revision==2L&&!it.voided&&it.history.size==2}==true&&hidden.let{ordinaryCases(it!!)}.none{it.course.id==refId("1")})
 out.writeText(transcript.joinToString("\n",postfix="\n"))
 println("Kotlin D1a assertions=$total failed=$failed (fields=${field.size}, timeline=${timeline.size}, existing Moment=${momentCases.size})")
 if(failed!=0)exitProcess(1)
}
