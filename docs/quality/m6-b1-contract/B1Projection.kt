package candidate

import org.healthdesk.care.*
import org.healthdesk.contract.LeaseArbiter
import java.time.*
import java.io.File

private val a="10000000-0000-4000-8000-000000000001"
private val b="10000000-0000-4000-8000-000000000002"
private val source=CareSource.SELF_MANUAL
private val fixtureSaved=Instant.parse("2026-12-29T00:00:00Z")
private val day=LocalDate.parse("2026-11-01")
private val zone=ZoneId.of("America/New_York")
private val clock=LocalTime.of(1,30)
private val medication=MedicationFact(MedicineKind.MEDICATION,"synthetic",CareMoment(day,clock,zone.id,-240,Instant.parse("2026-11-01T05:30:00Z")),
  "0003.00 mg","",null,null,Adherence.UNKNOWN,"","",emptyList())
private val dose=DosePlan("synthetic notice only",clock,day,day,true)
private fun id(n:Int)="20000000-0000-4000-8000-"+n.toString().padStart(12,'0')
private fun rec(alias:String)=id(alias.single().code)
private fun eq(expected:Any?,actual:Any?){check(expected==actual){"expected $expected, got $actual"}}
private fun refusal(code:String,f:()->Unit){val e=runCatching(f).exceptionOrNull();check(e is CareRejection&&e.code==code){"wanted $code got $e"}}
private fun record(j:CareJournal,alias:String,op:Int,value:CareValue?,action:CareAction=CareAction.ADD,
        expected:Int=j.book.revisions.size,parent:String?=j.book.revisions.lastOrNull{it.edit.record==rec(alias)}?.edit?.operation,
        space:String=j.space,origin:CareSource=j.source)=CareEvent.Record(
          CareEdit(space,rec(alias),id(op),expected,parent,action,value,if(action==CareAction.ADD)"" else "synthetic correction"),origin,fixtureSaved,emptySet())
private fun reload(j:CareJournal)=CareJournal.replay(j.space,j.source,j.events.map(CareJournalCodec::encode).map(CareJournalCodec::decode))
private fun add(j:CareJournal,v:CareValue,alias:String,op:Int)=j.append(record(j,alias,op,v))

// Read-only projection: uses the actual CareJournal (no competing reducer).
private fun project(encoded:String):String {
 var j=CareJournal(a,source);var op=1000
 val aliases=linkedMapOf<String,String>()
 for(step in encoded.split(';')){
   val f=step.split(',');val act=f[0];val alias=f[1];aliases[rec(alias)]=alias
   when(act) {
     "PLAN" -> {j=add(j,dose,alias,++op);j=j.append(CareEvent.Settings(a,id(++op),j.generation,ReminderSettings(enabled=true,medication=true)))}
     "ACK" -> {
       val snap=ReminderRules.snapshot(j.book,j.settings,j.generation,day,zone,1)
       val row=snap.rows.single{it.source==rec(alias)}
       val at=checkNotNull(row.deadline)
       for(action in listOf(ReceiptAction.ATTEMPT,ReceiptAction.IN_APP_VISIBLE,ReceiptAction.ACKNOWLEDGE)){
         j=j.append(CareEvent.Receipt(ReminderEdit(a,j.generation,row.key,id(++op),j.reminders.revisions.size,action,at),day,zone,row))
       }
       eq(NoticeStatus.ACKNOWLEDGED,j.reminders.states().single().status)
     }
     else -> {
       val action=CareAction.valueOf(act)
       val m=if(act=="VOID"||act=="RESTORE")null else MedicationFact(MedicineKind.valueOf(f[2]),"synthetic",CareMoment(LocalDate.parse(f[5]),LocalTime.parse(f[6]),f[8].takeUnless{it=="_"},f[7].toInt(),Instant.parse(f[9])),
         f[3].takeUnless{it=="_"}?:"","",null,null,f[4].takeUnless{it=="_"}?.let(Adherence::valueOf),"","",
         f[10].takeUnless{it=="_"}?.let{listOf(CareLink(a,LinkKind.MEDICATION,rec(it),null))} ?: emptyList())
       j=j.append(record(j,alias,++op,m,action))
     }
   }
   j=reload(j) // prove actual canonical event codec roundtrip after each step
 }
 val heads=j.book.revisions.groupBy{it.edit.record}
 val active=j.book.heads().map{it.edit.record}.toSet()
 return heads.toSortedMap(compareBy{aliases[it]}).mapNotNull { (r,versions) ->
   val v=versions.last();val m=v.value as? MedicationFact?:return@mapNotNull null
   val link=m.links.singleOrNull()?.let { aliases[it.record]+":"+if(it.record in active)"active" else "voided" } ?: "_"
   listOf(aliases[r],m.kind,versions.size,if(v.voided)"voided" else "active",m.dose.ifEmpty{"_"},m.adherence?:"_",m.moment.day,m.moment.clock,m.moment.offsetMinutes,m.moment.zone?:"_",m.moment.instant,link).joinToString("|")
 }.joinToString(";").ifEmpty{"-"}
}

private fun rejectStaleDomainVersion() {
 val j=add(add(CareJournal(a,source),medication,"m",1),dose,"p",2)
 // Desktop medication expected=1 isn't the Android CareBook's journal-wide expected=2.
 j.append(record(j,"m",3,medication.copy(dose="0003.000 mg"),CareAction.EDIT,expected=1))
}

fun main(args:Array<String>) {
 if(args.getOrNull(1)=="--reject-legacy-version") {
  // Deliberate incompatibility negative: the actual frozen reducer must throw, not accept.
  rejectStaleDomainVersion()
  error("legacy revision counter incorrectly accepted")
 }
 var passed=0
 fun test(name:String,work:()->Unit){work();passed++;System.err.println("PASS "+name)}
 for(line in File(args[0]).readLines().filter{it.isNotEmpty()}) {
   val (name,encoded,expected)=line.split('\t')
   test(name){val value=project(encoded);eq(expected,value);println(name+'\t'+value)}
 }

 test("actual-journal-per-domain-counter-not-desktop-version"){
   refusal("record.revisionConflict"){rejectStaleDomainVersion()}
 }
 test("medication-save-invalidates-old-plan-generation-but-does-not-mark-taken"){
   var j=add(CareJournal(a,source),dose,"p",10)
   j=j.append(CareEvent.Settings(a,id(11),j.generation,ReminderSettings(enabled=true,medication=true)))
   val old=ReminderRules.snapshot(j.book,j.settings,j.generation,day,zone,1)
   val row=old.rows.single();val at=checkNotNull(row.deadline)
   val stale=CareEvent.Receipt(ReminderEdit(a,j.generation,row.key,id(12),0,ReceiptAction.ATTEMPT,at),day,zone,row)
   j=add(j,medication,"m",13)
   val current=ReminderRules.snapshot(j.book,j.settings,j.generation,day,zone,1)
   eq(row,current.rows.single());check(current.generation>old.generation)
   refusal("alert.paused"){j.append(stale)}
   eq(emptyList<ReminderState>(),j.reminders.states())
   val next=reload(j.append(stale.copy(edit=stale.edit.copy(generation=j.generation))))
   eq(1,next.book.heads().count{it.value is MedicationFact})
   eq(NoticeStatus.OUTCOME_UNKNOWN,next.reminders.states().single().status)
 }
 test("native-style-revocation-order-with-actual-arbiter"){
   var elapsed=1000L;val arbiter=LeaseArbiter<String>{elapsed}
   fun open(s:String)=arbiter.begin(s,false).also{check(arbiter.approve(it));check(arbiter.deliver(it))}
   var ja=CareJournal(a,source);var jb=CareJournal(b,CareSource.CAREGIVER_MANUAL)
   val oldA=open(a)
   val staleA=record(ja,"m",20,medication)
   arbiter.revoke(oldA)
   val B=open(b)
   check(runCatching{arbiter.commit(oldA,{true}){ja=ja.append(staleA)}}.isFailure)
   eq(0,ja.events.size)
   arbiter.commit(B,{true}){jb=add(jb,medication,"m",20)}
   eq(CareSource.CAREGIVER_MANUAL,reload(jb).book.heads().single().source)
   check(runCatching{arbiter.commit(B,{true}){jb=jb.append(staleA)}}.exceptionOrNull() is CareRejection)
   eq(1,jb.events.size)
   arbiter.revoke(B)
   val currentA=open(a)
   check(!arbiter.active(oldA));check(arbiter.active(currentA))
   check(runCatching{arbiter.commit(oldA,{true}){ja=ja.append(staleA)}}.isFailure)
   arbiter.commit(currentA,{true}){ja=ja.append(staleA)}
   arbiter.revoke(currentA)
   // Legal commit before revocation persists in the fixture; old delivery must be fenced.
   check(!arbiter.active(currentA));eq(1,reload(ja).events.size);eq(1,reload(jb).events.size)
 }
 test("actual-arbiter-expiry-and-foreground-refuse-before-append"){
   var tick=20L;val arbiter=LeaseArbiter<String>{tick};val lease=arbiter.begin(a,false)
   check(arbiter.approve(lease)&&arbiter.deliver(lease));var j=CareJournal(a,source)
   check(runCatching{arbiter.commit(lease,{false}){j=add(j,medication,"m",30)}}.isFailure)
   eq(0,j.events.size);tick+=900_000L
   check(runCatching{arbiter.commit(lease,{true}){j=add(j,medication,"m",31)}}.isFailure)
   eq(0,j.events.size)
 }
 test("scoped-source-and-replay-of-wrong-source-denied"){
   val j=CareJournal(b,CareSource.CAREGIVER_MANUAL)
   val positive=record(j,"m",40,medication)
   val wrong=positive.copy(source=CareSource.SELF_MANUAL)
   refusal("session.locked"){j.append(wrong)}
   refusal("storage.failed"){CareJournal.replay(b,CareSource.CAREGIVER_MANUAL,listOf(wrong))}
   val good=reload(j.append(positive))
   eq(CareSource.CAREGIVER_MANUAL,good.book.heads().single().source)
   eq(Adherence.UNKNOWN,(good.book.heads().single().value as MedicationFact).adherence)
 }
 test("external-encounter-without-native-proof-is-denied"){
   val j=CareJournal(a,source)
   val external=CareLink(a,LinkKind.ENCOUNTER,id(50),id(51))
   val withLink=medication.copy(links=listOf(external))
   refusal("record.linkLost"){j.append(record(j,"m",52,withLink))}
   eq(0,j.events.size)
 }
 test("old-reaction-link-retained-but-cannot-be-newly-assigned"){
   var j=add(CareJournal(a,source),medication,"m",60)
   val r=medication.copy(kind=MedicineKind.REACTION,dose="",adherence=null,links=listOf(CareLink(a,LinkKind.MEDICATION,rec("m"),null)))
   j=add(j,r,"r",61)
   j=j.append(record(j,"m",62,null,CareAction.VOID))
   j=j.append(record(j,"r",63,r.copy(note="synthetic edit retains old relation"),CareAction.EDIT))
   refusal("record.linkLost"){j.append(record(j,"s",64,r))}
   val saved=reload(j);eq(1,saved.book.heads().size)
   eq(MedicineKind.REACTION,(saved.book.heads().single().value as MedicationFact).kind)
 }
 test("document-differing-dose-plan-capacity"){
   // This is actual current behavior, NOT a new feature or desired shared quota.
   var j=CareJournal(a,source)
   for(n in 0..100){
     val command=CareEdit(a,id(10000+n),id(20000+n),j.book.revisions.size,null,CareAction.ADD,dose,"")
     j=j.append(CareEvent.Record(command,source,fixtureSaved,emptySet()))
   }
   val snapshot=ReminderRules.snapshot(j.book,ReminderSettings(enabled=true,medication=true),j.generation,day,zone,1)
   eq(101,snapshot.rows.size)
   System.err.println("OBSERVED: Android 101 active plans accepted in pure model; Desktop Alerts.validate source max 100; BLOCK parity")
 }
 System.err.println("B1 actual Kotlin passed=$passed")
}
