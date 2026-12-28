package org.healthdesk.preview

import android.database.Cursor
import java.time.LocalDate
import java.util.concurrent.Callable

/** Both manual domains use one append-only journal in the unlocked member's SQLCipher DB.
 * A record cannot change domains. The operation UUID is also the revision ID. */
internal class MotionStore(private val room:MemberDatabase,private val space:String,slot:Slot) {
    private val source=if(slot==Slot.A) "SELF_MANUAL" else "CAREGIVER_MANUAL"
    private val db get()=room.openHelper.writableDatabase
    private fun exists():Boolean {
        check(room.members().read().spaceId==space)
        return db.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='manual_motion_revision'").use { it.moveToFirst() }
    }
    private fun schema() {
        db.execSQL("""CREATE TABLE manual_motion_revision(
            seq INTEGER PRIMARY KEY, space TEXT NOT NULL, record TEXT NOT NULL, operation TEXT NOT NULL UNIQUE,
            parent TEXT UNIQUE, action TEXT NOT NULL, reason TEXT NOT NULL, source TEXT NOT NULL, saved INTEGER NOT NULL,
            card TEXT NOT NULL, note TEXT NOT NULL, sday TEXT NOT NULL, sclock TEXT NOT NULL, zone TEXT NOT NULL,
            soffset INTEGER NOT NULL, eday TEXT, eclock TEXT, eoffset INTEGER,
            sport TEXT, effort TEXT, distance_km TEXT, steps TEXT,
            model TEXT, height_cm TEXT, chest_cm TEXT, waist_cm TEXT, hips_cm TEXT,
            since INTEGER NOT NULL, until INTEGER, last_day TEXT NOT NULL, parts TEXT NOT NULL)""")
        db.execSQL("CREATE INDEX motion_history ON manual_motion_revision(space,record,seq)")
        db.execSQL("CREATE INDEX motion_days ON manual_motion_revision(space,card,sday,last_day)")
        db.execSQL("CREATE INDEX motion_overlap ON manual_motion_revision(space,card,since)")
    }
    private fun Cursor.read():MotionVersion {
        fun str(k:String)=getString(getColumnIndexOrThrow(k))
        fun clock(k:String)=SleepClock(str(k+"day"),str(k+"clock"),str("zone"),str(k+"offset").toInt())
        check(str("space")==space && str("source")==source)
        val fields=when(CardId.valueOf(str("card"))) {
            CardId.activity -> Workout(clock("s"),clock("e"),Sport.valueOf(str("sport")),Effort.valueOf(str("effort")),
                str("distance_km"),str("steps"),str("note"))
            CardId.bodySize -> Dimensions(clock("s"),Model.valueOf(str("model")),str("height_cm"),
                str("chest_cm"),str("waist_cm"),str("hips_cm"),str("note"))
            else -> refuse("storage.failed")
        }
        val cmd=MotionChange(fields,space,str("record"),getString(getColumnIndexOrThrow("parent")),
            ManualAction.valueOf(str("action")),str("reason"),str("operation"))
        val parts=str("parts").split(',').map { item ->
            val (date,minutes,offset)=item.split(':')
            DayPart(LocalDate.parse(date),minutes.toLong(),offset.toInt())
        }
        return MotionVersion(cmd,source,str("saved").toLong(),parts)
    }
    private fun query(where:String,vararg args:String):List<MotionVersion> {
        if(!exists()) return emptyList()
        return db.query("SELECT r.* FROM manual_motion_revision r WHERE space=? AND "+where,arrayOf(space,*args)).use { c ->
            buildList { while(c.moveToNext()) add(c.read()) }
        }
    }
    private val latest="NOT EXISTS (SELECT 1 FROM manual_motion_revision n WHERE n.parent=r.operation)"
    fun history(record:String)=query("record=? ORDER BY seq DESC",record)
    fun rows(card:CardId,from:LocalDate,to:LocalDate):List<MotionVersion> {
        if(card !in motionCards || to.toEpochDay()-from.toEpochDay() !in 0L..89L) refuse("input.invalid")
        return query("card=? AND sday<=? AND last_day>=? AND "+latest+" ORDER BY since DESC,seq DESC",
            card.name,to.toString(),from.toString()).filter { it.parts.any { p -> p.date in from..to } }
    }
    fun change(request:MotionChange,live:()->Boolean):MotionVersion {
        if(request.space!=space || !live()) refuse("session.locked")
        if(!manualText(request.reason,200) || request.reason.any(Char::isISOControl) ||
            (if(request.action==ManualAction.ADD) request.reason.isNotEmpty() else request.reason.isBlank()) ||
            listOfNotNull(request.record,request.operation,request.parent).any { !manualIdentity.matches(it) })
            refuse("input.invalid")
        val replacing=request.action==ManualAction.ADD || request.action==ManualAction.EDIT
        val fields=if(replacing) request.input.checked() else request.input
        val cmd=request.copy(input=fields)
        val w=fields as? Workout
        val d=fields as? Dimensions
        val a=fields.start
        val b=w?.end
        val allocation=if(!replacing) null else w?.split() ?: listOf(DayPart(LocalDate.parse(a.day),0,checkNotNull(a.offset)))
        return room.runInTransaction(Callable {
            val old=query("operation=?",cmd.operation).singleOrNull()
            if(old!=null) {
                if(old.change!=cmd) refuse("operation.conflict")
                if(!live()) refuse("session.locked")
                return@Callable old
            }
            val head=query("record=? ORDER BY seq DESC LIMIT 1",cmd.record).singleOrNull()
            if(cmd.action==ManualAction.ADD) {
                if(head!=null || cmd.parent!=null) refuse("record.revisionConflict")
            } else {
                if(head==null || cmd.parent!=head.change.operation || fields.card!=head.input.card ||
                    head.voided!=(cmd.action==ManualAction.RESTORE) || !replacing && fields!=head.input)
                    refuse("record.revisionConflict")
                if(replacing && fields==head.input) refuse("input.invalid")
            }
            val parts=allocation ?: checkNotNull(head).parts
            val since=a.epochMinute()
            val until=b?.epochMinute()
            if(!exists()) schema()
            if(w!=null && cmd.action!=ManualAction.VOID && db.query(
                "SELECT 1 FROM manual_motion_revision r WHERE space=? AND card=? AND record!=? "+
                "AND action!='VOID' AND since<? AND until>? AND "+latest+" LIMIT 1",
                arrayOf(space,fields.card.name,cmd.record,until,since)).use { it.moveToFirst() })
                refuse("activity.overlap")
            val saved=System.currentTimeMillis()
            val values=arrayOf(space,cmd.record,cmd.operation,cmd.parent,cmd.action.name,cmd.reason,source,saved,
                fields.card.name,fields.note,a.day,a.time,a.zone,a.offset,b?.day,b?.time,b?.offset,
                w?.kind?.name,w?.effort?.name,w?.distance,w?.steps,d?.model?.name,d?.height,d?.chest,d?.waist,d?.hips,
                since,until,parts.last().date.toString(),parts.joinToString(",") { "${it.date}:${it.minutes}:${it.offset}" })
            db.execSQL("INSERT INTO manual_motion_revision VALUES(NULL,"+values.joinToString(",") { "?" }+")",values)
            if(!live()) refuse("session.locked")
            MotionVersion(cmd,source,saved,parts)
        })
    }
}
