package org.healthdesk.care

import java.time.*
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

class MealContractTest {
    private fun id()=UUID.randomUUID().toString()
    private val space=id()
    private val empty=MealBook(space,CareSource.SELF_MANUAL)
    private val now=LocalDateTime.parse("2026-12-28T21:00")
    private val drink=MealFood("Water",true,"00125.000000","mL")
    private val food=MealFood("Food",false,null,"")
    private val clock=MealTiming("2026-12-27T23:45","2026-12-28T00:30","2026-12-27",null)
    private val meal=MealRow(MealKind.DINNER,listOf(food,drink),listOf("raw"),"Home","原文",null,clock)
    private val template=meal.copy(name="Sample",meal=null)
    private fun save(b:MealBook,c:MealEdit)=b.apply(c,now,Instant.EPOCH)
    private fun create(b:MealBook,r:MealRow,record:String=id())=save(b,b.command(record,id(),MealAction.CREATE,r,""))
    private fun change(b:MealBook,key:String,a:MealAction,r:MealRow?=null)=save(b,b.command(key,id(),a,r,"fixture"))
    private fun reject(code:String,block:()->Unit) {
        assertEquals(code,assertThrows(CareRejection::class.java,block).code)
    }

    @Test fun templateRevisionIsPinnedAndRecheckedOnCreateOnly() {
        val t=id();val m=id()
        val one=create(empty,template,t)
        val snap=one.copyTemplate(t,clock.start)
        assertEquals(MealOrigin(t,1),snap.meal?.origin)
        val two=create(one,snap,m)
        val updated=change(two,t,MealAction.EDIT,template.copy(foods=listOf(food)))
        assertEquals(drink,updated.history(m).single().row.foods.last())
        reject("record.stateConflict") { create(updated,snap) }
        reject("record.stateConflict") { change(updated,m,MealAction.EDIT,meal) }
        reject("record.stateConflict") { change(updated,m,MealAction.EDIT,template) }
        val fresh=updated.copyTemplate(t,clock.start)
        val gone=change(updated,t,MealAction.VOID)
        reject("record.stateConflict") { create(gone,fresh) }
        reject("record.stateConflict") { gone.copyTemplate(t,clock.start) }
        val revised=change(gone,m,MealAction.EDIT,snap.copy(note="correction"))
        val restored=change(revised,t,MealAction.RESTORE)
        assertEquals(MealOrigin(t,4),restored.copyTemplate(t,clock.start).meal?.origin)
        assertEquals(MealOrigin(t,1),restored.history(m).last().row.meal?.origin)
        reject("record.stateConflict") { create(restored,fresh) }
        reject("record.stateConflict") { restored.copyTemplate(m,clock.start) }
    }

    @Test fun ownerDayAndDrinkCountAreIndependent() {
        val id=id()
        val b=create(empty,meal,id)
        val stats=b.stats(now.toLocalDate(),3)
        assertEquals(1,stats.count)
        assertEquals(1,stats.drinks)
        assertEquals(listOf(emptyList(),listOf("23:45"),emptyList()),stats.days)
        val moved=change(b,id,MealAction.EDIT,meal.copy(meal=clock.copy(day="2026-12-26")))
        assertEquals(listOf("23:45"),moved.stats(now.toLocalDate(),3).days.first())
        val gone=change(moved,id,MealAction.VOID)
        assertEquals(0,gone.stats(now.toLocalDate(),3).count)
        val restored=change(gone,id,MealAction.RESTORE)
        assertEquals(4,restored.history(id).size)
        assertEquals(meal,restored.history(id).first().row)
        assertTrue(restored.similar(meal,null))
        assertFalse(restored.similar(meal,id))
    }

    @Test fun strictFieldsAndClock() {
        val max=meal.copy(foods=List(40){drink},tags=List(20){"t$it"})
        create(empty,max)
        create(empty,meal.copy(foods=listOf(food,drink.copy(amount="0.00"))))
        for(r in listOf(max.copy(foods=max.foods+food),max.copy(tags=max.tags+"more"),
            meal.copy(foods=emptyList()),meal.copy(tags=listOf("tag"," tag ")),meal.copy(note="\uD800"),
            meal.copy(foods=listOf(drink.copy(unit=""))),meal.copy(foods=listOf(food.copy(unit="g"))),
            meal.copy(foods=listOf(drink.copy(amount="1.0000001"))),meal.copy(name="both"),meal.copy(meal=null),
            meal.copy(meal=clock.copy(end="2026-12-28T21:01")),meal.copy(meal=clock.copy(day="2026-12-29")),
            meal.copy(meal=clock.copy(start="2026-02-29T11:00")),meal.copy(meal=clock.copy(end="2026-12-27T23:44"))))
            reject("input.invalid") { create(empty,r) }
    }

    @Test fun memberLocalOperationAndRevision() {
        val c=empty.command(id(),id(),MealAction.CREATE,meal,"")
        val b=save(empty,c)
        assertSame(b,save(b,c))
        reject("operation.conflict") { save(b,c.copy(record=id())) }
        reject("session.locked") { save(b,c.copy(space=id())) }
        val edit=b.command(c.record,id(),MealAction.EDIT,meal.copy(note="changed"),"sample")
        reject("record.revisionConflict") { save(b,edit.copy(parent=id())) }
        reject("record.revisionConflict") { save(b,edit.copy(expected=0)) }
        assertEquals(2,save(create(b,template),edit).history(c.record).size)
    }

    @Test fun immutableReplayAndCapacity() {
        val foods=mutableListOf(food,drink)
        val tags=mutableListOf("sample")
        val key=id()
        val b=create(empty,meal.copy(foods=foods,tags=tags),key)
        foods.clear();tags.clear()
        val v=b.heads.single()
        assertEquals(2,v.row.foods.size)
        assertEquals(listOf("sample"),v.row.tags)
        val op=v.edit.operation
        val bytes=MealCodec.encode(v)
        assertEquals(v,MealCodec.replay(empty,op,bytes).heads.single())
        for(other in listOf(b,MealBook(id(),empty.source),MealBook(space,CareSource.CAREGIVER_MANUAL)))
            reject("storage.failed") { MealCodec.replay(other,op,bytes) }
        reject("storage.failed") { MealCodec.replay(empty,id(),bytes) }
        for(bad in listOf(bytes+0.toByte(),bytes.copyOf(11),ByteArray(MealCodec.MAX_BYTES+1)))
            reject("storage.failed") { MealCodec.replay(empty,op,bad) }
        var full=b
        repeat(1023) { full=create(full,meal) }
        reject("storage.failed") { create(full,meal) }
        assertSame(full,save(full,v.edit))
        val large=meal.copy(foods=List(40){drink.copy(name="😀".repeat(100),unit="😀".repeat(20))},
            note="😀".repeat(1000),tags=List(20){"😀".repeat(30)+it})
        val sample=create(empty,large).heads.single()
        val n=16*1024*1024/MealCodec.encode(sample).size
        assertTrue(n in 1..1023)
        var capped=empty
        repeat(n) { capped=create(capped,large) }
        reject("storage.failed") { create(capped,large) }
    }
}
