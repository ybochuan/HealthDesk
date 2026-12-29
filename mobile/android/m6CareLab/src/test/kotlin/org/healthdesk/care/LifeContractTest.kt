package org.healthdesk.care

import java.time.*
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

class LifeContractTest {
    private fun id()=UUID.randomUUID().toString()
    private val space=id()
    private val empty=LifeBook(space,CareSource.SELF_MANUAL)
    private val now=LocalDateTime.parse("2024-03-01T01:00")
    private val day=now.toLocalDate()
    private val water=LifeTemplate("Water",LifeKind.QUANTITY,"mL",true,true)
    private val metric=id()
    private val define=empty.command(metric,LifeAction.DEFINE,"",water)
    private fun save(b:LifeBook,c:LifeChange)=b.apply(c,now,Instant.EPOCH)
    private fun start(t:LifeTemplate=water)=save(empty,define.copy(template=t))
    private fun row(v:String?,time:String="00:00",date:String="2024-03-01")=LifeReading(date,time,v,"原文")
    private fun add(b:LifeBook,r:LifeReading,op:String=id())=save(b,b.command(op,LifeAction.ADD,metric,reading=r))
    private fun reject(code:String,block:()->Unit) {
        assertEquals(code,assertThrows(CareRejection::class.java,block).code)
    }
    @Test fun zeroUnknownAndExactSum() {
        val b=add(add(add(add(start(),row("0.00")),row(null)),row("0.100000")),row("0.200000"))
        val days=b.trend(metric,day,2)
        assertEquals(LifeDay(day.minusDays(1),null,0,emptyList()),days.first())
        assertEquals("0.3",days.last().value)
        assertEquals(1,days.last().unknown)
        assertTrue("0.00" in days.last().values)
        val huge=add(add(b,row("999999999999.999999")),row("0.000001"))
        assertEquals("1000000000000.3",huge.trend(metric,day,1).single().value)
        assertEquals(6,huge.entries.size)
        val unknown=add(start(),row(null)).trend(metric,day,1).single()
        assertNull(unknown.value)
        assertEquals(1,unknown.unknown)
    }
    @Test fun durationSplitsProjectionOnly() {
        val b=start(LifeTemplate("Minutes",LifeKind.DURATION,"",true))
        val r=row("0090","23:30","2024-02-29")
        val done=add(b,r)
        assertEquals(r,done.entries.values.single().reading)
        assertEquals(listOf("30","60"),done.trend(metric,day,2).map { it.value })
        assertEquals(1,done.visibleRows().map { it.first }.distinct().size)
        assertEquals(listOf("30",null),add(b,r.copy(value="30")).trend(metric,day,2).map { it.value })
        add(b,row("1440","01:00","2024-02-29"))
        for(v in listOf("91","1441","1.5","00000","-1")) reject("input.invalid") { add(b,r.copy(value=v)) }
    }
    @Test fun globalCasAndOperationScope() {
        val b=start()
        val c=b.command(id(),LifeAction.ADD,metric,reading=row("1"))
        val one=save(b,c)
        val entry=c.operation+"-0"
        val edit=one.command(id(),LifeAction.EDIT,entry,reading=row("2"),reason="fix")
        val both=add(one,row("3"))
        reject("record.revisionConflict") { save(both,edit) }
        reject("record.revisionConflict") { save(both,edit.copy(expected=1)) }
        reject("session.locked") { save(both,c.copy(space=id())) }
        reject("operation.conflict") { save(both,c.copy(reading=row("4"))) }
        assertSame(both,save(both,c))
        val changed=save(both,edit.copy(expected=3))
        assertEquals(listOf(1,3),changed.entries.getValue(entry).revisions)
        assertEquals("1",changed.events[1].change.reading?.value)
        assertEquals("5",changed.trend(metric,day,1).single().value)
    }
    @Test fun disableKeepsHistoryAndLocksKindUnit() {
        val op=id()
        val b=add(start(),row("0"),op)
        val e=op+"-0"
        val cfg=b.command(id(),LifeAction.CONFIGURE,metric,water.copy(enabled=false,name="Water log"),reason="archive")
        for(t in listOf(water.copy(unit="L"),water.copy(kind=LifeKind.STATE,unit=""),water.copy(water=false),water))
            reject("input.invalid") { save(b,cfg.copy(template=t)) }
        val off=save(b,cfg)
        assertTrue(off.visibleRows().isEmpty())
        assertEquals("0",off.trend(metric,day,1).single().value)
        reject("record.stateConflict") { add(off,row("2")) }
        reject("record.stateConflict") { save(off,off.command(id(),LifeAction.EDIT,e,reading=row("1"),reason="x")) }
        reject("record.stateConflict") { save(off,off.command(id(),LifeAction.DEFINE,"",water)) }
        reject("record.stateConflict") { save(off,off.command(id(),LifeAction.DEFINE,"",water.copy(name="water LOG",water=false))) }
        val void=save(off,off.command(id(),LifeAction.VOID,e,reason="void"))
        assertNull(void.trend(metric,day,1).single().value)
        val revived=save(void,void.command(id(),LifeAction.RESTORE,e,reason="restore"))
        assertEquals(listOf(1,3,4),revived.entries.getValue(e).revisions)
        assertTrue(revived.visibleRows().isEmpty())
        assertEquals(1,save(revived,cfg.copy(operation=id(),expected=5,template=water)).visibleRows().size)
    }
    @Test fun strictGrammarAndStateEventCounts() {
        val b=start()
        for(v in listOf("","-1","1e2","1.","١","1234567890123","1.0000000","NaN"))
            reject("input.invalid") { add(b,row(v)) }
        for(r in listOf(row(null,"01:01"),row("1","1:00"),row("1","24:00"),row("1","00:00","2023-02-29"),
            row("2").copy(note="\uD800"),row("1").copy(note="x".repeat(501)))) reject("input.invalid") { add(b,r) }
        for(kind in listOf(LifeKind.STATE,LifeKind.EVENT)) {
            val t=LifeTemplate("Sample",kind,"",true)
            reject("input.invalid") { start(t.copy(unit="x")) }
            val base=start(t)
            reject("input.invalid") { add(base,row(" ")) }
            val sample=add(add(add(base,row("sample")),row(null)),row("0"))
            assertEquals("2",sample.trend(metric,day,1).single().value)
        }
    }

    @Test fun closedEventReplayAndCapacity() {
        val b=add(add(start(),row("000.000000")),row(null))
        val off=save(b,b.command(id(),LifeAction.CONFIGURE,metric,water.copy(enabled=false),reason="fixture"))
        val reopened=off.events.fold(empty) { a,e -> LifeCodec.replay(a,e.change.operation,LifeCodec.encode(e)) }
        assertEquals(off.events,reopened.events)
        assertEquals(off.entries,reopened.entries)
        assertTrue(reopened.visibleRows().isEmpty())
        val bytes=LifeCodec.encode(b.events.first())
        for(other in listOf(b,LifeBook(id(),empty.source),LifeBook(space,CareSource.CAREGIVER_MANUAL))) {
            reject("storage.failed") { LifeCodec.replay(other,metric,bytes) }
        }
        reject("storage.failed") { LifeCodec.replay(empty,id(),bytes) }
        for(bad in listOf(bytes+0.toByte(),bytes.copyOf(10),ByteArray(8193),bytes.clone().also { it[3]=2 })) {
            reject("storage.failed") { LifeCodec.replay(empty,metric,bad) }
        }
        var full=start()
        repeat(1023) { full=add(full,row("999999999999.999999")) }
        assertEquals("1022999999999999.998977",full.trend(metric,day,1).single().value)
        reject("storage.failed") { add(full,row("0")) }
        assertSame(full,save(full,define))
        assertEquals(1024,full.events.size)
        assertEquals(6,LifeAction.entries.size)
    }
}
