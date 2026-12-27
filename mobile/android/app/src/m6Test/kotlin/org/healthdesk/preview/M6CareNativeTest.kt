package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.security.SecureRandom
import java.time.*
import org.healthdesk.care.*
import org.junit.Assert.*
import org.junit.Test

/** Uses the same actual encrypted Room path as M6 06a instrumented tests. No real data. */
class M6CareNativeTest {
    private val ctx=InstrumentationRegistry.getInstrumentation().targetContext
    private val ids=Slot.entries.associateWith { newId() }
    private val keys=Slot.entries.associateWith { ByteArray(32).also(SecureRandom()::nextBytes) }
    private fun open(slot:Slot=Slot.A,create:Boolean=true):OpenMember {
        System.loadLibrary("sqlcipher")
        val id=ids.getValue(slot)
        return MemberStore.attach(ctx,ctx.noBackupFilesDir.resolve(id).path,slot,id,keys.getValue(slot).copyOf(),create)
    }
    private val day=LocalDate.now()
    private fun reject(code:String,run:()->Unit) {
        val err=runCatching(run).exceptionOrNull()
        assertTrue("expected "+code+", got "+err,err is LocalFailure && err.failure.definition.code==code)
    }
    private fun request(space:String,value:CareValue,expected:Int=0)=
        CareEdit(space,newId(),newId(),expected,null,CareAction.ADD,value,"")

    @Test fun memberJournalReopenIsolationRollbackAndOriginalOperation() {
        val firstRequest=request(ids.getValue(Slot.A),DosePlan("synthetic dose",LocalTime.of(9,0),day,null,true))
        open().use { a -> open(Slot.B).use { b ->
            val store=a.measurements.care
            assertTrue(store.read { true }.events.isEmpty())
            a.verifyEmptyScope() // A read cannot create the experimental table.
            var initialChecks=0
            reject("session.locked"){store.change(firstRequest){++initialChecks==1}}
            assertTrue(store.read { true }.events.isEmpty())
            a.verifyEmptyScope() // DDL + initial write must roll back together.
            val first=store.change(firstRequest){true}
            assertEquals(CareSource.SELF_MANUAL,first.source)
            assertEquals(first,store.change(firstRequest){true})
            reject("operation.conflict"){store.change(firstRequest.copy(value=DosePlan("changed",LocalTime.of(9,0),day,null,true))){true}}
            reject("session.locked"){b.measurements.care.change(firstRequest){true}}
            assertTrue(b.measurements.care.read { true }.events.isEmpty())
            assertEquals(CareSource.CAREGIVER_MANUAL,b.measurements.care.change(request(b.spaceId,FollowPlan(day,"review"))){true}.source)
            reject("record.revisionConflict"){store.change(request(a.spaceId,FollowPlan(day,"review"))){true}}
            var calls=0
            val correction=CareEdit(a.spaceId,firstRequest.record,newId(),1,firstRequest.operation,CareAction.EDIT,
                DosePlan("corrected",LocalTime.of(9,0),day,null,true),"correction")
            reject("session.locked"){store.change(correction){++calls==1}}
            assertEquals(1,store.read { true }.book.revisions.size)
            val revised=store.change(correction){true}
            assertEquals("corrected",(revised.value as DosePlan).name)
            reject("restore.schemaUnsupported"){a.verifyEmptyScope()}
        } }
        open(create=false).use { a ->
            val book=a.measurements.care.read { true }.book
            assertEquals(2,book.revisions.size)
            assertEquals("synthetic dose",(book.revisions.first().value as DosePlan).name)
            assertEquals("corrected",(book.heads().single().value as DosePlan).name)
        }
    }

    @Test fun pinnedMeasurementReferenceResolvedNativelyAndVoidedRejected() {
        open().use { a ->
            val storage=a.measurements
            val store=storage.care
            val raw=ManualInput(Metric.pulse,"63","","","synthetic",day.toString(),"09:00","Asia/Shanghai",480)
            val original=storage.change(ManualChange(raw,a.spaceId)){true}
            val fact=CareLink(a.spaceId,LinkKind.MEASUREMENT,original.record,original.change.operation)
            reject("record.linkLost"){store.change(request(a.spaceId,FollowPlan(day,"review",link=fact.copy(revision=newId())))){true}}
            val follow=request(a.spaceId,FollowPlan(day,"review",link=fact))
            store.change(follow){true}
            val completed=CareEdit(a.spaceId,follow.record,newId(),1,follow.operation,CareAction.FINISH,
                FollowPlan(day,"review",FollowStatus.FINISHED,fact,fact.copy(record=newId())),"complete")
            reject("record.linkLost"){store.change(completed){true}}
            val second=storage.change(ManualChange(raw,a.spaceId)){true}
            val next=CareLink(a.spaceId,LinkKind.MEASUREMENT,second.record,second.change.operation)
            val void=second.next(ManualAction.VOID,"void")
            storage.change(void){true}
            reject("record.linkLost"){store.change(completed.copy(value=FollowPlan(day,"review",FollowStatus.FINISHED,fact,next))){true}}
            val third=storage.change(ManualChange(raw,a.spaceId)){true}
            val good=CareLink(a.spaceId,LinkKind.MEASUREMENT,third.record,third.change.operation)
            assertEquals(FollowStatus.FINISHED,(store.change(completed.copy(value=FollowPlan(day,"review",FollowStatus.FINISHED,fact,good))){true}.value as FollowPlan).status)
            assertEquals(2,store.read { true }.book.revisions.size)
        }
    }

    @Test fun foregroundReceiptIsolatedFromCareAndSettingsDefaultOff() {
        open().use { a ->
            val store=a.measurements.care
            val local=ZonedDateTime.now()
            val nowDay=local.toLocalDate()
            val clock=local.toLocalTime().withSecond(0).withNano(0)
            val req=request(a.spaceId,DosePlan("synthetic",clock,nowDay,null,true))
            store.change(req){true}
            val before=store.view { true }
            assertTrue(before.snapshot.rows.isEmpty())
            assertFalse(before.journal.settings.enabled)
            val settings=CareEvent.Settings(a.spaceId,newId(),before.journal.generation,ReminderSettings(enabled=true,medication=true))
            store.settings(settings){true}
            val view=store.view { true }
            val row=view.snapshot.rows.first { it.day==nowDay }
            val cmd=CareReceiptCommand(a.spaceId,newId(),view.snapshot.generation,0,view.from,view.snapshot.zone,row.key,ReceiptAction.ATTEMPT)
            val tried=store.receipt(cmd){true}
            assertEquals(NoticeStatus.OUTCOME_UNKNOWN,tried.state.status)
            assertEquals(tried,store.receipt(cmd){true})
            reject("record.stateConflict"){store.receipt(cmd.copy(operation=newId(),expected=1)){true}}
            val shown=store.receipt(cmd.copy(operation=newId(),expected=1,action=ReceiptAction.IN_APP_VISIBLE)){true}
            assertEquals(NoticeStatus.PENDING,shown.state.status)
            val ack=store.receipt(cmd.copy(operation=newId(),expected=2,action=ReceiptAction.ACKNOWLEDGE)){true}
            assertEquals(NoticeStatus.ACKNOWLEDGED,ack.state.status)
            val after=store.read { true }
            assertEquals(view.journal.book.revisions,after.book.revisions)
            assertEquals(3,after.reminders.revisions.size)
            assertEquals(1,after.book.heads().size)
        }
        open(create=false).use { a ->
            val reopened=a.measurements.care.read { true }
            assertEquals(NoticeStatus.ACKNOWLEDGED,reopened.reminders.states().single().status)
            assertEquals(3,reopened.reminders.revisions.size)
            assertEquals(1,reopened.book.heads().size)
        }
    }
}
