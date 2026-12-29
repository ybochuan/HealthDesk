// Host-only signatures and in-memory rows. No SQL, authorization, rendering or rollback.
package org.healthdesk.preview
import org.healthdesk.care.*
import org.healthdesk.contract.Failure
fun ErrorText(f:Failure?){}
fun LocalField(value:String,label:String,max:Int,enabled:Boolean,update:(String)->Unit){}
fun FilterOption(label:String,selected:Boolean,enabled:Boolean,choose:()->Unit){}
fun newId()=java.util.UUID.randomUUID().toString()
class LocalFailure(val failure:Failure):RuntimeException()
class CareController {
 var j=CareJournal(newId(),CareSource.SELF_MANUAL)
 fun medications(cb:(Result<MedicationWorkspace>)->Unit)=cb(Result.success(MedicationWorkspace(j.book)))
 fun change(r:CareEdit,cb:(Result<CareVersion>)->Unit) {
   cb(runCatching {
    try { j=j.appendForLocalWrite(CareEvent.Record(r,j.source,java.time.Instant.EPOCH,emptySet())) }
    catch(e:CareRejection){ throw LocalFailure(Failure.local(e.code)) }
    j.book.revisions.last()
   })
 }
}
fun medicationSmoke(){
 val c=CareController()
 val s=MedicationState(c)
 s.show()
 s.begin(CareAction.ADD,true)
 s.draft!!.apply {time="12:00";name="sample"}
 s.save()
 check(s.view!!.definitions==1 && s.view!!.records.isEmpty())
 s.back()
 s.begin(CareAction.ADD,false)
 s.draft!!.apply {time="01:30";name="sample";day="2026-11-01";zone="America/New_York"}
 s.save()
 check(s.failure!!.definition.code=="input.invalid" && c.j.events.size==1)
 s.draft!!.offset="-05:00"
 s.save()
 check((s.view!!.records.single().value as MedicationFact).adherence==Adherence.UNKNOWN)
 for(a in listOf(CareAction.EDIT,CareAction.VOID,CareAction.RESTORE)){
   s.begin(a,false)
   s.draft!!.apply {reason="sample"; adherence=Adherence.NO}
   s.save()
   check(s.failure==null)
 }
 check(c.j.events.size==5 && !s.view!!.records.single().voided)
 s.begin(CareAction.VOID,false)
 s.draft!!.reason="sample"
 c.change(c.j.book.revisions.first().edit.copy(record=newId(),operation=newId(),expected=5)){}
 s.save()
 check(s.failure!!.definition.code=="record.revisionConflict" && s.view==null && s.draft==null)
 s.show();s.back()
 check(!s.open && s.view==null)
 println("state host checks OK")
}
fun refuse(code:String):Nothing=throw LocalFailure(Failure.local(code))
enum class Slot { A,B }
class FakeDb(val spaceId:String) {
 val rows=mutableListOf<Array<out Any>>()
 fun execSQL(q:String,args:Array<out Any>?=null) { if(args!=null) rows+=args }
 fun query(q:String)=Cursor(rows)
}
class Cursor(val rows:List<Array<out Any>>):AutoCloseable {
 var i=-1
 fun moveToNext()=++i<rows.size
 fun moveToFirst()=rows.isNotEmpty()
 fun getLong(n:Int)=if(n==0)(rows[i][0] as Int).toLong() else getBlob(4).size.toLong()
 fun getString(n:Int)=rows[i][n] as String
 fun getBlob(n:Int)=rows[i][3] as ByteArray
 override fun close(){}
}
class MemberDatabase(val writableDatabase:FakeDb) {
 val openHelper get()=this
 fun members()=this
 fun read()=writableDatabase
 fun <T> runInTransaction(work:java.util.concurrent.Callable<T>)=work.call()
}
internal class MemberGate(val cycles:CycleRepository) {
 val measurements get()=this
 fun live()=true
 fun <T> commit(block:()->T)=block()
 fun <T> experiment(epoch:Long,work:(MemberGate,MemberGate)->T,done:(Result<T>)->Unit)=done(runCatching {work(this,this)})
}
fun main() {
 medicationSmoke()
 val db=FakeDb(newId())
 val repo=CycleRepository(MemberDatabase(db),db.spaceId,Slot.A)
 val s=CycleState(CycleController(MemberGate(repo),1L))
 s.show()
 s.begin(CycleAction.CREATE)
 s.draft!!.start="2024-02-29"
 s.save()
 check(s.book!!.size==1 && !s.book!!.heads.single().period.confirmed)
 s.back()
 s.begin(CycleAction.CREATE)
 s.draft!!.start="2024-03-01"
 s.save()
 check(s.failure!!.definition.code=="record.stateConflict" && s.book==null)
 s.show();s.select(s.book!!.heads.single().edit.record)
 for(a in listOf(CycleAction.EDIT,CycleAction.VOID,CycleAction.RESTORE)){
    s.begin(a)
    s.draft!!.apply { reason="sample";end="2024-03-02" }
    s.save()
    check(s.failure==null)
 }
 check(repo.read {true}.size==4 && db.rows.size==4)
 s.back();s.back()
 check(!s.open && s.book==null && s.draft==null)
 println("cycle state and fake rows OK")
}
object R {object string {
const val b1_add_fact=1
const val b1_add_plan=1
const val b1_capacity=1
const val b1_create=1
const val b1_date=1
const val b1_dose=1
const val b1_edit=1
const val b1_end=1
const val b1_facts=1
const val b1_history=1
const val b1_name=1
const val b1_no=1
const val b1_off=1
const val b1_offset=1
const val b1_on=1
const val b1_plans=1
const val b1_reason=1
const val b1_restore=1
const val b1_save=1
const val b1_scope=1
const val b1_start=1
const val b1_time=1
const val b1_title=1
const val b1_unknown=1
const val b1_void=1
const val b1_yes=1
const val b1_zone=1
const val c1_average=1
const val c1_complete=1
const val c1_confirmed=1
const val c1_create=1
const val c1_days=1
const val c1_edit=1
const val c1_empty=1
const val c1_end=1
const val c1_gap=1
const val c1_history=1
const val c1_intervals=1
const val c1_missing=1
const val c1_notes=1
const val c1_open=1
const val c1_reason=1
const val c1_reload=1
const val c1_restore=1
const val c1_samples=1
const val c1_save=1
const val c1_scope=1
const val c1_start=1
const val c1_summary=1
const val c1_title=1
const val c1_uncertain=1
const val c1_unconfirmed=1
const val c1_unknown=1
const val c1_void=1
const val m6_follow_more=1
const val m6_follow_reload=1
const val weight_voided=1
}}
