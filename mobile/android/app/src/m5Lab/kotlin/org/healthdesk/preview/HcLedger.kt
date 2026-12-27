package org.healthdesk.preview

import java.util.concurrent.Callable
import androidx.sqlite.db.SupportSQLiteDatabase

internal fun memberSourceStore(database:MemberDatabase,space:String,slot:Slot)=
    HcLedger(database,space,slot)

/** Additive lab-only tables inside this member's existing Room SQLCipher transaction.
 * No change to the v6 manual entities, schema hash, keys or outbox. */
internal class HcLedger(private val room:MemberDatabase,private val space:String,private val slot:Slot) {
    private val db:SupportSQLiteDatabase get() {
        check(slot==Slot.A && room.members().read().spaceId==space)
        return room.openHelper.writableDatabase
    }

    fun cursor(source:String):WeightCursor? {
        val sql=db
        if(!sql.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='hc_cursor'").use { it.moveToFirst() })
            return null
        return sql.query("SELECT scope,token,page,delta,serial,rebuilt FROM hc_cursor WHERE source=?",arrayOf(source)).use {
            if(!it.moveToFirst()) null else WeightCursor(it.getString(0),it.getString(1),
                if(it.isNull(2)) null else it.getInt(2),it.getInt(3),it.getString(4),Rebuild.entries[it.getInt(5)])
        }
    }

    fun write(source:String,expected:WeightCursor?,next:WeightCursor,firstPage:Boolean,
              rows:List<Triple<HcWeight,String,String?>>,validate:()->Unit) {
        room.runInTransaction(Callable {
            val sql=db
            if(cursor(source)!=expected) refuse("operation.conflict")
            sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_cursor(source TEXT PRIMARY KEY,scope TEXT NOT NULL,
                token TEXT NOT NULL,page INTEGER,delta INTEGER NOT NULL,serial TEXT NOT NULL,rebuilt INTEGER NOT NULL)""")
            sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_event(source TEXT NOT NULL,origin TEXT NOT NULL,
                record TEXT NOT NULL,revision INTEGER,raw TEXT NOT NULL,state TEXT NOT NULL,
                PRIMARY KEY(source,origin,record,raw,state))""")
            sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_head(source TEXT NOT NULL,origin TEXT NOT NULL,
                record TEXT NOT NULL,revision INTEGER,raw TEXT NOT NULL,deleted INTEGER NOT NULL,
                PRIMARY KEY(source,origin,record))""")
            sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_seen(source TEXT NOT NULL,origin TEXT NOT NULL,
                record TEXT NOT NULL,tag TEXT NOT NULL,PRIMARY KEY(source,origin,record,tag))""")
            if(firstPage)
                sql.execSQL("DELETE FROM hc_seen WHERE source=?",arrayOf(source))
            for((row,raw,issue) in rows) {
                val identity=arrayOf(source,row.origin,row.id)
                // A newer head cannot resolve an earlier review. Only re-project
                // the exact event seen again in this authorized window.
                sql.execSQL("""INSERT OR IGNORE INTO hc_seen
                    SELECT source,origin,record,raw FROM hc_event
                    WHERE source=? AND origin=? AND record=? AND raw=? AND state NOT IN ('active','deleted')""",
                    arrayOf(source,row.origin,row.id,raw))
                val state=issue ?: sql.query("""SELECT revision,raw,deleted FROM hc_head
                    WHERE source=? AND origin=? AND record=?""",identity).use { head ->
                    when {
                        !head.moveToFirst() -> if(row.deleted) "deleted" else "active"
                        head.getString(1)==raw -> "same"
                        head.getInt(2)==1 -> "retired"
                        row.deleted && row.version!=null && !head.isNull(0) && row.version<head.getLong(0) -> "old-delete"
                        row.deleted -> "deleted"
                        row.version==null || head.isNull(0) -> "unknown"
                        row.version==head.getLong(0) -> "conflict"
                        row.version<head.getLong(0) -> "stale"
                        else -> "active"
                    }
                }
                if(state!="stale" && state!="retired") {
                    val tag=if(state in setOf("active","deleted","same")) "" else raw
                    sql.execSQL("INSERT OR IGNORE INTO hc_seen VALUES(?,?,?,?)",arrayOf(source,row.origin,row.id,tag))
                }
                if(state=="same" || state=="stale" || state=="retired") continue
                sql.execSQL("INSERT OR IGNORE INTO hc_event VALUES(?,?,?,?,?,?)",
                    arrayOf(source,row.origin,row.id,row.version,raw,state))
                if(state=="active" || state=="deleted")
                    sql.execSQL("INSERT OR REPLACE INTO hc_head VALUES(?,?,?,?,?,?)",
                        arrayOf(source,row.origin,row.id,row.version,raw,if(row.deleted) 1 else 0))
            }
            sql.execSQL("INSERT OR REPLACE INTO hc_cursor VALUES(?,?,?,?,?,?,?)",
                arrayOf(source,next.scope,next.token,next.page,next.change,next.serial,next.reason.ordinal))
            validate()
        })
    }

    fun progress(source:String,pages:Int,gap:Boolean,rebuilt:Boolean):HcProgress =
        db.query("""SELECT count(*)-coalesce(sum(deleted),0),coalesce(sum(deleted),0),
            (SELECT count(*) FROM hc_seen WHERE source=? AND length(tag)>0)
            FROM hc_head JOIN hc_seen USING(source,origin,record) WHERE source=? AND length(tag)=0""",arrayOf(source,source)).use {
            check(it.moveToFirst())
            HcProgress(it.getInt(0),it.getInt(1),it.getInt(2),pages,gap,rebuilt)
        }
}
