package org.healthdesk.preview

import java.util.concurrent.Callable
import androidx.sqlite.db.SupportSQLiteDatabase
import org.healthdesk.contract.DailyStepAssessment
import org.healthdesk.contract.StepDayWindow
import org.json.JSONArray

internal data class HcSegment(val id:String,val raw:String?,val start:Long,val end:Long)

internal class HcCurrentSdkHead(val raw: String, val revision: Long?, val clientId: String?)

// Query an exact, currently visible official SDK head; never scan the historical journal for a value.
internal const val HC_CURRENT_SDK_HEAD = """SELECT h.raw,h.revision,i.client_id FROM hc_head h
    JOIN hc_seen v ON v.source=h.source AND v.origin=h.origin AND v.record=h.record AND v.tag=''
    JOIN hc_sdk_identity i ON i.source=h.source AND i.origin=h.origin AND i.record=h.record
    JOIN hc_cursor c ON c.source=h.source
    WHERE h.source=? AND h.origin=? AND h.record=? AND c.serial=? AND c.page IS NULL AND h.deleted=0
    AND EXISTS (SELECT 1 FROM hc_event e WHERE e.source=h.source AND e.origin=h.origin AND e.record=h.record
        AND e.revision IS h.revision AND e.raw=h.raw AND e.state='active')
    AND NOT EXISTS (SELECT 1 FROM hc_sdk_deleted d WHERE d.source=h.source AND d.record=h.record) LIMIT 1"""

internal fun memberSourceStore(database:MemberDatabase,space:String,slot:Slot)=
    HcLedger(database,space,slot)

/** Additive lab-only tables inside this member's existing Room SQLCipher transaction.
 * No change to the v6 manual entities, schema hash, keys or outbox. */
internal class HcLedger(private val room:MemberDatabase,private val space:String,private val slot:Slot) {
    private val db:SupportSQLiteDatabase get() {
        check(slot==Slot.A && room.members().read().spaceId==space)
        return room.openHelper.writableDatabase
    }

    // HcPlatform performs permission checks and holds the real member lease. No schema or write.
    fun currentSdkHead(kind:HcKind,origin:String,record:String,serial:String,
                       lease:MemberGate.ExperimentLease,verifyGrant:()->Unit):HcCurrentSdkHead? = lease.commit {
        verifyGrant()
        if(!lease.live()) refuse("session.locked")
        require(kind==HcKind.WEIGHT || kind==HcKind.SLEEP)
        val source=JSONArray(listOf(space,"android.hc.v1",kind.name)).toString()
        db.query(HC_CURRENT_SDK_HEAD,arrayOf(source,origin,record,serial)).use {
            if(!it.moveToFirst()) null else HcCurrentSdkHead(it.getString(0),
                if(it.isNull(1)) null else it.getLong(1),if(it.isNull(2)) null else it.getString(2))
        }.also {
            verifyGrant()
            if(!lease.live()) refuse("session.locked")
        }
    }

    fun cursor(source:String):HcCursor? {
        val sql=db
        if(!sql.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='hc_cursor'").use { it.moveToFirst() })
            return null
        return sql.query("SELECT scope,token,page,delta,serial,rebuilt FROM hc_cursor WHERE source=?",arrayOf(source)).use {
            if(!it.moveToFirst()) null else HcCursor(it.getString(0),it.getString(1),
                if(it.isNull(2)) null else it.getInt(2),it.getInt(3),it.getString(4),Rebuild.entries[it.getInt(5)])
        }
    }

    fun write(source:String,expected:HcCursor?,next:HcCursor,firstPage:Boolean,
              rows:List<HcPrepared>,windowStartMs:Long,windowEndMs:Long,
              deletions:List<String> = emptyList(), segments:List<HcSegment> = emptyList(),
              refreshDays:Boolean=false, excluded:Set<String> = emptySet(),
              stepSource:Boolean=false, validate:()->Unit) {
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

            // SDK deletion carries a type-scoped ID even if no raw fact was ever admitted.
            // Keep only that identity, independent from immutable event/head history.
            sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_sdk_deleted(source TEXT NOT NULL,
                record TEXT NOT NULL, PRIMARY KEY(source,record))""")
            sql.execSQL("""INSERT OR IGNORE INTO hc_sdk_deleted
                SELECT DISTINCT source,record FROM hc_event
                WHERE source=? AND raw='sdk-deletion' AND state='deleted'""",arrayOf(source))
            for(id in deletions.distinct()) {
                require(id.isNotBlank())
                sql.execSQL("INSERT OR IGNORE INTO hc_sdk_deleted VALUES(?,?)",arrayOf(source,id))
            }
            fun sdkDeleted(id:String)=sql.query("SELECT 1 FROM hc_sdk_deleted WHERE source=? AND record=?",
                arrayOf(source,id)).use { it.moveToFirst() }
            sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_sdk_identity(source TEXT NOT NULL,
                record TEXT NOT NULL, origin TEXT NOT NULL, client_id TEXT,
                PRIMARY KEY(source,record))""")
            fun identityConflict(item:HcPrepared):Boolean {
                val identity=item.sdkIdentity ?: return false
                val row=item.row
                val args=arrayOf(source,row.id)
                val anchor=sql.query("SELECT origin,client_id FROM hc_sdk_identity WHERE source=? AND record=?",args).use {
                    if(it.moveToFirst()) it.getString(0) to (if(it.isNull(1)) null else it.getString(1)) else null
                }
                val known=anchor ?: run {
                    // Recover exact prior SDK metadata without declaring
                    // unproved identity of an older accepted value.
                    val old=sql.query("""SELECT origin,raw FROM hc_event WHERE source=? AND record=?
                        AND state!='deleted' ORDER BY rowid LIMIT 1""",args).use {
                        if(it.moveToFirst()) it.getString(0) to it.getString(1) else null
                    }
                    val prior=if(old==null) row.origin to identity.clientId else runCatching {
                        val evidence=JSONArray(old.second).getJSONArray(1)
                        require(evidence.getString(0)==row.id && evidence.getString(1)==old.first)
                        old.first to (if(evidence.isNull(2)) null else evidence.getString(2).takeIf { it.isNotBlank() })
                    }.getOrNull() ?: return true
                    sql.execSQL("INSERT OR IGNORE INTO hc_sdk_identity VALUES(?,?,?,?)",
                        arrayOf(source,row.id,prior.first,prior.second))
                    prior
                }
                return known != (row.origin to identity.clientId)
            }
            if(rows.any { it.row is HcSleep }) {
                sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_sleep_range(source TEXT NOT NULL, origin TEXT NOT NULL,
                    record TEXT NOT NULL, start_ms INTEGER NOT NULL, end_ms INTEGER NOT NULL, wake_day TEXT NOT NULL, elapsed_ms INTEGER NOT NULL,
                    staged_ms INTEGER, known_asleep_ms INTEGER, net_asleep_ms INTEGER,
                    PRIMARY KEY(source,origin,record))""")
                sql.execSQL("CREATE INDEX IF NOT EXISTS hc_sleep_range_start ON hc_sleep_range(source,start_ms,end_ms)")
            }
            if(rows.any { it.row is HcSteps && !it.transientStep }) {
                sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_step_day(source TEXT NOT NULL, origin TEXT NOT NULL,
                    record TEXT NOT NULL, date TEXT NOT NULL, zone TEXT NOT NULL, start_ms INTEGER NOT NULL,
                    end_ms INTEGER NOT NULL, count INTEGER, rule TEXT NOT NULL,
                    PRIMARY KEY(source,origin,record))""")
                sql.execSQL("CREATE INDEX IF NOT EXISTS hc_step_day_date ON hc_step_day(source,date,start_ms,end_ms)")
            }
            // HC changes report deletions by record ID only, scoped to the
            // per-member, installation and type-specific changes token.
            if(stepSource) {
                // Independent current window index. Resetting a baseline or losing
                // an aggregate must never delete the retained segment evidence.
                sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_step_visible(source TEXT NOT NULL,
                    record TEXT NOT NULL, start_ms INTEGER NOT NULL, end_ms INTEGER NOT NULL,
                    PRIMARY KEY(source,record))""")
                if(firstPage) sql.execSQL("DELETE FROM hc_step_visible WHERE source=?",arrayOf(source))
                sql.execSQL("""CREATE TABLE IF NOT EXISTS hc_step_segment(source TEXT NOT NULL,
                    record TEXT NOT NULL, raw TEXT NOT NULL, deleted INTEGER NOT NULL,
                    PRIMARY KEY(source,record,raw))""")
                sql.execSQL("""INSERT OR IGNORE INTO hc_sdk_deleted
                    SELECT DISTINCT source,record FROM hc_step_segment
                    WHERE source=? AND deleted=1""",arrayOf(source))
                // An older WIP may already have reinserted a deleted raw ID.
                sql.execSQL("""DELETE FROM hc_step_visible WHERE source=? AND record IN
                    (SELECT record FROM hc_sdk_deleted WHERE source=?)""",arrayOf(source,source))
                for((id,raw,start,end) in segments) {
                    if(sdkDeleted(id)) continue
                    require(start<end && start>=windowStartMs && end<=windowEndMs)
                    // A clipped interval contributes visibility only, never an
                    // out-of-scope provider record or even a fabricated count.
                    if(raw!=null) sql.execSQL("INSERT OR IGNORE INTO hc_step_segment VALUES(?,?,?,0)",arrayOf(source,id,raw))
                    sql.execSQL("INSERT OR REPLACE INTO hc_step_visible VALUES(?,?,?,?)",arrayOf(source,id,start,end))
                }
                for(id in excluded + deletions)
                    sql.execSQL("DELETE FROM hc_step_visible WHERE source=? AND record=?",arrayOf(source,id))
            }
            if(firstPage || refreshDays)
                sql.execSQL("DELETE FROM hc_seen WHERE source=?",arrayOf(source))
            for(item in rows) {
                // No-record observations and today's temporary values do not become
                // even a review-event or a head. The authorized scan cursor still advances.
                if(item.transientStep) continue
                val (row,raw,issue,sleep,steps)=item
                if(row !is HcSteps && sdkDeleted(row.id)) continue
                val sdkConflict=identityConflict(item)
                val version=row.version
                val identity=arrayOf(source,row.origin,row.id)
                fun hideAdmittedReplay() {
                    // Only remove this raw head's active projection, never the
                    // older accepted head when a genuinely different revision is in review.
                    if(sql.query("SELECT 1 FROM hc_head WHERE source=? AND origin=? AND record=? AND raw=?",
                        arrayOf(source,row.origin,row.id,raw)).use { it.moveToFirst() })
                        sql.execSQL("DELETE FROM hc_seen WHERE source=? AND origin=? AND record=? AND tag=''",identity)
                }
                // A legacy WIP may have admitted exactly this conflicting raw head.
                // Hide only that projection; never overwrite/delete its journal.
                if(sdkConflict) hideAdmittedReplay()
                // A newer head cannot resolve an earlier review. Only re-project
                // the exact event seen again in this authorized window.
                sql.execSQL("""INSERT OR IGNORE INTO hc_seen
                    SELECT source,origin,record,raw FROM hc_event
                    WHERE source=? AND origin=? AND record=? AND raw=? AND state NOT IN ('active','deleted')""",
                    arrayOf(source,row.origin,row.id,raw))
                // Review is a durable outcome for this exact source revision/raw value.
                // Removing a different overlapping head does not constitute user resolution.
                if((row is HcSleep || row is HcSteps) && sql.query("""SELECT 1 FROM hc_seen WHERE
                    source=? AND origin=? AND record=? AND tag=? LIMIT 1""",
                    arrayOf(source,row.origin,row.id,raw)).use { it.moveToFirst() }) {
                    hideAdmittedReplay()
                    continue
                }
                var state=if(sdkConflict) "sdk-identity" else issue ?: sql.query("""SELECT revision,raw,deleted FROM hc_head
                    WHERE source=? AND origin=? AND record=?""",identity).use { head ->
                    when {
                        !head.moveToFirst() -> if(row.deleted) "deleted" else "active"
                        head.getString(1)==raw -> "same"
                        head.getInt(2)==1 -> "retired"
                        row.deleted && version!=null && !head.isNull(0) && version<head.getLong(0) -> "old-delete"
                        (row is HcSleep || row is HcSteps) && row.deleted && version==head.getLong(0) -> "conflict"
                        row.deleted -> "deleted"
                        version==null || head.isNull(0) -> "unknown"
                        version==head.getLong(0) -> "conflict"
                        version<head.getLong(0) -> "stale"
                        row is HcSteps && !row.sameObservation(head.getString(1)) -> "aggregate-changed"
                        else -> "active"
                    }
                }
                if(row is HcSteps && (state=="deleted" || state=="active")) {
                    // A pending reliable revision also fences late non-delete
                    // values, even when they happen to equal the last admitted value.
                    // Exact head replay (same) remains idempotent; no unproved advancement.
                    val highest=sql.query("""SELECT max(revision) FROM hc_event WHERE source=? AND origin=? AND record=?
                        AND revision BETWEEN 1 AND ?""",arrayOf(source,row.origin,row.id,
                        org.healthdesk.contract.DailyStepRules.MAX_COUNT)).use {
                        check(it.moveToFirst());if(it.isNull(0)) null else it.getLong(0)
                    }
                    if(highest!=null && checkNotNull(version)<=highest)
                        state=if(version==highest) "conflict" else if(row.deleted) "old-delete" else "stale"
                }
                val wasSame=state=="same"
                if(row is HcSleep && (state=="active" || wasSame) && !row.deleted) {
                    // A different active source session is not silently combined with this one.
                    // Consult only heads wholly inside today's authorized window. Absence is not deletion.
                    val overlap=sql.query("""SELECT 1 FROM hc_sleep_range
                        WHERE source=? AND NOT(origin=? AND record=?) AND start_ms<? AND end_ms>?
                        AND start_ms>=? AND end_ms<=? LIMIT 1""",
                        arrayOf(source,row.origin,row.id,row.end.instant.toEpochMilli(),row.start.instant.toEpochMilli(),windowStartMs,windowEndMs)).use { it.moveToFirst() }
                    if(overlap) state="session-overlap"
                }
                if(row is HcSteps && (state=="active" || wasSame) && !row.deleted) {
                    val day=(steps as DailyStepAssessment.Fact).window
                    // One comparable aggregate per logical day in this source scope.
                    // A second zone may cover an overlapping day: retain for review,
                    // do not total either the date or cross-travel intervals.
                    val collision=sql.query("""SELECT 1 FROM hc_step_day
                        WHERE source=? AND NOT(origin=? AND record=?) AND (date=? OR (start_ms<? AND end_ms>?))
                        AND start_ms>=? AND end_ms<=? LIMIT 1""",
                        arrayOf(source,row.origin,row.id,day.date.toString(),day.end.instant.toEpochMilli(),
                            day.start.instant.toEpochMilli(),windowStartMs,windowEndMs)).use { it.moveToFirst() }
                    if(collision) state="day-overlap"
                }
                // Both facts can have been accepted under different readable
                // windows. A wider read must re-evaluate exact head replays too.
                if(wasSame && state!="same") hideAdmittedReplay()
                if(state!="stale" && state!="retired") {
                    val tag=if(state in setOf("active","deleted","same")) "" else raw
                    sql.execSQL("INSERT OR IGNORE INTO hc_seen VALUES(?,?,?,?)",arrayOf(source,row.origin,row.id,tag))
                }
                if(state=="same" || state=="stale" || state=="retired") continue
                sql.execSQL("INSERT OR IGNORE INTO hc_event VALUES(?,?,?,?,?,?)",
                    arrayOf(source,row.origin,row.id,version,raw,state))
                if(row is HcSleep && state=="deleted")
                    sql.execSQL("DELETE FROM hc_sleep_range WHERE source=? AND origin=? AND record=?",identity)
                if(row is HcSleep && state=="active") {
                    val view=checkNotNull(sleep)
                    sql.execSQL("INSERT OR REPLACE INTO hc_sleep_range VALUES(?,?,?,?,?,?,?,?,?,?)",
                        arrayOf(source,row.origin,row.id,row.start.instant.toEpochMilli(),row.end.instant.toEpochMilli(),
                            checkNotNull(view.wakeDate).toString(),view.elapsedMillis,view.stagedMillis,
                            view.knownAsleepMillis,view.netAsleepMillis))
                }
                if(row is HcSteps && state=="deleted")
                    sql.execSQL("DELETE FROM hc_step_day WHERE source=? AND origin=? AND record=?",identity)
                if(row is HcSteps && state=="active") {
                    val fact=steps as DailyStepAssessment.Fact
                    val w=fact.window
                    sql.execSQL("INSERT OR REPLACE INTO hc_step_day VALUES(?,?,?,?,?,?,?,?,?)",
                        arrayOf(source,row.origin,row.id,w.date.toString(),w.zone,w.start.instant.toEpochMilli(),
                            w.end.instant.toEpochMilli(),fact.count,row.sample.rule))
                }
                if(state=="active" || state=="deleted")
                    sql.execSQL("INSERT OR REPLACE INTO hc_head VALUES(?,?,?,?,?,?)",
                        arrayOf(source,row.origin,row.id,version,raw,if(row.deleted) 1 else 0))
            }
            for(id in excluded) sql.execSQL("DELETE FROM hc_seen WHERE source=? AND record=?",arrayOf(source,id))
            if(deletions.isNotEmpty()) {
                val tables=sql.query("SELECT name FROM sqlite_master WHERE type='table'").use {
                    buildSet { while(it.moveToNext()) add(it.getString(0)) }
                }
                for(id in deletions.distinct()) {
                    // Preserve prior facts and evidence. Never look up an
                    // arbitrary member/manual ID or infer a deletion from absence.
                    val args=arrayOf(source,id)
                    // SDK step IDs refer to raw intervals, never our logical-day aggregates.
                    if(stepSource) {
                        sql.execSQL("UPDATE hc_step_segment SET deleted=1 WHERE source=? AND record=?",args)
                        continue
                    }
                    sql.execSQL("""INSERT OR IGNORE INTO hc_event
                        SELECT source,origin,record,NULL,'sdk-deletion','deleted'
                        FROM hc_event WHERE source=? AND record=?""",args)
                    sql.execSQL("""INSERT OR REPLACE INTO hc_head
                        SELECT source,origin,record,NULL,raw,1 FROM hc_event
                        WHERE source=? AND record=? AND raw='sdk-deletion'""",args)
                    if("hc_sleep_range" in tables)
                        sql.execSQL("DELETE FROM hc_sleep_range WHERE source=? AND record=?",args)
                    if("hc_step_segment" in tables)
                        sql.execSQL("UPDATE hc_step_segment SET deleted=1 WHERE source=? AND record=?",args)
                    // Only project tombstones that were already in this window.
                    sql.execSQL("""INSERT OR IGNORE INTO hc_seen
                        SELECT source,origin,record,'' FROM hc_seen WHERE source=? AND record=?""",args)
                    sql.execSQL("DELETE FROM hc_seen WHERE source=? AND record=? AND length(tag)>0",args)
                }
            }
            sql.execSQL("INSERT OR REPLACE INTO hc_cursor VALUES(?,?,?,?,?,?,?)",
                arrayOf(source,next.scope,next.token,next.page,next.change,next.serial,next.reason.ordinal))
            validate()
        })
    }

    // A raw interval may establish that an aggregate is missing, never its count.
    fun missingAggregates(source:String,empty:List<StepDayWindow>):Int = empty.count { day ->
        db.query("""SELECT 1 FROM hc_step_visible WHERE source=? AND start_ms<? AND end_ms>? LIMIT 1""",
            arrayOf(source,day.end.instant.toEpochMilli(),day.start.instant.toEpochMilli())).use { it.moveToFirst() }
    }

    fun progress(source:String,pages:Int,gap:Boolean,rebuilt:Boolean,kind:HcKind):HcProgress {
        val sql=db
        val overall=sql.query("""SELECT count(*)-coalesce(sum(deleted),0),coalesce(sum(deleted),0),
            (SELECT count(*) FROM hc_seen WHERE source=? AND length(tag)>0)
            FROM hc_head JOIN hc_seen USING(source,origin,record) WHERE source=? AND length(tag)=0""",arrayOf(source,source)).use {
            check(it.moveToFirst())
            HcProgress(it.getInt(0),it.getInt(1),it.getInt(2),pages,gap,rebuilt)
        }
        if(kind!=HcKind.STEPS) return overall
        val sourceReview=sql.query("""SELECT count(*) FROM hc_seen AS v
            WHERE v.source=? AND length(v.tag)>0 AND EXISTS (
                SELECT 1 FROM hc_event AS e WHERE e.source=v.source AND e.origin=v.origin
                AND e.record=v.record AND e.raw=v.tag AND e.state IN ('source-incomplete','source-proof'))""",
            arrayOf(source)).use { check(it.moveToFirst());it.getInt(0) }
        val withProvenance=overall.copy(stepIncompleteSources=sourceReview)
        if(!sql.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='hc_step_day'").use { it.moveToFirst() })
            return withProvenance
        return sql.query("""SELECT coalesce(sum(count=0),0),coalesce(sum(count IS NULL),0)
            FROM hc_step_day JOIN hc_seen USING(source,origin,record) WHERE source=? AND length(tag)=0""",arrayOf(source)).use {
            check(it.moveToFirst())
            withProvenance.copy(stepZero=it.getInt(0),stepMissing=it.getInt(1))
        }
    }
}
