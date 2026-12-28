package candidate
import java.io.File
fun checkEq(expected:Any?,actual:Any?){check(expected==actual){"expected $expected, got $actual"}}
fun main(args:Array<String>){
 var passed=0;var failed=0
 fun test(name:String, f:()->Unit) {try{f();passed++;System.err.println("PASS "+name)}catch(t:Throwable){failed++;System.err.println("FAIL "+name+": "+t.message)}}
 val lines=File(args[0]).readLines().filter{it.isNotEmpty()}
 for(line in lines) {val (id,day,today,encoded,expected)=line.split('\t')
   test(id){val actual=project(day,today,encoded);checkEq(expected,actual);println(id+"\t"+actual)}
 }
 fun id(n:Int)=n.toString(16).padStart(32,'0')
 val today="2026-12-31";val a=id(100);val b=id(101)
 fun row(start:String,end:String?=start,confirmed:Boolean=true,gap:String="complete")=Period(start,end,confirmed,gap)
 fun cmd(record:String,op:Int,expected:Int,action:String,p:Period?=null,scope:String=a)=Command(scope,record,id(op),expected,action,p,if(action=="create") "" else "synthetic correction")
 fun reject(wanted:String,bk:Ledger,c:Command) {
   val before=bk.snapshot()
   val got=try{bk.apply(c,today);"accepted"}catch(e:Refused){e.code}
   checkEq(wanted,got);checkEq(before,bk.snapshot())
 }
 test("create-replay-is-idempotent"){val l=Ledger(a);val c=cmd(id(1),10,0,"create",row("2026-01-01"));checkEq(1,l.apply(c,today));checkEq(1,l.apply(c,today));checkEq(1,l.snapshot().first);reject("operation.conflict",l,c.copy(period=row("2026-01-02")))}
 test("wrong-scope-and-stable-identities"){val l=Ledger(a);reject("session.locked",l,cmd(id(1),10,0,"create",row("2026-01-01"),b));reject("input.invalid",l,cmd("bad",10,0,"create",row("2026-01-01")));reject("input.invalid",l,cmd(id(1),10,0,"create",row("2026-01-01")).copy(operation="bad"))}
 test("inclusive-nonoverlap"){val l=Ledger(a);l.apply(cmd(id(1),10,0,"create",row("2026-01-01","2026-01-03")),today);reject("record.stateConflict",l,cmd(id(2),11,0,"create",row("2026-01-03")));checkEq(1,l.apply(cmd(id(2),11,0,"create",row("2026-01-04")),today))}
 test("open-period-conflicts"){val l=Ledger(a);l.apply(cmd(id(1),10,0,"create",row("2026-01-01",null)),today);reject("record.stateConflict",l,cmd(id(2),11,0,"create",row("2026-12-01")))}
 test("edit-cas-and-noop"){val l=Ledger(a);val p=row("2026-01-01");l.apply(cmd(id(1),10,0,"create",p),today);reject("record.revisionConflict",l,cmd(id(1),11,0,"edit",row("2026-01-02")));reject("input.invalid",l,cmd(id(1),11,1,"edit",p));checkEq(2,l.apply(cmd(id(1),11,1,"edit",row("2026-01-02")),today))}
 test("void-restore-rechecks-overlap"){val l=Ledger(a);val p=row("2026-01-01");l.apply(cmd(id(1),10,0,"create",p),today);checkEq(2,l.apply(cmd(id(1),11,1,"void"),today));checkEq(0,l.activeCount());l.apply(cmd(id(2),12,0,"create",p),today);reject("record.stateConflict",l,cmd(id(1),13,2,"restore"));l.apply(cmd(id(2),14,1,"void"),today);checkEq(3,l.apply(cmd(id(1),13,2,"restore"),today));checkEq(1,l.activeCount());checkEq(5,l.snapshot().first)}
 test("invalid-state"){val l=Ledger(a);reject("record.stateConflict",l,cmd(id(1),11,0,"void"));l.apply(cmd(id(1),10,0,"create",row("2026-01-01")),today);reject("record.stateConflict",l,cmd(id(1),11,1,"restore"))}
 test("date-language-and-cutoff"){val l=Ledger(a);for(bad in listOf("0000-01-01","2026-02-29","2026-01-1","２０２６-01-01","2027-01-01"))reject("input.invalid",l,cmd(id(1),10,0,"create",row(bad)));reject("input.invalid",l,cmd(id(1),10,0,"create",row("2026-01-02","2026-01-01")));reject("input.invalid",l,cmd(id(1),10,0,"create",row("2026-01-01","2027-01-01")))}
 test("metadata-preserves-confirmation-and-null"){val l=Ledger(a);val p=row("2026-01-01",null,false,"missing");l.apply(cmd(id(1),10,0,"create",p),today);checkEq(p,l.snapshot().second.single().period)}
 test("invalid-metadata-never-mutates"){val l=Ledger(a);for(p in listOf(row("2026-01-01",gap="unknown"),row("2026-01-01").copy(notes="a".repeat(1001)),row("2026-01-01").copy(summary="\u0000")))reject("input.invalid",l,cmd(id(1),10,0,"create",p));reject("input.invalid",l,cmd(id(1),10,0,"create",row("2026-01-01")).copy(reason="not allowed"))}
 test("action-shape-and-disabled-links"){val l=Ledger(a);reject("input.invalid",l,cmd(id(1),10,0,"create"));reject("input.invalid",l,cmd(id(1),10,0,"link"));l.apply(cmd(id(1),10,0,"create",row("2026-01-01")),today);reject("input.invalid",l,cmd(id(1),11,1,"void",row("2026-01-01")));reject("input.invalid",l,cmd(id(1),11,1,"edit",row("2026-01-02")).copy(reason=" "))}
 test("operation-shared-between-records"){val l=Ledger(a);l.apply(cmd(id(1),10,0,"create",row("2026-01-01")),today);reject("operation.conflict",l,cmd(id(2),10,0,"create",row("2026-01-02")))}
 System.err.println("KOTLIN passed=$passed failed=$failed")
 check(failed==0)
}
