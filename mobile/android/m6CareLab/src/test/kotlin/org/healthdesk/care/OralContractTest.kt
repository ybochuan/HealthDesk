package org.healthdesk.care

import java.time.*
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

class OralContractTest {
    private fun id()=UUID.randomUUID().toString()
    private val space=id()
    private val now=LocalDateTime.parse("2026-12-28T21:00")
    private val book=OralBook(space,CareSource.SELF_MANUAL)
    private val brush=OralRow(OralKind.BRUSH,"2026-12-28","21:00",null,listOf(11,48,85),"","raw","sample")
    private fun create(row:OralRow=brush)=book.command(id(),id(),OralAction.CREATE,row,"")
    private fun save(b:OralBook,c:OralEdit)=b.apply(c,now,Instant.EPOCH)
    private fun reject(code:String,block:()->Unit) {
        assertEquals(code,assertThrows(CareRejection::class.java,block).code)
    }

    @Test fun missingDaysUnknownAndExplicitZeroAreDistinct() {
        val first=create()
        val one=save(book,first)
        val s=one.stats(now.toLocalDate(),2)
        assertEquals(listOf(null,1),s.days)
        assertEquals(0,s.timed)
        assertEquals(0,s.seconds)
        val zero=save(one,create(brush.copy(seconds=0)))
        assertEquals(1,zero.stats(now.toLocalDate(),2).timed)
        assertEquals(0,zero.heads.first().row.seconds)
        assertNull(zero.history(first.record).single().row.seconds)
    }

    @Test fun localMinuteFdiAndCareOnlySeconds() {
        val all=(11..85).filter { it%10 in 1..(if(it<50) 8 else 5) }
        assertEquals(52,all.size)
        save(book,create(brush.copy(teeth=all,seconds=86400)))
        save(book,create(brush.copy(date="2024-03-10",time="02:30")))
        for(row in listOf(brush.copy(seconds=-1),brush.copy(seconds=86401),brush.copy(teeth=listOf(86)),
            brush.copy(teeth=listOf(11,11)),brush.copy(teeth=listOf(21,11)),brush.copy(time="21:01"),
            brush.copy(time="7:00"),brush.copy(date="2026-02-29"),brush.copy(product="x".repeat(121)),
            brush.copy(note="\uD800"),brush.copy(kind=OralKind.OPEN,product="  "),
            brush.copy(kind=OralKind.REPLACE,product="item",seconds=0))) {
            reject("input.invalid") { save(book,create(row)) }
        }
        assertEquals(0,book.size)
    }

    @Test fun revisionsAndReplayAreMemberLocal() {
        val initial=create()
        val one=save(book,initial)
        val two=save(one,create(brush.copy(kind=OralKind.FLOSS)))
        val edit=one.command(initial.record,id(),OralAction.EDIT,brush.copy(seconds=45),"correction")
        assertEquals(1,edit.expected)
        reject("record.revisionConflict") { save(two,edit.copy(parent=id())) }
        reject("record.revisionConflict") { save(two,edit.copy(expected=2)) }
        reject("record.stateConflict") { save(two,edit.copy(row=brush)) }
        reject("operation.conflict") { save(two,initial.copy(record=id())) }
        reject("session.locked") { save(two,initial.copy(space=id())) }
        val corrected=save(two,edit)
        val gone=save(corrected,corrected.command(initial.record,id(),OralAction.VOID,null,"fixture"))
        assertNull(gone.stats(now.toLocalDate(),1).days.single())
        val restored=save(gone,gone.command(initial.record,id(),OralAction.RESTORE,null,"fixture"))
        assertEquals(4,restored.history(initial.record).size)
        assertEquals(45,restored.stats(now.toLocalDate(),1).seconds)
        assertSame(restored,restored.apply(initial,now.minusYears(1),Instant.EPOCH))
        assertEquals(brush,restored.history(initial.record).first().row)
    }

    @Test fun boundedAppendDoesNotEvictOrBlockRetries() {
        val first=create()
        var full=save(book,first)
        repeat(1023) { full=save(full,create()) }
        reject("storage.failed") { save(full,create()) }
        assertEquals(1024,full.size)
        assertSame(full,save(full,first))
    }

    @Test fun replayPreservesSourceAndRefusesMalformedOrForeignEvents() {
        val teeth=mutableListOf(11,85)
        val c=create(brush.copy(teeth=teeth,seconds=0,note="😀".repeat(1000)))
        val result=save(book,c)
        teeth.clear()
        val original=result.heads.single()
        assertEquals(listOf(11,85),original.row.teeth)
        val payload=OralEvent.encode(original)
        val loaded=OralEvent.replay(book,c.operation,payload)
        assertEquals(original,loaded.heads.single())
        for(target in listOf(loaded,OralBook(id(),book.source),OralBook(space,CareSource.CAREGIVER_MANUAL))) {
            reject("storage.failed") { OralEvent.replay(target,c.operation,payload) }
        }
        reject("storage.failed") { OralEvent.replay(book,id(),payload) }
        for(bad in listOf(payload+0.toByte(),payload.copyOf(20),ByteArray(OralEvent.MAX_BYTES+1),
            payload.clone().also { it[3]=2 })) {
            reject("storage.failed") { OralEvent.replay(book,c.operation,bad) }
        }
    }
}
