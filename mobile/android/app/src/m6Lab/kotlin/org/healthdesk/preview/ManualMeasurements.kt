package org.healthdesk.preview

import android.database.Cursor
import java.time.LocalDate
import java.util.concurrent.Callable

internal enum class Metric(val unit:String,val scenes:List<String>) {
    bp("mmHg",listOf("unknown","left","right")),
    pulse("bpm",listOf("")),
    glucose("mmol/L",listOf("fasting","after","unknown")),
    temp("°C",listOf("unknown","axilla","oral","ear","forehead","rectal"))
}

internal data class ManualInput(val kind:Metric,val value:String,val second:String,val scene:String,
    val note:String,val day:String,val time:String,val zone:String,val offset:Int?) {
    fun normalized():ManualInput {
        if(!measurementDecimal.matches(value) || scene !in kind.scenes ||
            (if(kind==Metric.bp) !measurementDecimal.matches(second) else second.isNotEmpty()) ||
            !validText(note) || zone.length !in 1..96) refuse("input.invalid")
        val minutes=measurementTime(day,time,zone,offset).third.totalSeconds/60
        if(minutes !in -840..840) refuse("input.invalid")
        return copy(offset=minutes)
    }
    val label get()=value+(if(second.isEmpty()) "" else " / $second")+" "+kind.unit
}

private fun validText(text:String)=text.codePointCount(0,text.length)<=500 && '\u0000' !in text &&
    text.toByteArray().toString(Charsets.UTF_8)==text

internal enum class ManualAction { ADD, EDIT, VOID, RESTORE }

internal data class ManualChange(val input:ManualInput,val space:String,val record:String=newId(),val parent:String?=null,
    val action:ManualAction=ManualAction.ADD,val reason:String="",val operation:String=newId())

internal data class ManualVersion(val change:ManualChange,val source:String,val saved:Long) {
    val record get()=change.record
    val input get()=change.input
    val voided get()=change.action==ManualAction.VOID
    fun next(action:ManualAction,reason:String,input:ManualInput=this.input)=
        ManualChange(input,change.space,record,change.operation,action,reason)
}

internal fun manualDays(rows:List<ManualVersion>,kind:Metric,scene:String,end:LocalDate,days:Int):List<List<ManualVersion>> {
    require(days in 1..90 && scene in kind.scenes)
    val groups=rows.filter { !it.voided && it.input.kind==kind && it.input.scene==scene }
        .sortedByDescending { row ->
            val f=row.input
            java.time.LocalTime.parse(f.time).toSecondOfDay()/60-checkNotNull(f.offset)
        }
        .groupBy { LocalDate.parse(it.input.day) }
    return List(days) { groups[end.minusDays(days-1L-it)].orEmpty() }
}

internal fun measurementStore(room:MemberDatabase,space:String,slot:Slot)=ManualStore(room,space,slot)

/** Append-only M6 debug tables on the existing member Room connection.
 * The operation UUID is also the revision ID. No batch, provider or outbox. */
internal class ManualStore(private val room:MemberDatabase,private val space:String,slot:Slot) {
    val motion by lazy { MotionStore(room,space,slot) }
    val sleep by lazy { ManualSleepStore(room,space,slot) }
    val care by lazy { CareStore(room,space,slot,this) }
    val cycles by lazy { CycleRepository(room,space,slot) }
    val oral by lazy { OralRepository(room,space,slot) }
    val life by lazy { LifeRepository(room,space,slot) }
    val meals by lazy { MealRepository(room,space,slot) }
    val episodes by lazy { EpisodeRepository(room,space,slot) }
    val reports by lazy { ReportSession(room,space,slot) }
    val encounters by lazy { EncounterRepository(room,space,slot) }
    private val source=if(slot==Slot.A) "SELF_MANUAL" else "CAREGIVER_MANUAL"
    private val db get()=room.openHelper.writableDatabase
    private fun exists():Boolean {
        check(room.members().read().spaceId==space)
        return db.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='manual_revision'").use { it.moveToFirst() }
    }

    private fun Cursor.version():ManualVersion {
        fun text(key:String)=getString(getColumnIndexOrThrow(key))
        val kind=Metric.valueOf(text("kind"))
        check(text("space")==space && text("source")==source && text("unit")==kind.unit)
        val fields=ManualInput(kind,text("reading"),text("second"),text("scene"),text("note"),
            text("day"),text("clock"),text("zone"),text("offset").toInt())
        val cmd=ManualChange(fields,space,text("record"),getString(getColumnIndexOrThrow("parent")),
            ManualAction.valueOf(text("action")),text("reason"),text("operation"))
        return ManualVersion(cmd,source,text("saved").toLong())
    }

    private fun query(sql:String,vararg args:String):List<ManualVersion> {
        if(!exists()) return emptyList()
        return db.query(sql,arrayOf(space,*args)).use { c ->
            buildList { while(c.moveToNext()) add(c.version()) }
        }
    }

    fun history(record:String)=query("SELECT * FROM manual_revision WHERE space=? AND record=? ORDER BY seq DESC",record)

    fun rows(kind:Metric,from:LocalDate,to:LocalDate):List<ManualVersion> {
        if(to<from || to.toEpochDay()-from.toEpochDay() !in 0..89) refuse("input.invalid")
        return query("""SELECT r.* FROM manual_revision r WHERE space=? AND kind=? AND day BETWEEN ? AND ?
            AND NOT EXISTS(SELECT 1 FROM manual_revision n WHERE n.parent=r.operation)
            ORDER BY day DESC,instant DESC,seq DESC""",kind.name,from.toString(),to.toString())
    }

    fun change(request:ManualChange,live:()->Boolean):ManualVersion {
        if(request.space!=space || !live()) refuse("session.locked")
        val cmd=request.copy(input=request.input.normalized())
        val f=cmd.input
        if(!validText(cmd.reason) || (cmd.action!=ManualAction.ADD && cmd.reason.isBlank()) ||
            listOfNotNull(cmd.operation,cmd.record,cmd.parent).any { !it.matches(Regex("[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}")) })
            refuse("input.invalid")
        val instant=LocalDate.parse(f.day).atTime(java.time.LocalTime.parse(f.time))
            .toEpochSecond(java.time.ZoneOffset.ofTotalSeconds(checkNotNull(f.offset)*60))
        return room.runInTransaction(Callable {
            val prior=query("SELECT * FROM manual_revision WHERE space=? AND operation=?",cmd.operation).singleOrNull()
            if(prior!=null) {
                if(prior.change!=cmd) refuse("operation.conflict")
                if(request.space!=space || !live()) refuse("session.locked")
                return@Callable prior
            }
            val head=query("SELECT * FROM manual_revision WHERE space=? AND record=? ORDER BY seq DESC LIMIT 1",cmd.record).singleOrNull()
            if(cmd.action==ManualAction.ADD) {
                if(head!=null || cmd.parent!=null) refuse("operation.conflict")
            } else if(head==null || head.change.operation!=cmd.parent || head.input.kind!=f.kind ||
                head.voided!=(cmd.action==ManualAction.RESTORE) ||
                (cmd.action!=ManualAction.EDIT && head.input!=f)) refuse("operation.conflict")
            if(!exists()) {
                db.execSQL("""CREATE TABLE manual_revision(seq INTEGER PRIMARY KEY,space TEXT NOT NULL,
                    record TEXT NOT NULL,operation TEXT NOT NULL UNIQUE,parent TEXT UNIQUE,action TEXT NOT NULL,
                    reason TEXT NOT NULL,source TEXT NOT NULL,kind TEXT NOT NULL,unit TEXT NOT NULL,
                    reading TEXT NOT NULL,second TEXT NOT NULL,scene TEXT NOT NULL,note TEXT NOT NULL,
                    day TEXT NOT NULL,clock TEXT NOT NULL,zone TEXT NOT NULL,offset INTEGER NOT NULL,
                    instant INTEGER NOT NULL,saved INTEGER NOT NULL)""")
                db.execSQL("CREATE INDEX manual_record ON manual_revision(space,record,seq)")
                db.execSQL("CREATE INDEX manual_time ON manual_revision(space,kind,day,instant)")
            }
            val saved=System.currentTimeMillis()
            db.execSQL("INSERT INTO manual_revision VALUES(NULL,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
                arrayOf(space,cmd.record,cmd.operation,cmd.parent,cmd.action.name,cmd.reason,source,f.kind.name,
                    f.kind.unit,f.value,f.second,f.scene,f.note,f.day,f.time,f.zone,f.offset,instant,saved))
            if(request.space!=space || !live()) refuse("session.locked")
            ManualVersion(cmd,source,saved)
        })
    }
}
