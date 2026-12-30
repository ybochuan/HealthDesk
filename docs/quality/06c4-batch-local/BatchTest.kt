package org.healthdesk.care

import java.time.*
import org.junit.Assert.*
import org.junit.Test
import org.healthdesk.care.LifeAction.*

internal fun id(n:Int)="00000000-0000-4000-8000-"+n.toString().padStart(12,'0')
internal val now=LocalDateTime.parse("2024-03-01T01:00")
internal val row=LifeReading("2024-02-29","23:30","0.00","合成")
internal val metric=id(1)
internal val op=id(2)
internal fun LifeBook.runChange(c:LifeChange)=apply(c,now,Instant.EPOCH)
internal fun seed(kind:LifeKind=LifeKind.QUANTITY):LifeBook {
    val book=LifeBook(id(0),CareSource.SELF_MANUAL)
    return book.runChange(book.command(metric,DEFINE,"",LifeTemplate("合成",kind,
        if(kind==LifeKind.QUANTITY) "mg" else "",true)))
}
internal fun LifeBook.batch(rows:List<LifeReading>)=command(op,IMPORT,metric).copy(
    rows=rows,kind=templates.getValue(metric).kind,unit=templates.getValue(metric).unit)
internal fun LifeBook.undo()=command(id(3),UNDO,op,reason="合成撤销").copy(kind=templates.getValue(metric).kind,unit=templates.getValue(metric).unit)

class BatchTest {
    private val base=seed()
    private val change=base.batch(listOf(row,row.copy(value=null)))
    private fun LifeBook.reject(c:LifeChange,code:String="input.invalid") {
        val before=Triple(events.toList(),entries.mapValues { it.value.copy(revisions=it.value.revisions.toList()) },templates.toMap())
        assertEquals(code,assertThrows(CareRejection::class.java) { runChange(c) }.code)
        assertEquals(before,Triple(events,entries,templates))
    }
    @Test fun limitsAndSingleEvent() {
        for(n in listOf(0,501)) base.reject(base.batch(List(n){row}))
        for(n in listOf(1,500)) {
            val book=base.runChange(base.batch(List(n){row}))
            assertEquals(2,book.events.size)
            assertEquals(n,book.entries.size)
            repeat(n) { assertEquals(LifeEntry(metric,row,false,listOf(1),op),book.entries["$op-$it"]) }
            val u=book.runChange(book.undo())
            assertEquals(3,u.events.size)
            assertEquals(n,u.entries.size)
            assertTrue(u.entries.values.all { it.voided && it.revisions==listOf(1,2) })
        }
    }
    @Test fun badRowAndMalformedEnvelope() {
        for(i in listOf(0,249,499)) base.reject(base.batch(List(500){ if(it==i) row.copy(value="1e2") else row }))
        for(c in listOf(change.copy(reading=row),change.copy(reason="x"),change.copy(kind=null),
            change.copy(unit=null),change.copy(operation="bad"),change.copy(action=ADD,reading=row),
            change.copy(template=base.templates[metric]))) base.reject(c)
        val b=base.runChange(change)
        for(c in listOf(b.undo().copy(reason=""),b.undo().copy(rows=listOf(row)),b.undo().copy(unit=null))) b.reject(c)
    }
    @Test fun immutableReplayAndCollision() {
        val input=change.rows.toMutableList()
        val b=base.runChange(change.copy(rows=input))
        input.clear()
        assertEquals(change,b.events.last().change)
        assertSame(b,b.runChange(change))
        b.reject(change.copy(rows=change.rows.reversed()),"operation.conflict")
        b.reject(change.copy(expected=2),"operation.conflict")
        b.reject(b.command(op,ADD,metric,reading=row),"operation.conflict")
        val u=b.runChange(b.undo())
        assertSame(u,u.runChange(change))
        assertSame(u,u.runChange(b.undo()))
        u.reject(b.undo().copy(reason="other"),"operation.conflict")
        u.reject(u.undo().copy(operation=id(4)),"record.stateConflict")
        var replay=LifeBook(u.space,u.source)
        for(e in u.events) replay=replay.apply(e.change,e.accepted,e.saved)
        assertEquals(u.events,replay.events)
        assertEquals(u.entries,replay.entries)
    }
    @Test fun memberTemplateAndDomainCas() {
        base.reject(change.copy(space=id(9)),"session.locked")
        base.reject(change.copy(expected=0),"record.revisionConflict")
        base.reject(change.copy(target=id(9)),"record.stateConflict")
        val b=base.runChange(change)
        for(c in listOf(change,b.undo())) {
            val target=if(c==change) base else b
            target.reject(c.copy(unit="g"),"record.stateConflict")
            target.reject(c.copy(kind=LifeKind.STATE),"record.stateConflict")
        }
        b.reject(b.undo().copy(space=id(9)),"session.locked")
        val m=b.runChange(b.command(id(4),ADD,metric,reading=row))
        m.reject(b.undo(),"record.revisionConflict")
        m.reject(m.undo().copy(target=id(4)),"record.stateConflict")
        assertFalse(m.runChange(m.undo()).entries.getValue(id(4)+"-0").voided)
    }
    @Test fun anyRevisionBlocksWholeUndo() {
        val b=base.runChange(change)
        for(i in 0..1) for(action in listOf(EDIT,VOID)) {
            val key="$op-$i"
            val x=b.runChange(b.command(id(4),action,key,reading=if(action==EDIT) row.copy(value="1") else null,reason="x"))
            x.reject(x.undo(),"record.stateConflict")
            if(action==VOID) {
                val y=x.runChange(x.command(id(5),RESTORE,key,reason="x"))
                y.reject(y.undo(),"record.stateConflict")
            }
        }
    }
    @Test fun disabledAndHistory() {
        val b=base.runChange(change)
        val t=b.templates.getValue(metric)
        for(bad in listOf(t.copy(unit="g"),t.copy(kind=LifeKind.EVENT,unit="")))
            b.reject(b.command(id(4),CONFIGURE,metric,bad,reason="x"))
        val off=b.runChange(b.command(id(4),CONFIGURE,metric,t.copy(enabled=false),reason="x"))
        off.reject(off.batch(listOf(row)).copy(operation=id(5)),"record.stateConflict")
        assertTrue(off.visibleRows().isEmpty())
        assertEquals(2,off.items(metric).size)
        val u=off.runChange(off.undo())
        val r=u.runChange(u.command(id(5),RESTORE,"$op-1",reason="x"))
        assertEquals(LifeEntry(metric,change.rows.last(),false,listOf(1,3,4),op),r.entries["$op-1"])
    }
    @Test fun twoBatchesAndCapacity() {
        val a=base.runChange(change)
        var b=a.runChange(a.batch(change.rows).copy(operation=id(4)))
        assertEquals(2,b.runChange(b.undo()).visibleRows().size)
        while(b.events.size<1023) b=b.runChange(b.command(id(100+b.events.size),CONFIGURE,metric,
            b.templates.getValue(metric).copy(name="n"+b.events.size),reason="x"))
        val c=b.batch(List(500){row}).copy(operation=id(5))
        val full=b.runChange(c)
        assertSame(full,full.runChange(c))
        full.reject(full.undo(),"storage.failed")
        full.reject(full.batch(listOf(row)).copy(operation=id(6)),"storage.failed")
    }
}
