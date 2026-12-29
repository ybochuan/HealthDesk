package org.healthdesk.preview

import java.time.ZonedDateTime
import java.time.Instant
import java.util.concurrent.Callable
import org.healthdesk.care.*

/** Ordinary member only. No table creation on read or export to other projections. */
internal class LifeRepository(private val room:MemberDatabase,private val space:String,slot:Slot) {
    private val source=if(slot==Slot.A) CareSource.SELF_MANUAL else CareSource.CAREGIVER_MANUAL
    private val db get()=room.openHelper.writableDatabase

    private fun checkAccess(live:()->Boolean) {
        if(!live() || room.members().read().spaceId!=space) refuse("session.locked")
    }
    private fun load():LifeBook {
        var book=LifeBook(space,source)
        val exists=db.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='m6_life_event'").use { it.moveToFirst() }
        if(!exists) return book
        try {
            db.query("SELECT seq,space,operation,length(event),event FROM m6_life_event ORDER BY seq").use { cursor ->
                while(cursor.moveToNext()) {
                    check(cursor.getLong(0)==book.events.size+1L && cursor.getString(1)==space)
                    check(cursor.getLong(3) in 1L..LifeCodec.MAX_BYTES.toLong())
                    book=LifeCodec.replay(book,cursor.getString(2),cursor.getBlob(4))
                }
            }
        } catch(_:Exception) { refuse("storage.failed") }
        return book
    }
    private fun scoped(live:()->Boolean,work:(LifeBook)->LifeBook):LifeBook {
        checkAccess(live)
        return room.runInTransaction(Callable {
            val result=work(load())
            checkAccess(live)
            result
        })
    }
    fun read(live:()->Boolean)=scoped(live) { it }
    fun change(edit:LifeChange,live:()->Boolean):LifeBook {
        if(edit.space!=space) refuse("session.locked")
        return scoped(live) { before ->
            val clock=ZonedDateTime.now()
            val saved=Instant.ofEpochMilli(clock.toInstant().toEpochMilli())
            val after=try { before.apply(edit,clock.toLocalDateTime(),saved) }
                catch(e:CareRejection) { refuse(e.code) }
            if(after===before) return@scoped before
            val bytes=LifeCodec.encode(after.events.last())
            if(before.events.size==0) db.execSQL("""CREATE TABLE IF NOT EXISTS m6_life_event(
                seq INTEGER PRIMARY KEY,space TEXT NOT NULL,operation TEXT NOT NULL UNIQUE,event BLOB NOT NULL)""")
            db.execSQL("INSERT INTO m6_life_event(seq,space,operation,event) VALUES(?,?,?,?)",
                arrayOf(after.events.size,space,edit.operation,bytes))
            after
        }
    }
}

internal class LifeController(private val gate:MemberGate,private val epoch:Long) {
    fun read(done:(Result<LifeBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        member.measurements.life.read(lease::live)
    },done)
    fun change(edit:LifeChange,done:(Result<LifeBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        lease.commit { member.measurements.life.change(edit,lease::live) }
    },done)
}
