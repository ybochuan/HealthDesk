package org.healthdesk.preview

import android.database.Cursor
import java.time.LocalDate
import java.time.ZoneId
import java.time.ZoneOffset
import java.util.concurrent.Callable
import org.healthdesk.contract.SleepAssessment
import org.healthdesk.contract.SleepMoment
import org.healthdesk.contract.SleepRules

internal enum class SleepKind { NIGHT, NAP }

/** The offset is input, not a reconstruction using the device zone at read time. */
internal data class SleepClock(val day:String,val time:String,val zone:String,val offset:Int?) {
    fun resolved():Pair<SleepClock,SleepMoment> {
        if(zone.length>96 || zone.isNotEmpty() && zone !in ZoneId.getAvailableZoneIds() ||
            offset!=null && offset !in -840..840) refuse("input.invalid")
        val resolver=zone.ifEmpty {
            ZoneOffset.ofTotalSeconds((offset ?: refuse("input.invalid"))*60).id
        }
        val (d,t,o)=measurementTime(day,time,resolver,offset)
        val minutes=o.totalSeconds/60
        if(minutes !in -840..840) refuse("input.invalid")
        return copy(offset=minutes) to SleepMoment(d.atTime(t).toInstant(o),minutes,zone.ifEmpty { null })
    }
}

internal data class SleepInput(val kind:SleepKind,val start:SleepClock,val end:SleepClock,val note:String) {
    fun checked():Pair<SleepInput,SleepAssessment.Valid> {
        if(!manualText(note,500)) refuse("input.invalid")
        val a=start.resolved()
        val b=end.resolved()
        val result=SleepRules.evaluate(a.second,b.second,null) as? SleepAssessment.Valid ?: refuse("input.invalid")
        check(result.wakeDate?.toString()==end.day && result.netAsleepMillis==null)
        return copy(start=a.first,end=b.first) to result
    }
}
internal fun manualText(s:String,max:Int)=s.codePointCount(0,s.length)<=max && '\u0000' !in s &&
    s.toByteArray().toString(Charsets.UTF_8)==s
internal val manualIdentity=Regex("[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}")

internal data class SleepChange(val input:SleepInput,val space:String,val record:String=newId(),
    val parent:String?=null,val action:ManualAction=ManualAction.ADD,val reason:String="",val operation:String=newId())
internal data class SleepVersion(val change:SleepChange,val source:String,val saved:Long,val spanMinutes:Long) {
    val record get()=change.record
    val input get()=change.input
    val voided get()=change.action==ManualAction.VOID
    fun next(action:ManualAction,reason:String,input:SleepInput=this.input)=
        SleepChange(input,change.space,record,change.operation,action,reason)
}

/** Missing days stay empty; night and nap can be inspected separately; spans are never net sleep. */
internal fun sleepDays(rows:List<SleepVersion>,end:LocalDate,count:Int):List<List<SleepVersion>> {
    require(count in 1..90)
    val byDay=rows.filterNot { it.voided }.groupBy { LocalDate.parse(it.input.end.day) }
    return List(count) { byDay[end.minusDays(count-1L-it)].orEmpty() }
}

internal class ManualSleepStore(private val room:MemberDatabase,private val space:String,slot:Slot) {
    private val source=if(slot==Slot.A) "SELF_MANUAL" else "CAREGIVER_MANUAL"
    private val db get()=room.openHelper.writableDatabase
    private fun exists():Boolean {
        check(room.members().read().spaceId==space)
        return db.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='manual_sleep_revision'").use { it.moveToFirst() }
    }
    private fun schema() {
        db.execSQL("""CREATE TABLE manual_sleep_revision(seq INTEGER PRIMARY KEY,space TEXT NOT NULL,
            record TEXT NOT NULL,operation TEXT NOT NULL UNIQUE,parent TEXT UNIQUE,action TEXT NOT NULL,
            reason TEXT NOT NULL,source TEXT NOT NULL,kind TEXT NOT NULL,note TEXT NOT NULL,
            sday TEXT NOT NULL,sclock TEXT NOT NULL,szone TEXT NOT NULL,soffset INTEGER NOT NULL,
            eday TEXT NOT NULL,eclock TEXT NOT NULL,ezone TEXT NOT NULL,eoffset INTEGER NOT NULL,
            since INTEGER NOT NULL,until INTEGER NOT NULL,saved INTEGER NOT NULL)""")
        db.execSQL("CREATE INDEX manual_sleep_history ON manual_sleep_revision(space,record,seq)")
        db.execSQL("CREATE INDEX manual_sleep_days ON manual_sleep_revision(space,eday,until)")
        db.execSQL("CREATE INDEX manual_sleep_start ON manual_sleep_revision(space,since)")
    }
    private fun Cursor.read():SleepVersion {
        fun text(k:String)=getString(getColumnIndexOrThrow(k))
        fun clock(k:String)=SleepClock(text(k+"day"),text(k+"clock"),text(k+"zone"),text(k+"offset").toInt())
        check(text("space")==space && text("source")==source)
        val f=SleepInput(SleepKind.valueOf(text("kind")),clock("s"),clock("e"),text("note"))
        val cmd=SleepChange(f,space,text("record"),getString(getColumnIndexOrThrow("parent")),ManualAction.valueOf(text("action")),text("reason"),text("operation"))
        return SleepVersion(cmd,source,text("saved").toLong(),(text("until").toLong()-text("since").toLong())/60000)
    }
    private fun query(sql:String,vararg args:String):List<SleepVersion> {
        if(!exists()) return emptyList()
        return db.query(sql,arrayOf(space,*args)).use { c -> buildList { while(c.moveToNext()) add(c.read()) } }
    }
    fun history(record:String)=query("SELECT * FROM manual_sleep_revision WHERE space=? AND record=? ORDER BY seq DESC",record)
    private val latest="NOT EXISTS (SELECT 1 FROM manual_sleep_revision n WHERE n.parent=r.operation)"
    fun rows(from:LocalDate,to:LocalDate):List<SleepVersion> {
        if(to.toEpochDay()-from.toEpochDay() !in 0L..89L) refuse("input.invalid")
        return query("SELECT r.* FROM manual_sleep_revision r WHERE space=? AND eday BETWEEN ? AND ? AND "+latest+
            " ORDER BY eday DESC,until DESC,seq DESC",from.toString(),to.toString())
    }
    fun change(request:SleepChange,live:()->Boolean):SleepVersion {
        if(request.space!=space || !live()) refuse("session.locked")
        val (fields,assessment)=request.input.checked()
        val cmd=request.copy(input=fields)
        if(!manualText(cmd.reason,200) || cmd.reason.any(Char::isISOControl) ||
            (if(cmd.action==ManualAction.ADD) cmd.reason.isNotEmpty() else cmd.reason.isBlank()) ||
            listOfNotNull(cmd.record,cmd.operation,cmd.parent).any { !manualIdentity.matches(it) }) refuse("input.invalid")
        val since=fields.start.resolved().second.instant.toEpochMilli()
        val until=fields.end.resolved().second.instant.toEpochMilli()
        return room.runInTransaction(Callable {
            val op=query("SELECT * FROM manual_sleep_revision WHERE space=? AND operation=?",cmd.operation).singleOrNull()
            if(op!=null) {
                if(op.change!=cmd) refuse("operation.conflict")
                if(!live()) refuse("session.locked")
                return@Callable op
            }
            val head=query("SELECT * FROM manual_sleep_revision WHERE space=? AND record=? ORDER BY seq DESC LIMIT 1",cmd.record).singleOrNull()
            if(cmd.action==ManualAction.ADD) {
                if(head!=null || cmd.parent!=null) refuse("operation.conflict")
            } else {
                if(head==null || cmd.parent!=head.change.operation || head.voided!=(cmd.action==ManualAction.RESTORE) ||
                    (cmd.action!=ManualAction.EDIT && head.input!=fields)) refuse("operation.conflict")
                if(cmd.action==ManualAction.EDIT && head.input==fields) refuse("input.invalid")
            }
            if(!exists()) schema()
            // Existing live intervals are disjoint; only the nearest start preceding the proposed end
            // can overlap. The single shared rule decides even when the two endpoints touch.
            if(cmd.action!=ManualAction.VOID && db.query("SELECT since,until FROM manual_sleep_revision r WHERE space=? AND record!=? "+
                "AND action!='VOID' AND since<? AND "+latest+" ORDER BY since DESC LIMIT 1",arrayOf(space,cmd.record,until)).use { c ->
                    c.moveToFirst() && SleepRules.overlaps(java.time.Instant.ofEpochMilli(since),java.time.Instant.ofEpochMilli(until),
                        java.time.Instant.ofEpochMilli(c.getLong(0)),java.time.Instant.ofEpochMilli(c.getLong(1)))
                }) refuse("sleep.overlap")
            val saved=System.currentTimeMillis()
            val a=fields.start;val b=fields.end
            db.execSQL("INSERT INTO manual_sleep_revision VALUES(NULL,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                arrayOf(space,cmd.record,cmd.operation,cmd.parent,cmd.action.name,cmd.reason,source,fields.kind.name,fields.note,
                    a.day,a.time,a.zone,a.offset,b.day,b.time,b.zone,b.offset,since,until,saved))
            if(!live()) refuse("session.locked")
            SleepVersion(cmd,source,saved,assessment.elapsedMillis/60000L)
        })
    }
}
