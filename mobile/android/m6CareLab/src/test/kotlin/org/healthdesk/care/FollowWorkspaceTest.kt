package org.healthdesk.care

import java.time.Instant
import java.time.LocalDate
import org.junit.Assert.*
import org.junit.Test

class FollowWorkspaceTest {
    private fun id(n:Int)="00000000-0000-0000-0000-"+n.toString().padStart(12,'0')
    private val space=id(1)
    private val now=Instant.parse("2026-12-28T12:00:00Z")
    private fun CareBook.put(edit:CareEdit)=apply(edit,CareSource.SELF_MANUAL,now)
    @Test fun composeFollowActionsPreserveOriginalTextAndHistory() {
        var book=CareBook(space)
        val all=FollowWorkspace.from(book)
        val add=all.create(id(3),id(4),"2026-12-30","原文  A")
        assertEquals(add,all.create(id(3),id(4),"2026-12-30","原文  A"))
        book=book.put(add);val open=FollowWorkspace.from(book)
        val postpone=open.revise(id(3),id(5),CareAction.POSTPONE,"2027-01-02","家庭安排")
        assertEquals("原文  A",(postpone.value as FollowPlan).reason)
        book=book.put(postpone)
        val dismissed=FollowWorkspace.from(book).revise(id(3),id(6),CareAction.DISMISS,"","不再提醒")
        book=book.put(dismissed)
        val resumed=FollowWorkspace.from(book).revise(id(3),id(7),CareAction.RESTORE,"","人工恢复")
        book=book.put(resumed)
        val page=FollowWorkspace.from(book)
        assertEquals(1,page.plans.size)
        assertEquals(listOf(CareAction.RESTORE,CareAction.DISMISS,CareAction.POSTPONE,CareAction.ADD),page.history(id(3)).map{it.edit.action})
        assertEquals(FollowStatus.OPEN,(page.plans.single().value as FollowPlan).status)
        assertEquals("2026-12-30",(page.history(id(3)).last().value as FollowPlan).due.toString())
    }
    @Test fun scopesAndVersionsComeFromWholeMemberBookWithoutDisclosingOtherDomains() {
        val original=CareBook(space)
        val first=FollowWorkspace.from(original)
        val other=CareEdit(space,id(8),id(9),0,null,CareAction.ADD,DosePlan("not for follow UI",java.time.LocalTime.NOON,LocalDate.of(2026,12,28),null,true),"")
        val next=original.put(other);val view=FollowWorkspace.from(next)
        assertTrue(view.plans.isEmpty());assertTrue(view.history(id(8)).isEmpty())
        val stale=first.create(id(3),id(4),"2026-12-30","reason")
        assertEquals("record.revisionConflict",assertThrows(CareRejection::class.java){next.put(stale)}.code)
        val fresh=view.create(id(3),id(5),"2026-12-30","reason")
        assertEquals(1,fresh.expected)
        assertEquals("session.locked",assertThrows(CareRejection::class.java){CareBook(id(2)).put(fresh)}.code)
    }
    @Test fun noCascadeOrCompletionFromReminderOrUnverifiedFact() {
        val start=FollowWorkspace.from(CareBook(space))
        val book=CareBook(space).put(start.create(id(3),id(4),"2026-12-30","reason"))
        val v=FollowWorkspace.from(book)
        assertEquals("record.stateConflict",assertThrows(CareRejection::class.java){v.revise(id(3),id(6),CareAction.FINISH,"","notification")}.code)
        assertEquals("input.invalid",assertThrows(CareRejection::class.java){v.create(id(7),id(8),"2026-02-30","synthetic")}.code)
        assertEquals("record.stateConflict",assertThrows(CareRejection::class.java){book.put(v.revise(id(3),id(7),CareAction.POSTPONE,"2026-12-29","earlier"))}.code)
        val saved=book.revisions.single()
        assertNull((saved.value as FollowPlan).completion)
        assertEquals(CareSource.SELF_MANUAL,saved.source)
    }
}
