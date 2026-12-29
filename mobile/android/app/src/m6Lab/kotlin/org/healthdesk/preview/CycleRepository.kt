package org.healthdesk.preview

import java.time.LocalDate
import java.time.Instant
import java.util.concurrent.Callable
import org.healthdesk.care.*

/** Ordinary member only. No table creation on read or export to other projections. */
internal class CycleRepository(private val room:MemberDatabase,private val space:String,slot:Slot) {
    private val source=if(slot==Slot.A) CareSource.SELF_MANUAL else CareSource.CAREGIVER_MANUAL
    private val db get()=room.openHelper.writableDatabase

    private fun checkAccess(live:()->Boolean) {
        if(!live() || room.members().read().spaceId!=space) refuse("session.locked")
    }
    private fun load():CycleBook {
        var book=CycleBook(space)
        val exists=db.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='m6_cycle_event'").use { it.moveToFirst() }
        if(!exists) return book
        try {
            db.query("SELECT seq,space,operation,length(event),event FROM m6_cycle_event ORDER BY seq").use { cursor ->
                while(cursor.moveToNext()) {
                    check(cursor.getLong(0)==book.size+1L && cursor.getString(1)==space)
                    check(cursor.getLong(3) in 1L..CycleEvent.MAX_BYTES.toLong())
                    val event=CycleEvent.decode(cursor.getBlob(4))
                    check(event.source==source && event.edit.operation==cursor.getString(2))
                    val next=book.apply(event.edit,event.accepted)
                    check(next.size==book.size+1)
                    book=next
                }
            }
        } catch(_:Exception) { refuse("storage.failed") }
        return book
    }
    private fun scoped(live:()->Boolean,work:(CycleBook)->CycleBook):CycleBook {
        checkAccess(live)
        return room.runInTransaction(Callable {
            val result=work(load())
            checkAccess(live)
            result
        })
    }
    fun read(live:()->Boolean)=scoped(live) { it }
    fun change(edit:CycleEdit,live:()->Boolean):CycleBook {
        if(edit.space!=space) refuse("session.locked")
        return scoped(live) { before ->
            val day=LocalDate.now()
            val after=try { before.apply(edit,day) } catch(e:CareRejection) { refuse(e.code) }
            if(after===before) return@scoped before
            val bytes=CycleEvent(edit,source,day,Instant.ofEpochMilli(System.currentTimeMillis())).encode()
            if(before.size==0) db.execSQL("""CREATE TABLE IF NOT EXISTS m6_cycle_event(
                seq INTEGER PRIMARY KEY,space TEXT NOT NULL,operation TEXT NOT NULL UNIQUE,event BLOB NOT NULL)""")
            db.execSQL("INSERT INTO m6_cycle_event(seq,space,operation,event) VALUES(?,?,?,?)",
                arrayOf(after.size,space,edit.operation,bytes))
            after
        }
    }
}

internal class CycleController(private val gate:MemberGate,private val epoch:Long) {
    fun read(done:(Result<CycleBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        member.measurements.cycles.read(lease::live)
    },done)
    fun change(edit:CycleEdit,done:(Result<CycleBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        lease.commit { member.measurements.cycles.change(edit,lease::live) }
    },done)
}
