package c3
import c2.Subject
import c2.Lease
import java.io.File
import java.time.LocalDate
import java.time.LocalDateTime
import kotlin.system.exitProcess
val limit=LocalDateTime.parse("2026-12-28T21:00")
val subject=Subject("fixture-a","member-a")
val other=Subject("fixture-a","member-b")
val otherAccount=Subject("fixture-b","member-a")
val lease=Lease(subject,5)
fun refId(s:String)=s.toLongOrNull()?.toString(16)?.padStart(32,'0')?:s
fun decode(s:String)=when{
 s=="-"->"";s=="@nbsp"->"\u00a0";s=="@nel"->"\u0085"
 s.startsWith("@emoji")->"😀".repeat(s.substring(6).toInt())
 else->s
}
fun opt(s:String)=if(s=="~")null else decode(s)
fun table(dir:File,name:String)=File(dir,name).readLines().drop(1).map{it.split('\t')}
fun row(c:List<String>):Row{
 fun food(s:String):Food{val p=s.split('|');return Food(decode(p[0]),p[1]=="1",opt(p[2]),decode(p[3]))}
 val foods=when{
 c[9]=="-"->emptyList();c[9].startsWith("@repeat")->List(c[9].substring(7).toInt()){food("Food|0|~|-")}
 else->c[9].split(';').map(::food)
 }
 val tags=when{
 c[10]=="-"->emptyList();c[10].startsWith("@tags")->List(c[10].substring(5).toInt()){"tag$it"}
 else->c[10].split(';').map(::decode)
 }
 val links=when{
 c[8]=="-"->emptyList();c[8].startsWith("@links")->List(c[8].substring(6).toInt()){"symptom:"+refId((it+1).toString())}
 else->c[8].split(';').map{it.substringBefore(':')+":"+refId(it.substringAfter(':'))}
 }
 val m=if(c[3]=="~")null else Timing(c[3],opt(c[4]),c[5],if(c[6]=="~")null else Origin(refId(c[6]),c[7].toLong()),links)
 return Row(c[1],opt(c[2]),m,foods,tags,decode(c[11]),decode(c[12]))
}
fun main(args:Array<String>){
 val dir=File(args[0]);val shared=File(args[1]);var total=0;var fail=0
 fun check(name:String,ok:Boolean){total++;if(!ok){fail++;System.err.println("FAIL $name")}}
 val field=table(dir,"fields.tsv");val rows=field.associate{it[0] to row(it)}
 field.forEach{f->check("field:"+f[0],validFields(rows.getValue(f[0]),limit)==(f[14]=="1"))}
 val history=mutableListOf<Event>();val transcript=mutableListOf<String>()
 val end=LocalDate.parse("2026-12-28")
 val timeline=table(dir,"timeline.tsv")
 timeline.forEach{c->
  history+=Event(subject,refId(c[1]),refId((100+c[0].toInt()).toString()),c[2],c[3].toLong(),rows[c[4]])
  val heads=project(lease,lease,history,limit);val expected=c[5].split(';').map{it.split(':')}
  val headOk=heads!=null&&heads.size==expected.size&&expected.all{h->heads.any{a->a.id==refId(h[0])&&a.row==rows[h[1]]&&a.revisions==h[2].toLong()&&a.voided==(h[3]=="v")}}
  val stats=heads?.let{statistics(it,end,3)}?.signature()
  check("timeline:"+c[0],headOk&&stats==c[6])
  transcript+=c[0]+":"+(if(headOk)c[5] else "BAD_HEADS")+":"+(stats?:"NO_STATS")
 }
 val meal=rows.getValue("mealBase");val t1=rows.getValue("template1");val t2=rows.getValue("template2")
 check("gate-own",gate(lease,lease,subject,meal,limit)==Gate.READY_CANDIDATE)
 check("gate-member",gate(lease,lease,other,meal,limit)==Gate.DENIED_SCOPE)
 check("gate-account",gate(lease,lease,otherAccount,meal,limit)==Gate.DENIED_SCOPE)
 check("gate-stale",gate(lease,lease.copy(epoch=6),subject,meal,limit)==Gate.DENIED_SCOPE)
 check("gate-locked",gate(lease,lease.copy(active=false),subject,meal,limit)==Gate.DENIED_SCOPE)
 check("gate-invalid",gate(lease,lease,subject,rows.getValue("knownMissingUnit"),limit)==Gate.INVALID_FIELDS)
 val linkRows=listOf("symptomLink","doseLink","oralLink").map{rows.getValue(it)}
 linkRows.forEachIndexed{i,r->check("link-write-$i",gate(lease,lease,subject,r,limit)==Gate.NATIVE_LINK_REQUIRED)}
 val first=history[0];val second=history[1];val tEdit=history[2]
 fun sole(r:Row)=listOf(Event(subject,refId("99"),refId("999"),"create",0,r))
 linkRows.forEachIndexed{i,r->check("link-read-$i",project(lease,lease,sole(r),limit)==null)}
 check("wrong-member-history",project(lease,lease,listOf(first.copy(owner=other)),limit)==null)
 check("wrong-account-history",project(lease,lease,listOf(first.copy(owner=otherAccount)),limit)==null)
 check("mixed-member-history",project(lease,lease,history+first.copy(owner=other),limit)==null)
 check("stale-history",project(lease,lease.copy(epoch=6),history,limit)==null)
 check("reauthorized-history",project(lease.copy(epoch=6),lease.copy(epoch=6),history,limit)!=null)
 check("missing-template",project(lease,lease,listOf(second),limit)==null)
 check("stale-template",project(lease,lease,listOf(first,tEdit,second),limit)==null)
 check("void-template",project(lease,lease,listOf(first,history[5].copy(sourceRevisionBefore=1),second),limit)==null)
 check("origin-change",project(lease,lease,listOf(first,second,tEdit,history[3].copy(row=rows["from2"])),limit)==null)
 check("origin-remove",project(lease,lease,listOf(first,second,history[3].copy(row=rows["directUnknown"])),limit)==null)
 check("template-type-change",project(lease,lease,listOf(first,tEdit.copy(row=meal)),limit)==null)
 check("edit-same",project(lease,lease,listOf(first,tEdit.copy(row=t1)),limit)==null)
 check("stale-source-cas",project(lease,lease,listOf(first,tEdit.copy(sourceRevisionBefore=9)),limit)==null)
 check("duplicate-operation",project(lease,lease,listOf(first,second.copy(operation=first.operation)),limit)==null)
 check("void-with-row",project(lease,lease,listOf(first,history[5].copy(row=t2,sourceRevisionBefore=1)),limit)==null)
 // Only an existing active, same-member template head can create a draft. No new fact or history is generated.
 val src=project(lease,lease,listOf(first),limit)?.singleOrNull()
 val draft=src?.let{useTemplate(lease,lease,it,"2026-12-28T12:30",limit)}
 check("draft-explicit-copy",draft?.name==null&&draft?.foods==t1.foods&&draft?.tags==t1.tags&&draft?.note==t1.note&&draft?.source==t1.source&&draft?.meal==Timing("2026-12-28T12:30",null,"2026-12-28",Origin(refId("1"),1),emptyList()))
 check("draft-no-save",project(lease,lease,listOf(first),limit)?.size==1&&draft!=null)
 check("draft-void",src!=null&&useTemplate(lease,lease,src.copy(voided=true),"2026-12-28T12:30",limit)==null)
 check("draft-foreign",src!=null&&useTemplate(lease,lease,src.copy(owner=other),"2026-12-28T12:30",limit)==null)
 check("draft-stale-lease",src!=null&&useTemplate(lease,lease.copy(epoch=6),src,"2026-12-28T12:30",limit)==null)
 check("draft-future",src!=null&&useTemplate(lease,lease,src,"2026-12-29T12:30",limit)==null)
 val customized=rows.getValue("from1").copy(foods=listOf(Food("Water",true,"2.00","mL")))
 check("draft-customization-valid",project(lease,lease,listOf(first,second.copy(row=customized)),limit)?.any{it.id==second.id&&it.row==customized}==true)
 val mutableFoods=t1.foods.toMutableList();val mutableTags=t1.tags.toMutableList()
 val snapshot=project(lease,lease,listOf(first.copy(row=t1.copy(foods=mutableFoods,tags=mutableTags))),limit)
 mutableFoods.clear();mutableTags.clear()
 check("immutable-snapshot",snapshot?.singleOrNull()?.row==t1)
 // Independently provided C4 rows, never created from meal drinks.
 val waterRows=table(dir,"water.tsv").map{c->WaterEntry(subject,refId(c[0])+"-0",refId(c[1]),c[2],c[3],opt(c[4]),false)}
 val water=WaterTemplate(subject,refId("100"),"quantity","mL",true)
 val waterStages=table(dir,"water-states.tsv")
 waterStages.forEach{c->
  val entries=waterRows.map{if(c[3]!="-"&&it.id==refId(c[3])+"-0")it.copy(voided=true)else it}
  val summary=waterView(lease,lease,water.metricId,water.copy(enabled=c[2]=="1"),entries,end,3,limit)
  val sig=summary?.joinToString("|"){it.signature()}
  check(c[0],sig==c[4]);transcript+=c[0]+":"+(sig?:"NO_WATER_VIEW")
 }
 val before=waterView(lease,lease,water.metricId,water,waterRows,end,3,limit)
 val after=waterView(lease,lease,water.metricId,water,waterRows,end,3,limit)
 check("meal-drinks-not-water",project(lease,lease,history,limit)?.let{statistics(it,end,3).drinks}==4&&before!=null&&before==after&&after[2].value=="125.125")
 check("missing-water-is-not-zero",waterView(lease,lease,water.metricId,water,emptyList(),end,3,limit)?.all{it.value==null&&it.unknown==0}==true)
 check("water-wrong-account",waterView(lease,lease,water.metricId,water.copy(owner=otherAccount),waterRows,end,3,limit)==null)
 check("water-wrong-member",waterView(lease,lease,water.metricId,water,waterRows+waterRows[0].copy(owner=other),end,3,limit)==null)
 check("water-stale",waterView(lease,lease.copy(epoch=6),water.metricId,water,waterRows,end,3,limit)==null)
 check("water-wrong-metric-mapping",waterView(lease,lease,water.metricId,water.copy(metricId=refId("101")),waterRows,end,3,limit)==null)
 check("water-unit-not-convert",waterView(lease,lease,water.metricId,water.copy(unit="L"),waterRows,end,3,limit)==null)
 check("water-kind-not-infer",waterView(lease,lease,water.metricId,water.copy(kind="duration"),waterRows,end,3,limit)==null)
 check("water-invalid-decimal",waterView(lease,lease,water.metricId,water,waterRows.map{if(it.metricId==water.metricId)it.copy(value="1e3")else it},end,3,limit)==null)
 check("water-duplicate-id",waterView(lease,lease,water.metricId,water,waterRows+waterRows.first(),end,3,limit)==null)
 check("water-data-unchanged",waterRows.map{it.value}==listOf("0.00",null,"125.125000","500")&&waterRows.none{it.voided})
 shared.writeText(transcript.joinToString("\n",postfix="\n"))
 println("Kotlin C3 assertions=$total failed=$fail (fields=${field.size}, timeline=${timeline.size}, waterStages=${waterStages.size})");if(fail!=0)exitProcess(1)
}
