package org.healthdesk.preview

import java.time.ZonedDateTime
import java.time.Instant
import java.util.concurrent.Callable
import org.healthdesk.care.*

/** Ordinary member only. No table creation on read or export to other projections. */
internal class MealRepository(private val room:MemberDatabase,private val space:String,slot:Slot) {
    private val source=if(slot==Slot.A) CareSource.SELF_MANUAL else CareSource.CAREGIVER_MANUAL
    private val db get()=room.openHelper.writableDatabase

    private fun checkAccess(live:()->Boolean) {
        if(!live() || room.members().read().spaceId!=space) refuse("session.locked")
    }
    private fun load():MealBook {
        var book=MealBook(space,source)
        val exists=db.query("SELECT 1 FROM sqlite_master WHERE type='table' AND name='m6_meals_event'").use { it.moveToFirst() }
        if(!exists) return book
        try {
            db.query("SELECT seq,space,operation,length(event),event FROM m6_meals_event ORDER BY seq").use { cursor ->
                while(cursor.moveToNext()) {
                    check(cursor.getLong(0)==book.size+1L && cursor.getString(1)==space)
                    check(cursor.getLong(3) in 1L..MealCodec.MAX_BYTES.toLong())
                    book=MealCodec.replay(book,cursor.getString(2),cursor.getBlob(4))
                }
            }
        } catch(_:Exception) { refuse("storage.failed") }
        return book
    }
    private fun scoped(live:()->Boolean,work:(MealBook)->MealBook):MealBook {
        checkAccess(live)
        return room.runInTransaction(Callable {
            val result=work(load())
            checkAccess(live)
            result
        })
    }
    fun read(live:()->Boolean)=scoped(live) { it }
    fun change(edit:MealEdit,live:()->Boolean):MealBook {
        if(edit.space!=space) refuse("session.locked")
        return scoped(live) { before ->
            val clock=ZonedDateTime.now()
            val saved=Instant.ofEpochMilli(clock.toInstant().toEpochMilli())
            val after=try { before.apply(edit,clock.toLocalDateTime(),saved) }
                catch(e:CareRejection) { refuse(e.code) }
            if(after===before) return@scoped before
            val bytes=MealCodec.encode(after.history(edit.record).last())
            if(before.size==0) db.execSQL("""CREATE TABLE IF NOT EXISTS m6_meals_event(
                seq INTEGER PRIMARY KEY,space TEXT NOT NULL,operation TEXT NOT NULL UNIQUE,event BLOB NOT NULL)""")
            db.execSQL("INSERT INTO m6_meals_event(seq,space,operation,event) VALUES(?,?,?,?)",
                arrayOf(after.size,space,edit.operation,bytes))
            after
        }
    }
}

internal class MealController(private val gate:MemberGate,private val epoch:Long) {
    fun read(done:(Result<MealBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        member.measurements.meals.read(lease::live)
    },done)
    fun change(edit:MealEdit,done:(Result<MealBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        lease.commit { member.measurements.meals.change(edit,lease::live) }
    },done)
}
