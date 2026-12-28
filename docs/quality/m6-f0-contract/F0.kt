package f0
import org.healthdesk.care.*
import java.io.File
import java.time.*
private val space="10000000-0000-4000-8000-000000000001"
private val source=CareSource.SELF_MANUAL
private val saved=Instant.parse("2026-12-29T00:00:00Z")
private fun id(n:Int)="20000000-0000-4000-8000-"+n.toString().padStart(12,'0')
private fun bool(s:String)=s=="1"
private fun bit(v:Boolean)=if(v)"1" else "0"
private fun opt(s:String)=s.takeUnless{it=="_"}
private fun read(p:File)=p.readLines().filter{it.isNotEmpty()}.map{it.split('\t')}
private fun medication(x:List<String>)=MedicationFact(MedicineKind.MEDICATION,"synthetic",CareMoment(LocalDate.parse(x[1]),LocalTime.parse(x[2]),opt(x[3]),x[4].toInt(),Instant.parse(x[5])),
 "0003.00 unit","",null,null,Adherence.UNKNOWN,"","",emptyList())
private fun act(j:CareJournal,rec:Int,op:Int,v:CareValue?,kind:CareAction=CareAction.ADD,expected:Int=j.book.revisions.size,parent:String?=null)=
  j.append(CareEvent.Record(CareEdit(space,id(rec),id(op),expected,parent,kind,v,if(kind==CareAction.ADD)"" else "synthetic"),source,saved,emptySet()))
private fun medicationCas(expected:Int):String{
 val v=medication(listOf("","2026-11-01","01:30","America/New_York","-240","2026-11-01T05:30:00Z"))
 val j=act(act(CareJournal(space,source),1,10,v),2,11,v)
 val e=runCatching{act(j,1,12,v.copy(dose="0003.000 unit"),CareAction.EDIT,expected,id(10))}.exceptionOrNull()
 return if(e==null)"1" else (e as? CareRejection)?.code ?: error("unexpected")
}
private fun planCapacity(total:Int,active:Int):Boolean{
 val d=LocalDate.parse("2026-12-29")
 var j=CareJournal(space,source)
 for(n in 0 until total)j=act(j,10000+n,20000+n,DosePlan("synthetic",LocalTime.of(9,0),d,d,n<active))
 check(j.book.heads().size==total)
 val projection=ReminderRules.snapshot(j.book,ReminderSettings(enabled=true,medication=true),j.generation,d,ZoneId.of("Asia/Shanghai"),1)
 check(projection.rows.size==active)
 return true
}
fun main(args:Array<String>){
 val dir=File(args[1]);val abs=read(File(dir,"time.tsv"));val walls=read(File(dir,"wall.tsv"))
 if(args[0]=="native"){
  var n=0
  for(x in abs){
   val ok=runCatching{medication(x).checked(space)}.isSuccess;println("ABS\t${x[0]}\t${bit(ok)}")
   check(ok==bool(x[8])){"actual CareMoment mismatch "+x[0]};n++
  }
  // This is the next C4 pure candidate, not already implemented Android native storage.
  for(x in walls)println("WALL\t${x[0]}\t${bit(Compatibility.wallValid(x[1],x[2],x[3],opt(x[4]),x[5]))}")
  val old=medicationCas(1);val right=medicationCas(2)
  println("CAS\tper-record\t"+if(old=="1")"1" else "0");println("CAS\tjournal-wide\t"+if(right=="1")"1" else "0")
  check(old=="record.revisionConflict"&&right=="1");n+=2
  for((total,active) in listOf(100 to 100,100 to 1,101 to 100,101 to 1)){
   val ok=planCapacity(total,active);println("QUOTA\t$total:$active\t${bit(ok)}");check(ok);n++
  }
  System.err.println("KOTLIN ACTUAL selected source assertions=$n failed=0; wall-local candidate results are separate.")
  return
 }
 fun native(path:String)=read(File(path)).filter{it[0]=="ABS"||it[0]=="WALL"}.associate{(it[0] to it[1]) to bool(it[2])}
 val d=native(args[2]);val k=native(args[3]);var n=0;var fail=0
 fun checkCase(name:String,actual:String,wanted:String){
  n++;if(actual!=wanted){fail++;System.err.println("FAIL $name: expected $wanted, got $actual")}else println("$name\t$actual")
 }
 for(x in abs){
  val raw=x.subList(1,6).joinToString("|");val scope=bool(x[6]);val known=x[3]!="_";val rust=checkNotNull(d["ABS" to x[0]]);val mobile=checkNotNull(k["ABS" to x[0]])
  fun expected(s:String)=if(s=="DENIED")s else "$s|$raw"
  checkCase("M2D:"+x[0],Compatibility.admission(mobile,rust,scope,known,false,raw),expected(x[9]))
  checkCase("D2M:"+x[0],Compatibility.admission(rust,mobile,scope,known,false,raw),expected(x[10]))
 }
 for(x in walls){
  val mobile=checkNotNull(k["WALL" to x[0]])
  checkCase("WALL_RULE:"+x[0],bit(mobile),x[7])
  val raw=x.subList(2,5).joinToString("|")
  checkCase("WALL:"+x[0],Compatibility.admission(checkNotNull(d["WALL" to x[0]]),mobile,bool(x[6]),false,true,raw),if(x[8]=="DENIED")x[8] else x[8]+"|"+raw)
 }
 for(x in read(File(dir,"map.tsv")))
  checkCase("CAS:"+x[0],Compatibility.targetCas(x[1],x[2].toLong(),x[3].toLong(),x[4].toInt(),x[5].toInt(),x[6].toInt(),x[7].toInt(),x[8],x[9]),x[10])
 for(x in read(File(dir,"quota.tsv")))
  checkCase("QUOTA:"+x[0],Compatibility.planCapacity(x[1].toInt(),x[2].toInt()),x[3])
 System.err.println("KOTLIN F0 candidate assertions=$n failed=$fail");check(fail==0)
}
