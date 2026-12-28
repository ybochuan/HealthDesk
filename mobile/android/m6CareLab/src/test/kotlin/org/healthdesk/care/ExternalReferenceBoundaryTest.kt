package org.healthdesk.care

import java.time.Instant
import java.time.LocalDate
import org.junit.Assert.*
import org.junit.Test

/** Synthetic negative controls of the reducer boundary. A fact set here is a test stand-in
 * for native authority, never equivalent to Health Connect permission or a BLE review. */
class ExternalReferenceBoundaryTest {
    private fun id(n:Int)="00000000-0000-0000-0000-"+n.toString().padStart(12,'0')
    private val a=id(1)
    private val at=Instant.parse("2026-12-28T12:00:00Z")
    private val day=LocalDate.parse("2026-12-29")
    private fun open()=CareJournal(a,CareSource.SELF_MANUAL).append(CareEvent.Record(
        CareEdit(a,id(3),id(4),0,null,CareAction.ADD,FollowPlan(day,"review"),""),
        CareSource.SELF_MANUAL,at,emptySet()))
    private fun completion(link:CareLink)=CareEdit(a,id(3),id(5),1,id(4),CareAction.FINISH,
        FollowPlan(day,"review",FollowStatus.FINISHED,completion=link),"manual review")
    private fun event(link:CareLink,facts:Set<CareLink> = emptySet(),source:CareSource=CareSource.SELF_MANUAL)=
        CareEvent.Record(completion(link),source,at,facts)

    @Test fun sourceShapedIdentityAndOpaqueUuidCannotCreateBusinessEvidence() {
        val before=open()
        val providerLike=listOf(
            CareLink(a,LinkKind.MEASUREMENT,"android.hc.v1:external-record","1"),
            CareLink(a,LinkKind.MEASUREMENT,"fixture.scale",null),
            // A platform may use a UUID that looks like a native record ID. Shape alone is not evidence.
            CareLink(a,LinkKind.MEASUREMENT,id(7),id(8)))
        providerLike.forEach { link ->
            assertThrows(CareRejection::class.java) { before.append(event(link)) }
            assertEquals(FollowStatus.OPEN,(before.book.heads().single().value as FollowPlan).status)
            assertEquals(1,before.events.size)
        }
        assertTrue(before.reminders.revisions.isEmpty())
    }
    @Test fun simulatedNativeProofMustMatchMemberRevisionAndJournalSource() {
        val before=open()
        val exact=CareLink(a,LinkKind.MEASUREMENT,id(7),id(8))
        val foreign=exact.copy(space=id(2))
        val anotherRevision=exact.copy(revision=id(9))
        assertEquals("record.linkLost",assertThrows(CareRejection::class.java) {
            before.append(event(exact,setOf(foreign)))
        }.code)
        assertEquals("record.linkLost",assertThrows(CareRejection::class.java) {
            before.append(event(exact,setOf(anotherRevision)))
        }.code)
        assertEquals("session.locked",assertThrows(CareRejection::class.java) {
            before.append(event(exact,setOf(exact),CareSource.CAREGIVER_MANUAL))
        }.code)
        // Positive control supplies the exact synthetic fact from the imagined native resolver.
        // No platform SDK credential, real measurement, or native lease is exercised here.
        val admitted=event(exact,setOf(exact))
        val after=before.append(admitted)
        assertEquals(FollowStatus.FINISHED,(after.book.heads().single().value as FollowPlan).status)
        assertEquals(FollowStatus.OPEN,(after.book.revisions.first().value as FollowPlan).status)
        assertEquals(exact,(after.book.revisions.last().value as FollowPlan).completion)
        assertSame(after,after.append(admitted))
        assertEquals(2,after.events.size)
        assertTrue(after.reminders.revisions.isEmpty())
    }
}
