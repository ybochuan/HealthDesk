package org.healthdesk.preview

import java.time.*
import java.util.concurrent.Callable
import org.healthdesk.care.*

internal data class CareView(val journal:CareJournal,val from:LocalDate,val snapshot:ReminderSnapshot)

/** An immutable attempt from one rendered member view; actual time and proof are native inputs. */
internal data class CareReceiptCommand(val space:String,val operation:String,val generation:Long,val expected:Int,
    val from:LocalDate,val zone:ZoneId,val key:String,val action:ReceiptAction,val minutes:Int?=null)

/** Opt-in M6 member journal on the existing SQLCipher connection. No notification, network,
 * background work, inventory or outbox. The event's source is derived solely from the native slot.
 * The only production-facing caller is CareController through MemberGate's current lease. */
internal class CareStore(private val room:MemberDatabase,private val space:String,slot:Slot,
    private val measurements:ManualStore) {
    private val source=if(slot==Slot.A) CareSource.SELF_MANUAL else CareSource.CAREGIVER_MANUAL
    private val db get()=room.openHelper.writableDatabase
    private val maxJournalBytes=16L*1024*1024
    private fun allowed(live:()->Boolean) {
        if(!live() || room.members().read().spaceId!=space) refuse("session.locked")
    }
    private fun exists()=db.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='m6_care_event'").use { it.moveToFirst() }
    private fun schema() {
        db.execSQL("""CREATE TABLE m6_care_event(seq INTEGER PRIMARY KEY,space TEXT NOT NULL,
            operation TEXT NOT NULL UNIQUE,event BLOB NOT NULL)""")
    }
    private fun load():CareJournal {
        if(!exists()) return CareJournal(space,source)
        return try {
            val events=db.query("SELECT seq,space,operation,length(event),event FROM m6_care_event ORDER BY seq").use { c ->
                var total=0L
                buildList {
                    while(c.moveToNext()) {
                        check(size<CareJournal.MAX_EVENTS && c.getLong(0)==size.toLong()+1L && c.getString(1)==space)
                        val sizeBytes=c.getLong(3)
                        total+=sizeBytes
                        check(sizeBytes in 2L..CareJournalCodec.MAX_BYTES.toLong() && total<=maxJournalBytes)
                        val event=CareJournalCodec.decode(c.getBlob(4).also { check(it.size.toLong()==sizeBytes) })
                        check(event.space==space && event.operation==c.getString(2))
                        add(event)
                    }
                }
            }
            CareJournal.replay(space,source,events)
        } catch(_:Exception) { refuse("storage.failed") }
    }
    private fun <T> rules(work:()->T):T=try { work() }
        catch(error:CareRejection) { refuse(error.code) }
        catch(_:java.io.UTFDataFormatException) { refuse("input.invalid") }
    private fun <T> scoped(live:()->Boolean,work:(CareJournal)->T):T {
        allowed(live)
        return room.runInTransaction(Callable {
            val result=work(load())
            allowed(live)
            result
        })
    }
    private fun append(before:CareJournal,event:CareEvent):CareJournal {
        val after=rules { before.appendForLocalWrite(event) }
        if(after.events.size!=before.events.size+1) refuse("storage.failed")
        val payload=rules { CareJournalCodec.encode(event) }
        if(!exists()) schema()
        val bytes=db.query("SELECT COALESCE(SUM(length(event)),0) FROM m6_care_event").use { c ->
            check(c.moveToFirst());c.getLong(0)
        }
        if(bytes !in 0..maxJournalBytes-payload.size) refuse("storage.failed")
        db.execSQL("INSERT INTO m6_care_event VALUES(?,?,?,?)",
            arrayOf(after.events.size,space,event.operation,payload))
        return after
    }

    fun read(live:()->Boolean)=scoped(live) { it }
    fun view(live:()->Boolean)=scoped(live) { journal ->
        val clock=ZonedDateTime.now()
        val now=clock.toLocalDate()
        CareView(journal,now,rules { ReminderRules.snapshot(journal.book,journal.settings,journal.generation,now,clock.zone) })
    }

    /** Only existing native measurements are eligible for new pinned external proof in this
     * slice. Reports, encounters, episodes and symptoms have no native authority here yet.
     * Medication-to-reaction references are resolved by CareBook itself, never by UI facts. */
    private fun facts(edit:CareEdit):Set<CareLink> {
        val required=when(val value=edit.value) {
            is FollowPlan -> when(edit.action) {
                CareAction.ADD -> listOfNotNull(value.link)
                CareAction.FINISH -> listOfNotNull(value.completion)
                else -> emptyList()
            }
            is MedicationFact -> if(edit.action==CareAction.ADD || edit.action==CareAction.EDIT)
                value.links.filter { it.kind!=LinkKind.MEDICATION } else emptyList()
            else -> emptyList()
        }
        if(required.size>500) refuse("input.invalid")
        return required.map { link ->
            if(link.space!=space || link.kind!=LinkKind.MEASUREMENT ||
                !manualIdentity.matches(link.record) || link.revision?.let(manualIdentity::matches)!=true)
                refuse("record.linkLost")
            val actual=measurements.history(link.record).firstOrNull()
            if(actual==null || actual.voided || actual.change.operation!=link.revision || actual.change.space!=space)
                refuse("record.linkLost")
            link
        }.toSet()
    }
    fun change(request:CareEdit,live:()->Boolean):CareVersion {
        if(request.space!=space) refuse("session.locked")
        return scoped(live) { journal ->
            journal.events.firstOrNull { it.operation==request.operation }?.let { saved ->
                if(saved !is CareEvent.Record || saved.edit!=request || saved.source!=source)
                    refuse("operation.conflict")
                return@scoped journal.book.revisions.single { it.edit.operation==request.operation }
            }
            // Native provenance/time, not a caller-supplied statement of authority.
            val event=CareEvent.Record(request,source,Instant.ofEpochMilli(System.currentTimeMillis()),facts(request))
            append(journal,event).book.revisions.last()
        }
    }
    fun settings(request:CareEvent.Settings,live:()->Boolean):CareJournal {
        if(request.space!=space) refuse("session.locked")
        return scoped(live) { journal ->
            val old=journal.events.firstOrNull { it.operation==request.operation }
            if(old!=null) {
                if(old!=request) refuse("operation.conflict")
                return@scoped journal
            }
            append(journal,request)
        }
    }
    /** A foreground log only. Caller cannot set the wall clock or schedule; receipt identity is
     * tied to the currently rendered day/zone/generation as well as to its operation. */
    fun receipt(request:CareReceiptCommand,live:()->Boolean):ReminderVersion {
        if(request.space!=space) refuse("session.locked")
        return scoped(live) { journal ->
            journal.events.firstOrNull { it.operation==request.operation }?.let { saved ->
                if(saved !is CareEvent.Receipt || saved.from!=request.from || saved.zone!=request.zone ||
                    saved.edit!=ReminderEdit(space,request.generation,request.key,request.operation,request.expected,
                        request.action,saved.edit.at,request.minutes))
                    refuse("operation.conflict")
                return@scoped journal.reminders.revisions.single { it.edit.operation==request.operation }
            }
            val clock=ZonedDateTime.now()
            if(request.from!=clock.toLocalDate() || request.zone!=clock.zone || request.generation!=journal.generation)
                refuse("alert.paused")
            val snapshot=rules { ReminderRules.snapshot(journal.book,journal.settings,journal.generation,request.from,request.zone) }
            val row=snapshot.rows.singleOrNull { it.key==request.key } ?: refuse("alert.paused")
            val edit=ReminderEdit(space,request.generation,request.key,request.operation,request.expected,
                request.action,Instant.ofEpochMilli(clock.toInstant().toEpochMilli()),request.minutes)
            append(journal,CareEvent.Receipt(edit,request.from,request.zone,row)).reminders.revisions.last()
        }
    }
    fun routineReview(day:LocalDate,selected:CareLink?,live:()->Boolean):RoutineReview=scoped(live) { journal ->
        val night=measurements.sleep.rows(day,day).filter { !it.voided && it.input.kind==SleepKind.NIGHT &&
            it.input.start.zone.isNotEmpty() && it.input.start.zone==it.input.end.zone }.map { row ->
            val start=row.input.start;val end=row.input.end
            NightFact(CareLink(space,LinkKind.SLEEP,row.record,row.change.operation),LocalDate.parse(start.day),
                LocalTime.parse(start.time),LocalDate.parse(end.day),LocalTime.parse(end.time))
        }
        rules { ReminderRules.review(journal.book,day,night,selected) }
    }
}

/** Session-scoped native entry point ready for the next isolated UI slice. The gate discards
 * results of an old lease and serializes commits; callers cannot replace it with an injected flag. */
internal class CareController(private val gate:MemberGate,private val epoch:Long) {
    fun medications(deliver:(Result<MedicationWorkspace>)->Unit)=gate.experiment(epoch,{ m,lease ->
        MedicationWorkspace(m.measurements.care.read(lease::live).book)
    },deliver)

    fun followPlans(deliver:(Result<FollowWorkspace>)->Unit)=gate.experiment(epoch,{ m,lease ->
        FollowWorkspace.from(m.measurements.care.read(lease::live).book)
    },deliver)

    fun view(deliver:(Result<CareView>)->Unit)=gate.experiment(epoch,{ m,lease ->
        m.measurements.care.view(lease::live)
    },deliver)

    fun change(request:CareEdit,deliver:(Result<CareVersion>)->Unit)=gate.experiment(epoch,{ m,lease ->
        lease.commit { m.measurements.care.change(request,lease::live) }
    },deliver)

    fun settings(request:CareEvent.Settings,deliver:(Result<CareJournal>)->Unit)=gate.experiment(epoch,{ m,lease ->
        lease.commit { m.measurements.care.settings(request,lease::live) }
    },deliver)

    fun receipt(request:CareReceiptCommand,deliver:(Result<ReminderVersion>)->Unit)=gate.experiment(epoch,{ m,lease ->
        lease.commit { m.measurements.care.receipt(request,lease::live) }
    },deliver)

    fun routineReview(day:LocalDate,selected:CareLink?,deliver:(Result<RoutineReview>)->Unit)=gate.experiment(epoch,{ m,lease ->
        m.measurements.care.routineReview(day,selected,lease::live)
    },deliver)
}
