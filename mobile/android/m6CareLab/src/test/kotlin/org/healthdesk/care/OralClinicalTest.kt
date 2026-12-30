package org.healthdesk.care

import java.time.*
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

class OralClinicalTest {
    private val keys=listOf("profile","symptom","cleaning","checkup","treatment","review")
    private val now=LocalDateTime.parse("2026-12-28T21:00")
    private val at=Instant.parse("2026-12-29T00:00:00Z")
    private fun id()=UUID.randomUUID().toString()
    private val base=OralBook(id(),CareSource.SELF_MANUAL)
    private fun row(key:String):OralRow {
        val kind=OralKind.entries.find { it.key==key }
        assertNotNull("missing desktop kind $key",kind)
        return OralRow(kind!!,"2026-03-08","02:30",null,listOf(11,48,51,85),"","  原文  ","")
    }
    private fun OralBook.add(r:OralRow)=apply(command(id(),id(),OralAction.CREATE,r,""),now,at)
    private fun reject(r:OralRow) {
        assertEquals("input.invalid",assertThrows(CareRejection::class.java) { base.add(r) }.code)
    }
    @Test fun clinicalFields() {
        for(k in keys) {
            val r=row(k)
            assertFalse(r.kind.care)
            assertEquals(r,base.add(r).heads.single().row)
            for(bad in listOf(r.copy(product=" "),r.copy(product="sample"),r.copy(seconds=0),
                r.copy(seconds=1),r.copy(detail=""),r.copy(detail="\u00a0"),r.copy(detail="x\ny"),
                r.copy(detail="😀".repeat(201)),r.copy(note="x".repeat(1001)))) reject(bad)
            base.add(r.copy(detail="😀".repeat(200),note="x".repeat(1000)))
        }
    }
    @Test fun profileAndWallTime() {
        val r=row("profile")
        for(teeth in listOf(emptyList(),listOf(85,11),listOf(11,11),listOf(19),listOf(56))) reject(r.copy(teeth=teeth))
        for(k in keys.drop(1)) base.add(row(k).copy(teeth=emptyList()))
        for(bad in listOf(r.copy(date="2026-02-29"),r.copy(time="2:30"),r.copy(time="02:30:00"),
            r.copy(date="2026-12-28",time="21:01"))) reject(bad)
        val all=(11..85).filter { it%10 in 1..(if(it<50) 8 else 5) }
        assertEquals(52,base.add(r.copy(teeth=all)).heads.single().row.teeth.size)
    }
    @Test fun reviewDoesNotAffectCareStats() {
        val brush=row("brush").copy(date="2026-12-28")
        val b=base.add(brush).add(brush.copy(seconds=0)).add(row("floss").copy(date=brush.date))
        val stats=OralStats(2,1,1,0,listOf(null,null,2))
        assertEquals(stats,b.stats(now.toLocalDate(),3))
        val review=row("review").copy(date=brush.date)
        val key=id()
        val e=b.command(key,id(),OralAction.CREATE,review,"")
        val one=b.apply(e,now,at)
        assertSame(one,one.apply(e,now,at))
        assertEquals(stats,one.stats(now.toLocalDate(),3))
        assertEquals("session.locked",assertThrows(CareRejection::class.java) { one.apply(e.copy(space=id()),now,at) }.code)
        assertEquals("record.revisionConflict",assertThrows(CareRejection::class.java) { one.apply(e.copy(operation=id()),now,at) }.code)
        assertEquals("operation.conflict",assertThrows(CareRejection::class.java) { one.apply(e.copy(record=id()),now,at) }.code)
    }
    @Test fun mixedHistory() {
        val key=id()
        var book=base
        for((a,r) in listOf(OralAction.CREATE to row("brush").copy(seconds=0,product="sample"),
            OralAction.EDIT to row("treatment"),OralAction.VOID to null,OralAction.RESTORE to null)) {
            val e=book.command(key,id(),a,r,if(a==OralAction.CREATE) "" else "fixture")
            val v=book.apply(e,now,at).history(key).last()
            book=OralEvent.replay(book,e.operation,OralEvent.encode(v))
            assertEquals(v,book.heads.single())
        }
        assertEquals(0,book.history(key).first().row.seconds)
        assertEquals(row("treatment"),book.heads.single().row)
        assertFalse(book.heads.single().voided)
    }
}
