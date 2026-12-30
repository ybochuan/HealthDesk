package org.healthdesk.care

import java.time.*
import java.util.UUID
import org.junit.Assert.*
import org.junit.Test

class EncounterContractTest {
    private fun id()=UUID.randomUUID().toString()
    private val record=id()
    private val b=EncounterBook(id(),CareSource.SELF_MANUAL)
    private val now=LocalDateTime.parse("2026-12-29T12:00")
    private val at=Instant.parse("2026-12-29T12:00:00Z")
    private val row=EncounterRow("2024-02-29","  Fixture  ","","","reason"," A\nB "," 原文 ","","")
    private fun EncounterBook.put(e:EncounterEdit)=apply(e,now,at)
    private fun EncounterBook.add(r:EncounterRow)=put(command(record,id(),EncounterAction.CREATE,r,""))
    private fun reject(code:String="input.invalid",run:()->Unit) {
        assertEquals(code,assertThrows(CareRejection::class.java) { run() }.code)
    }
    @Test fun strictDatesAndRequiredText() {
        for(day in listOf("","2026-02-29","2026-12-30","0000-01-01","2024-2-29"))
            reject { b.add(row.copy(date=day)) }
        reject { b.add(row.copy(hospital=" ")) }
        reject { b.add(row.copy(reason="\n")) }
    }
    @Test fun originalTextAndLimits() {
        val max=row.copy(hospital="😀".repeat(120),advice="😀".repeat(2000))
        val v=b.add(max).heads.single()
        assertEquals(max,v.row)
        assertEquals("",v.row.revisit)
        for(r in listOf(max.copy(hospital=max.hospital+"x"),max.copy(advice=max.advice+"x"),
            row.copy(department="a\nb"),row.copy(doctor="x\t"),row.copy(note="\u0000"),row.copy(revisit="\uD800")))
            reject { b.add(r) }
    }
    @Test fun historyAndConflicts() {
        val e=b.command(record,id(),EncounterAction.CREATE,row,"")
        val one=b.put(e)
        assertSame(one,one.put(e))
        reject("session.locked") { one.put(e.copy(space=id())) }
        reject("operation.conflict") { one.put(e.copy(record=id())) }
        reject("record.revisionConflict") { one.put(e.copy(operation=id())) }
        val edit=one.command(record,id(),EncounterAction.EDIT,row.copy(note="fixture"),"why")
        reject { one.put(edit.copy(row=row)) }
        reject { one.put(edit.copy(reason=" ")) }
        reject("record.revisionConflict") { one.put(edit.copy(parent=id())) }
        val two=one.put(edit)
        val void=two.put(two.command(record,id(),EncounterAction.VOID,null,"fixture"))
        assertTrue(void.heads.single().voided)
        reject("record.stateConflict") { void.put(void.command(record,id(),EncounterAction.EDIT,row,"why")) }
        val restored=void.put(void.command(record,id(),EncounterAction.RESTORE,null,"fixture"))
        assertEquals(edit.row,restored.heads.single().row)
        assertEquals(row,restored.history(record).first().row)
        assertEquals(4,restored.size)
    }
    @Test fun existingUnlinkedFollow() {
        val initial=CareBook(b.space)
        fun CareBook.commit(e:CareEdit)=apply(e,b.source,at)
        val create=FollowWorkspace.from(initial).create(record,id(),"2027-01-01"," A ")
        val one=initial.commit(create)
        val edit=FollowWorkspace.from(one).revise(record,id(),CareAction.POSTPONE,"2027-01-02","why")
        val extra=one.commit(FollowWorkspace.from(one).create(id(),id(),"2027-01-01","B"))
        reject("record.revisionConflict") { extra.commit(edit) }
        val plan=FollowWorkspace.from(one.commit(edit)).plans.single().value as FollowPlan
        assertNull(plan.link);assertNull(plan.completion);assertEquals(" A ",plan.reason)
        reject("record.stateConflict") { FollowWorkspace.from(one).revise(record,id(),CareAction.FINISH,"","fixture") }
    }
    @Test fun replaySourceAndLimits() {
        val huge="😀".repeat(2000)
        val wide=row.copy(reason=huge,advice=huge,diagnosis=huge,note=huge,revisit=huge)
        val v=b.add(wide).heads.single()
        val bytes=EncounterCodec.encode(v)
        val op=v.edit.operation
        assertEquals(v,EncounterCodec.replay(b,op,bytes).heads.single())
        reject("storage.failed") { EncounterCodec.replay(b,id(),bytes) }
        reject("storage.failed") { EncounterCodec.replay(b,op,bytes+1.toByte()) }
        reject("storage.failed") { EncounterCodec.replay(EncounterBook(b.space,CareSource.CAREGIVER_MANUAL),op,bytes) }
        reject("storage.failed") { EncounterCodec.replay(EncounterBook(id(),b.source),op,bytes) }
        var full=b
        repeat(1024) { full=full.put(full.command(id(),id(),EncounterAction.CREATE,row,"")) }
        reject("storage.failed") { full.put(full.command(id(),id(),EncounterAction.CREATE,row,"")) }
        var heavy=b
        repeat(4*1024*1024/bytes.size) { heavy=heavy.put(heavy.command(id(),id(),EncounterAction.CREATE,wide,"")) }
        reject("storage.failed") { heavy.put(heavy.command(id(),id(),EncounterAction.CREATE,wide,"")) }
    }
}
