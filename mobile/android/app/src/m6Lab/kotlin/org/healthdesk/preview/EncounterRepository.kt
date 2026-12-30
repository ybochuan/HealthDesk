package org.healthdesk.preview

import java.time.ZonedDateTime
import java.time.Instant
import java.util.concurrent.Callable
import org.healthdesk.care.*

/** Ordinary member only. No table creation on read or export to other projections. */
internal class EncounterRepository(private val room:MemberDatabase,private val space:String,slot:Slot) {
    private val source=if(slot==Slot.A) CareSource.SELF_MANUAL else CareSource.CAREGIVER_MANUAL
    private val db get()=room.openHelper.writableDatabase

    private fun checkAccess(live:()->Boolean) {
        if(!live() || room.members().read().spaceId!=space) refuse("session.locked")
    }
    private fun load():EncounterBook {
        var book=EncounterBook(space,source)
        val exists=db.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='m6_encounters_event'").use { it.moveToFirst() }
        if(!exists) return book
        try {
            db.query("SELECT seq,space,operation,length(event),event FROM m6_encounters_event ORDER BY seq").use { cursor ->
                while(cursor.moveToNext()) {
                    check(cursor.getLong(0)==book.size+1L && cursor.getString(1)==space)
                    check(cursor.getLong(3) in 1L..EncounterCodec.MAX_BYTES.toLong())
                    book=EncounterCodec.replay(book,cursor.getString(2),cursor.getBlob(4))
                }
            }
        } catch(_:Exception) { refuse("storage.failed") }
        return book
    }
    private fun scoped(live:()->Boolean,work:(EncounterBook)->EncounterBook):EncounterBook {
        checkAccess(live)
        return room.runInTransaction(Callable {
            val result=work(load())
            checkAccess(live)
            result
        })
    }
    fun read(live:()->Boolean)=scoped(live) { it }
    fun change(edit:EncounterEdit,live:()->Boolean):EncounterBook {
        if(edit.space!=space) refuse("session.locked")
        return scoped(live) { before ->
            val clock=ZonedDateTime.now()
            val saved=Instant.ofEpochMilli(clock.toInstant().toEpochMilli())
            val after=try { before.apply(edit,clock.toLocalDateTime(),saved) }
                catch(e:CareRejection) { refuse(e.code) }
            if(after===before) return@scoped before
            val bytes=EncounterCodec.encode(after.history(edit.record).last())
            if(before.size==0) db.execSQL("""CREATE TABLE IF NOT EXISTS m6_encounters_event(
                seq INTEGER PRIMARY KEY,space TEXT NOT NULL,operation TEXT NOT NULL UNIQUE,event BLOB NOT NULL)""")
            db.execSQL("INSERT INTO m6_encounters_event(seq,space,operation,event) VALUES(?,?,?,?)",
                arrayOf(after.size,space,edit.operation,bytes))
            after
        }
    }
}

internal class EncounterController(private val gate:MemberGate,private val epoch:Long) {
    fun read(done:(Result<EncounterBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        member.measurements.encounters.read(lease::live)
    },done)
    fun change(edit:EncounterEdit,done:(Result<EncounterBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        lease.commit { member.measurements.encounters.change(edit,lease::live) }
    },done)
}
