package org.healthdesk.care

import java.time.Instant
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

class ReportContractTest {
    private fun id()=UUID.randomUUID().toString()
    private val at=Instant.parse("2026-12-29T00:00:00Z")
    private val b=ReportBook.sample(id(),id(),CareSource.SELF_MANUAL,at)
    private val r=b.candidates.first()
    private fun reject(code:String="report.pdfInputInvalid",work:()->Unit) {
        assertEquals(code,assertThrows(CareRejection::class.java) { work() }.code)
    }
    private fun ReportBook.decide(index:Int,row:ReportRow,skip:Boolean=false)=
        apply(command(index,if(skip) ReviewAction.SKIP else ReviewAction.CONFIRM,row),at)
    @Test fun originalNotFact() {
        assertTrue(b.active().isEmpty())
        assertEquals(4,b.pending)
        val pending=b.candidates[2]
        reject { b.decide(2,pending) }
        reject { b.decide(2,pending.copy(value="0"),true) }
        val skipped=b.decide(2,pending,true)
        assertNull(skipped.head(2)!!.version)
        assertTrue(skipped.active().isEmpty())
        reject("record.stateConflict") { skipped.decide(2,pending.copy(date="2026-12-01")) }
        reject("record.stateConflict") { skipped.apply(skipped.command(2,ReviewAction.VOID,null,id(),"why"),at) }
    }
    @Test fun blobAndSourceIdentity() {
        val e=b.command(0,ReviewAction.CONFIRM,r)
        reject("session.locked") { b.apply(e.copy(space=id()),at) }
        reject("record.stateConflict") { b.apply(e.copy(digest="0".repeat(64)),at) }
        reject("record.stateConflict") { b.apply(e.copy(document=id()),at) }
        reject { b.decide(0,r.copy(page=2)) }
        reject { b.decide(0,r.copy(rect=listOf(1,2,3,4))) }
        reject { b.decide(0,r.copy(confidence=0f)) }
        reject { b.decide(5,r) }
        reject { b.decide(4,b.manual,true) }
    }
    @Test fun revisionsAndReplay() {
        val one=b.decide(0,r)
        assertEquals(1,one.head(0)!!.version)
        reject("record.stateConflict") { one.decide(0,r) }
        val edit=one.command(0,ReviewAction.CORRECT,r.copy(value="0.00"),id(),"fixture")
        reject { one.apply(edit.copy(row=r.copy(page=2)),at) }
        reject { one.apply(edit.copy(row=r),at) }
        reject { one.apply(edit.copy(reason=" "),at) }
        val two=one.apply(edit,at)
        assertSame(two,two.apply(edit,at))
        reject("operation.conflict") { two.apply(edit.copy(reason="changed"),at) }
        reject("record.revisionConflict") { two.apply(edit.copy(operation=id()),at) }
        val void=two.command(0,ReviewAction.VOID,null,id(),"fixture")
        reject("record.revisionConflict") { two.apply(void.copy(parent=id()),at) }
        val three=two.apply(void,at)
        assertTrue(three.active().isEmpty())
        val four=three.apply(three.command(0,ReviewAction.RESTORE,null,id(),"fixture"),at)
        assertEquals("0.00",four.active().single().row.value)
        assertEquals(4,four.history(0).size)
        assertEquals(r,four.history(0).first().row)
        assertEquals(r,four.candidates[0])
    }
    @Test fun rawFieldsAndBounds() {
        for(bad in listOf(r.copy(value="-1"),r.copy(unit=""),r.copy(date="2026-02-29"),r.copy(value="1e2"),
            r.copy(value="1234567"),r.copy(context=" trailing"),r.copy(metric="a".repeat(97))))
            reject { b.decide(0,bad) }
        val mutable=r.rect.toMutableList()
        val saved=b.decide(0,r.copy(rect=mutable))
        mutable[0]=0
        assertEquals(100,saved.head(0)!!.row.rect.first())
        assertEquals("001.2300",saved.head(0)!!.row.value)
    }
    @Test fun syntheticDigestAndLimits() {
        val bytes=b.originalText().toByteArray()
        fun hash()=java.security.MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) }
        assertEquals(b.byteCount,bytes.size)
        assertEquals(b.digest,hash())
        bytes[0]=0
        assertNotEquals(b.digest,hash())
        assertFalse(b.originalText().startsWith("%PDF"))
        assertEquals(ReportField.MISSING,reportField(null))
        assertEquals(ReportField.MISSING,reportField(""))
        assertEquals(ReportField.NOT_PROVIDED,reportField(r.range))
        assertEquals(ReportField.RECORDED,reportField("0"))
        assertEquals(0f,b.candidates[2].confidence)
        var book=b.decide(0,r)
        repeat(1023) { i ->
            val a=if(i%2==0) ReviewAction.VOID else ReviewAction.RESTORE
            book=book.apply(book.command(0,a,null,id(),"fixture"),at)
        }
        reject("storage.failed") { book.apply(book.command(0,ReviewAction.RESTORE,null,id(),"fixture"),at) }
        assertEquals(1024,book.history(0).size)
    }
}
