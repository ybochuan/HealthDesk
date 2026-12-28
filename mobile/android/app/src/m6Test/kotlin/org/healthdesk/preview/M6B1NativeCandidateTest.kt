package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.nio.file.Files
import java.security.SecureRandom
import java.time.*
import org.healthdesk.care.*
import org.healthdesk.contract.LeaseArbiter
import org.junit.After
import org.junit.Assert.*
import org.junit.Test

/**
 * Opt-in m6Test source ONLY: actual existing Room/SQLCipher/CareStore on new synthetic spaces.
 * New source is not yet Android compiled/run. No production UI, permission, notice, inventory,
 * external link resolution, backup import/export, or actual user member database.
 */
class M6B1NativeCandidateTest {
    private val ctx=InstrumentationRegistry.getInstrumentation().targetContext
    private val ids=Slot.entries.associateWith { newId() }
    private val keys=Slot.entries.associateWith { ByteArray(32).also(SecureRandom()::nextBytes) }
    private val day=LocalDate.parse("2026-12-28")
    private val moment=CareMoment(day,LocalTime.of(9,10),"Asia/Shanghai",480,Instant.parse("2026-12-28T01:10:00Z"))

    private fun open(slot:Slot=Slot.A,create:Boolean=true):OpenMember {
        System.loadLibrary("sqlcipher")
        val id=ids.getValue(slot)
        return MemberStore.attach(ctx,ctx.noBackupFilesDir.resolve(id).path,slot,id,keys.getValue(slot).copyOf(),create)
    }
    @After fun removeOnlyOwnedSyntheticFiles() {
        keys.values.forEach { it.fill(0) }
        val root=ctx.noBackupFilesDir.canonicalFile
        for(id in ids.values) for(suffix in listOf("","-journal","-wal","-shm")) {
            val file=File(root,id+suffix)
            assertEquals(root,file.canonicalFile.parentFile)
            assertFalse(Files.isSymbolicLink(file.toPath()))
            if(file.exists()) assertTrue("remove only the generated synthetic fixture",file.delete())
        }
    }
    private fun reject(code:String,run:()->Unit) {
        val e=runCatching(run).exceptionOrNull()
        assertTrue("expected "+code+", got "+e,e is LocalFailure && e.failure.definition.code==code)
    }
    private fun medicine()=MedicationFact(MedicineKind.MEDICATION,"synthetic medication",moment,
        "0003.00 unit","raw frequency",day,null,Adherence.UNKNOWN,"","原始\n备注",emptyList())
    private fun reaction(link:CareLink)=MedicationFact(MedicineKind.REACTION,"synthetic reaction",moment,
        "","",null,null,null,"","fixture reaction",listOf(link))
    private fun plan(enabled:Boolean)=DosePlan("synthetic plan",LocalTime.of(9,0),day,null,enabled)
    private fun add(space:String,value:CareValue,expected:Int)=CareEdit(space,newId(),newId(),expected,null,CareAction.ADD,value,"")
    private fun revise(before:CareVersion,expected:Int,action:CareAction,value:CareValue?)=
        CareEdit(before.edit.space,before.edit.record,newId(),expected,before.edit.operation,action,value,"fixture")
    private fun view(member:OpenMember,journal:CareJournal)=checkNotNull(B1ReadOnlyWorkspace.from(member.spaceId,journal,day))

    @Test fun existingCareStoreFactsPlansAndRevisionCountsReopen() {
        var frozen:List<CareEvent> = emptyList()
        open().use { a ->
            val store=a.measurements.care
            assertTrue(store.read { true }.events.isEmpty())
            a.verifyEmptyScope() // Empty read cannot create the pre-existing experimental table.
            val med=add(a.spaceId,medicine(),0)
            val first=store.change(med){true}
            assertEquals(CareSource.SELF_MANUAL,first.source)
            val j1=store.read { true }
            assertEquals(1,j1.book.revisions.size)
            // Change an OFF preference only; no notice generation or delivery.
            val j2=store.settings(CareEvent.Settings(a.spaceId,newId(),j1.generation,
                ReminderSettings(followClock=LocalTime.of(10,0)))){true}
            assertFalse(j2.settings.enabled)
            assertEquals(2,j2.events.size)
            assertEquals(1,j2.book.revisions.size)
            assertEquals(j1.generation+1,j2.generation)
            reject("record.revisionConflict"){store.change(add(a.spaceId,plan(true),j2.events.size)){true}}
            val p=store.change(add(a.spaceId,plan(true),j2.book.revisions.size)){true}
            val internal=CareLink(a.spaceId,LinkKind.MEDICATION,med.record,null)
            val react=add(a.spaceId,reaction(internal),2)
            val reactionVersion=store.change(react){true}
            assertEquals(reactionVersion,store.change(react){true})
            assertEquals(CareSource.SELF_MANUAL,reactionVersion.source)
            val j3=store.read { true }
            val v=view(a,j3)
            assertEquals(3,v.careRevisionCount)
            assertEquals(4,v.journalEventCount)
            assertEquals(1,v.medications.size)
            assertEquals(1,v.reactions.size)
            assertEquals(1,v.plans.size)
            assertEquals(Adherence.UNKNOWN,v.medications.single().fact.adherence)
            assertNull(v.reactions.single().fact.adherence)
            assertEquals(p.edit.record,v.plans.single().record)
            assertEquals(1,v.capacity.currentDefinitions)
            assertEquals(0,v.adherence.getValue(Adherence.YES))
            assertTrue(store.view { true }.snapshot.rows.isEmpty())
            assertTrue(j3.reminders.revisions.isEmpty())
            reject("input.invalid"){store.change(add(a.spaceId,reaction(internal).copy(dose="invalid"),3)){true}}
            val revised=medicine().copy(dose="0004.000 unit",adherence=Adherence.YES,note="explicit correction")
            val correction=revise(first,3,CareAction.EDIT,revised)
            reject("record.revisionConflict"){store.change(correction.copy(expected=1)){true}}
            reject("record.revisionConflict"){store.change(correction.copy(expected=j3.events.size)){true}}
            reject("record.revisionConflict"){store.change(correction.copy(parent=p.edit.operation)){true}}
            var checks=0
            reject("session.locked"){store.change(correction){++checks==1}}
            assertEquals(j3.events,store.read { true }.events)
            val corrected=store.change(correction){true}
            assertEquals(revised,corrected.value)
            val removed=store.change(revise(corrected,4,CareAction.VOID,null)){true}
            val hidden=view(a,store.read { true })
            assertFalse(hidden.medications.single().current)
            assertEquals(listOf(internal.record),hidden.reactions.single().unavailableMedicationTargets)
            assertTrue(hidden.reactions.single().current)
            assertEquals(0,hidden.adherence.values.sum())
            reject("record.linkLost"){store.change(add(a.spaceId,reaction(internal),5)){true}}
            val restored=store.change(revise(removed,5,CareAction.RESTORE,null)){true}
            assertEquals(revised,restored.value)
            val after=store.read { true }
            val present=view(a,after)
            assertEquals(listOf(medicine(),revised,revised,revised),present.medications.single().history.map{it.value})
            assertTrue(present.medications.single().current)
            assertEquals(1,present.adherence.getValue(Adherence.YES))
            assertTrue(present.reactions.single().unavailableMedicationTargets.isEmpty())
            assertEquals(listOf(internal),present.reactions.single().fact.links)
            assertEquals(6,present.careRevisionCount)
            assertEquals(7,present.journalEventCount)
            assertFalse(after.settings.enabled)
            assertTrue(after.reminders.revisions.isEmpty())
            frozen=after.events
            // Existing empty-scope backup fence remains; this is NOT T08 nonempty backup acceptance.
            reject("restore.schemaUnsupported"){a.verifyEmptyScope()}
        }
        open(create=false).use { a ->
            val reopened=a.measurements.care.read { true }
            assertEquals(frozen,reopened.events)
            val v=view(a,reopened)
            assertEquals("0003.00 unit",(v.medications.single().history.first().value as MedicationFact).dose)
            assertEquals("0004.000 unit",v.medications.single().fact.dose)
            assertEquals(4,v.medications.single().history.size)
            assertEquals(1,v.reactions.size)
            assertEquals(1,v.plans.size)
            assertFalse(reopened.settings.enabled)
        }
    }

    @Test fun plan100And101NeverTruncateOrBecomeDoseFacts() {
        open().use { a ->
            val s=a.measurements.care
            for(i in 0 until 100) s.change(add(a.spaceId,plan(i<50),i)){true}
            val first=view(a,s.read { true })
            assertEquals(B1PlanCapacity(100,50,50,0,B1DesktopCapacity.FITS_CURRENT_DEFINITION_LIMIT),first.capacity)
            assertEquals(100,first.plans.size)
            val last=s.change(add(a.spaceId,plan(false),100)){true}
            val before=s.read { true }
            val review=view(a,before)
            assertEquals(B1PlanCapacity(101,50,50,0,B1DesktopCapacity.REVIEW_REQUIRED),review.capacity)
            assertEquals(101,review.plans.size)
            assertEquals(101,review.plans.map{it.record}.toSet().size)
            assertEquals(0,review.adherence.values.sum())
            assertTrue(review.medications.isEmpty() && review.reactions.isEmpty())
            assertEquals(review,view(a,s.read { true }))
            assertEquals(before.events,s.read { true }.events)
            assertFalse(before.settings.enabled)
            assertTrue(before.reminders.revisions.isEmpty())
            val voided=s.change(revise(last,101,CareAction.VOID,null)){true}
            val hidden=view(a,s.read { true })
            assertEquals(100,hidden.capacity.currentDefinitions)
            assertEquals(1,hidden.capacity.archivedDefinitions)
            assertEquals(101,hidden.plans.size)
            assertEquals(2,hidden.plans.single{it.record==last.edit.record}.history.size)
            s.change(revise(voided,102,CareAction.RESTORE,null)){true}
            val final=s.read { true }
            val restored=view(a,final)
            assertEquals(101,restored.capacity.currentDefinitions)
            assertEquals(B1DesktopCapacity.REVIEW_REQUIRED,restored.capacity.desktop)
            assertEquals(103,final.events.size)
            assertEquals(3,restored.plans.single{it.record==last.edit.record}.history.size)
            assertFalse(final.settings.enabled)
        }
        open(create=false).use { a ->
            val stable=view(a,a.measurements.care.read { true })
            assertEquals(101,stable.plans.size)
            assertEquals(103,stable.careRevisionCount)
            assertEquals(B1DesktopCapacity.REVIEW_REQUIRED,stable.capacity.desktop)
        }
    }

    @Test fun actualStoreAndLeaseArbiterIsolationExternalProofRefusal() {
        // This exercises actual LeaseArbiter ordering + actual CareStore native scope.
        // It does NOT replace a real normal MemberGate credential/foreground/delivery run.
        var tick=1000L
        val arb=LeaseArbiter<Slot> { tick }
        fun active(slot:Slot)=arb.begin(slot,false).also{assertTrue(arb.approve(it));assertTrue(arb.deliver(it))}
        open().use { a -> open(Slot.B).use { b ->
            val asStore=a.measurements.care
            val bsStore=b.measurements.care
            val a1=active(Slot.A)
            val req=add(a.spaceId,medicine(),0)
            val first=arb.commit(a1,{true}){asStore.change(req){arb.active(a1)}}
            assertEquals(CareSource.SELF_MANUAL,first.source)
            arb.revoke(a1);tick++
            val b1=active(Slot.B)
            reject("session.locked"){asStore.read { arb.active(a1) }}
            assertTrue(runCatching{arb.commit(a1,{true}){asStore.change(req){arb.active(a1)}}}.isFailure)
            reject("session.locked"){arb.commit(b1,{true}){bsStore.change(req){arb.active(b1)}}}
            assertTrue(bsStore.read { arb.active(b1) }.events.isEmpty())
            val caregiver=arb.commit(b1,{true}){bsStore.change(add(b.spaceId,medicine(),0)){arb.active(b1)}}
            assertEquals(CareSource.CAREGIVER_MANUAL,caregiver.source)
            arb.revoke(b1);tick++
            val a2=active(Slot.A)
            assertNotEquals(a1.epoch,a2.epoch)
            assertFalse(arb.active(a1));assertFalse(arb.active(b1))
            val current=asStore.read { arb.active(a2) }
            assertEquals(1,current.events.size)
            assertEquals(first,current.book.revisions.single())
            val denied=listOf(LinkKind.EPISODE,LinkKind.SYMPTOM,LinkKind.ENCOUNTER,LinkKind.REPORT)
            for(kind in denied) {
                val pin=if(kind in setOf(LinkKind.ENCOUNTER,LinkKind.REPORT))newId() else null
                val external=CareLink(a.spaceId,kind,newId(),pin)
                reject("record.linkLost"){arb.commit(a2,{true}){
                    asStore.change(add(a.spaceId,medicine().copy(links=listOf(external)),1)){arb.active(a2)}
                }}
            }
            val wrong=CareLink(b.spaceId,LinkKind.MEDICATION,caregiver.edit.record,null)
            reject("record.linkLost"){arb.commit(a2,{true}){
                asStore.change(add(a.spaceId,reaction(wrong),1)){arb.active(a2)}
            }}
            assertEquals(current.events,asStore.read { arb.active(a2) }.events)
            assertNull(B1ReadOnlyWorkspace.from(b.spaceId,current,day))
            assertTrue(runCatching{arb.commit(a2,{false}){asStore.change(req){false}}}.isFailure)
            arb.revoke(a2)
            reject("session.locked"){asStore.read { arb.active(a2) }}
            // Only a new active B ticket reads B again; no old delivery is accepted as new current.
            tick++;val b2=active(Slot.B)
            assertEquals(listOf(caregiver),bsStore.read { arb.active(b2) }.book.revisions)
            arb.revoke(b2)
        } }
    }
}
