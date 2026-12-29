package org.healthdesk.care

import java.time.*
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

class EpisodeContractTest {
    private fun id()=UUID.randomUUID().toString()
    private val base=EpisodeBook(id(),CareSource.SELF_MANUAL)
    private val now=LocalDateTime.parse("2026-12-29T12:00")
    private val saved=Instant.parse("2026-12-29T12:00:00Z")
    private val p=id()
    private val s=id()
    private val course=Course("fixture","visit","2026-10-01",null,"original")
    private val point=Symptom(p,"fixture","2026-11-01","01:30","America/New_York",-240,
        "2026-11-01T05:30:00.000Z","unknown","")
    private fun EpisodeBook.add(key:String,row:EpisodeRow?,a:EpisodeAction=EpisodeAction.CREATE)=
        apply(command(key,id(),a,row,if(a==EpisodeAction.CREATE) "" else "fixture"),now,saved)
    private fun reject(code:String="input.invalid",run:()->Unit) {
        assertEquals(code,assertThrows(CareRejection::class.java) { run() }.code)
    }
    @Test fun datesAndSources() {
        for(c in listOf(course.copy(source=""),course.copy(start="2026-02-29"),course.copy(end="2026-09-30"),
            course.copy(start="2027-01-01"),course.copy(end=""))) reject("episode.rangeInvalid") { base.add(p,c) }
        assertNull(course.completedDays(now.toLocalDate()))
        assertEquals(1L,course.copy(end=course.start).completedDays(now.toLocalDate()))
    }
    @Test fun strictMinutesAndFold() {
        val b=base.add(p,course)
        for(r in listOf(point.copy(time="01:30:00"),point.copy(zone=""),point.copy(offset=-300),
            point.copy(utc="2026-11-01T05:30:00.0000000001Z"),point.copy(level="none"),
            point.copy(date="2026-03-08",time="02:30",offset=-300,utc="2026-03-08T07:30:00Z")))
            reject { b.add(s,r) }
        val late=point.copy(offset=-300,utc="2026-11-01T06:30:00Z",level="gone")
        assertEquals(listOf(point,late),b.add(id(),late).add(s,point).points(p).map { it.row })
    }
    @Test fun noCascadeLoss() {
        val b=base.add(p,course).add(s,point)
        val narrow=course.copy(end="2026-10-31")
        reject("episode.rangeInvalid") { b.add(p,narrow,EpisodeAction.EDIT) }
        val v=b.add(p,null,EpisodeAction.VOID)
        assertTrue(v.points(p).isEmpty())
        assertEquals(b.history(s),v.history(s))
        reject("record.stateConflict") { v.add(s,null,EpisodeAction.VOID) }
        val r=v.add(p,null,EpisodeAction.RESTORE)
        assertEquals(point,r.points(p).single().row)
        val n=r.add(s,null,EpisodeAction.VOID).add(p,narrow,EpisodeAction.EDIT)
        reject("episode.rangeInvalid") { n.add(s,null,EpisodeAction.RESTORE) }
    }
    @Test fun identityAndRevision() {
        val e=base.command(p,id(),EpisodeAction.CREATE,course,"")
        val b=base.apply(e,now,saved)
        assertSame(b,b.apply(e,now,saved))
        reject("session.locked") { b.apply(e.copy(space=id()),now,saved) }
        reject("operation.conflict") { b.apply(e.copy(record=id()),now,saved) }
        reject("record.revisionConflict") { b.apply(e.copy(operation=id()),now,saved) }
        reject("record.revisionConflict") { b.apply(b.command(p,id(),EpisodeAction.VOID,null,"x").copy(parent=id()),now,saved) }
        reject("record.stateConflict") { b.add(s,point.copy(parent=id())) }
        val other=id()
        reject { b.add(other,course).add(s,point).add(s,point.copy(parent=other),EpisodeAction.EDIT) }
    }
    @Test fun frozenReplayAndBounds() {
        val b=base.add(p,course)
        val v=b.add(s,point).history(s).single()
        val bytes=EpisodeCodec.encode(v)
        val zone=java.util.TimeZone.getDefault()
        try {
            java.util.TimeZone.setDefault(java.util.TimeZone.getTimeZone("Asia/Tokyo"))
            assertEquals(v,EpisodeCodec.replay(b,v.edit.operation,bytes).points(p).single())
        } finally { java.util.TimeZone.setDefault(zone) }
        reject("storage.failed") { EpisodeCodec.replay(b,id(),bytes) }
        reject("storage.failed") { EpisodeCodec.replay(b,v.edit.operation,bytes+1.toByte()) }
        reject("storage.failed") { EpisodeCodec.replay(b,v.edit.operation,ByteArray(EpisodeCodec.MAX_BYTES+1)) }
        reject("storage.failed") { EpisodeCodec.replay(EpisodeBook(id(),b.source),v.edit.operation,bytes) }
        var full=base
        repeat(1024) { full=full.add(id(),course) }
        reject("storage.failed") { full.add(id(),course) }
        assertEquals(1024,full.size)
    }
    @Test fun totalByteLimitAndInstantTie() {
        val b=base.add(p,course)
        val small=UUID(0,1).toString()
        val big=UUID(0,2).toString()
        val pair=b.add(big,point).add(small,point.copy(utc="2026-11-01T05:30:00Z"))
        assertEquals(listOf(small,big),pair.points(p).map { it.edit.record })
        val wide=course.copy(name="😀".repeat(80),note="😀".repeat(500))
        var book=base.add(p,wide)
        var total=EpisodeCodec.encode(book.history(p).single()).size
        while(book.size<1024) {
            val e=book.command(p,id(),EpisodeAction.EDIT,wide.copy(start=if(book.size%2==1) "2026-10-02" else wide.start),"😀".repeat(200))
            val bytes=EpisodeCodec.encode(EpisodeVersion(e,e.row!!,book.source,now,saved)).size
            total+=bytes
            if(total>4*1024*1024) {
                reject("storage.failed") { book.apply(e,now,saved) }
                return
            }
            book=book.apply(e,now,saved)
        }
        fail("byte limit was not reached")
    }
}
