package org.healthdesk.contract.vendor

import org.healthdesk.contract.*
import org.junit.Assert.*
import org.junit.Test
import java.time.LocalDate

class PagesTest {
    private val key = Key(source, "writer", "id")
    private val at = SleepMoment(start, 0, "UTC")
    private val weight = Weight(at, "60125.00", "g", 2)
    private val row = Reading(key, "client", 1, weight)
    private val ticket = (plan(grant,live,matrix()) as Ready).ticket
    private val first = Cursor(ticket, "p0", "c0")
    private val base = Page(first, null, "c0", listOf(row))

    @Test fun exactRawAndTimeOnly() {
        assertTrue(weight.valid(window,end))
        for (bad in listOf(weight.copy(scale=1),weight.copy(unit="lb"),weight.copy(text="060.00"),
            weight.copy(text="1e2"),weight.copy(at=at.copy(instant=end)),
            weight.copy(at=at.copy(instant=start.plusNanos(1))),weight.copy(at=at.copy(offsetMinutes=60)))) {
            assertFalse(bad.valid(window,end))
        }
    }

    @Test fun sleepAndDayUseExistingRules() {
        val wake = at.copy(instant=end)
        val sleep = Sleep(at,wake,listOf(SleepStage("light",start,end)))
        assertTrue(sleep.valid(window,end))
        assertFalse(Sleep(at,wake,listOf(SleepStage("other",start,end))).valid(window,end))
        val sample = StepSample(LocalDate.parse("2026-12-01"),at,wake,0,StepPresence.VALUE,"count",
            DailyStepRules.RULE,true,listOf(StepOrigin("writer",null,StepOriginKind.VENDOR_APP,1,"UTC")))
        assertTrue(Steps(sample).valid(window,end))
        assertFalse(Steps(sample).valid(window,end.minusSeconds(1)))
        assertFalse(Steps(sample.copy(completeSources=false)).valid(window,end))
        assertFalse(Steps(sample.copy(presence=StepPresence.NO_RECORD)).valid(window,end))
    }

    @Test fun baselineThenChangesAndReplay() {
        val f = Fixture(first, matrix())
        assertEquals(Applied, f.read(first,{live}) { base.copy(nextPage="p1") })
        assertEquals(Cursor(ticket,"p1","c0"),f.cursor)
        assertEquals(Stopped, f.read(first,{live}) { error("stale request") })
        val second = f.cursor
        assertEquals(Applied, f.read(second,{live}) { base.copy(expected=second) })
        assertEquals(Cursor(ticket,null,"c0"),f.cursor)
        assertEquals(row,f.head(key))
        assertEquals(Applied, f.read(f.cursor,{live}) { Page(f.cursor,null,"c1",emptyList()) })
        assertEquals(row,f.head(key))
        assertEquals("c1",f.cursor.change)
    }

    @Test fun invalidOrStalePageNeverAdvances() {
        val f = Fixture(first,matrix())
        for (bad in listOf(base.copy(nextPage="p0"),base.copy(change="c1"),
            base.copy(expected=first.copy(change="wrong")),
            base.copy(rows=listOf(row,row.copy(key=key.copy(source=source.copy(accountPartition="other"))))),
            base.copy(rows=listOf(row.copy(value=weight.copy(scale=0)))),
            base.copy(rows=listOf(row.copy(value=Sleep(at,at.copy(instant=end),null)))))) {
            assertEquals(Stopped,f.read(first,{live}) { bad })
            assertNull(f.head(key))
            assertEquals(first,f.cursor)
        }
    }

    @Test fun revocationAndExpiryAreNotEmptySuccess() {
        var f = Fixture(first,matrix())
        var state = live.copy(foreground=false)
        assertEquals(Stopped,f.read(first,{state}) { error("not foreground") })
        assertEquals(Stopped,f.read(first,{live}) { error("old foreground ticket") })
        f = Fixture(first,matrix())
        state = live
        assertEquals(Stopped,f.read(first,{state}) { state=live.copy(generation=4); base })
        assertEquals(first,f.cursor)
        assertNull(f.head(key))
        assertEquals(Stopped,f.read(first,{live}) { error("old generation") })
        f = Fixture(first,matrix())
        assertEquals(Applied,f.read(first,{live}) { base })
        val before = f.cursor
        assertEquals(Rebuild,f.read(before,{live}) { Page(before,null,"c1",emptyList(),expired=true) })
        assertEquals(before,f.cursor)
        assertEquals(Stopped,f.read(before,{live}) { error("fresh baseline required") })
    }

    @Test fun tombstoneWinsEvenBeforeUnknownUpsert() {
        val f = Fixture(first,matrix())
        assertEquals(Applied,f.read(first,{live}) { base })
        val other = key.copy(id="unknown")
        assertEquals(Applied,f.read(f.cursor,{live}) {
            Page(f.cursor,null,"c1",listOf(row.copy(revision=2)),setOf(key,other))
        })
        assertNull(f.head(key))
        assertEquals(Applied,f.read(f.cursor,{live}) {
            Page(f.cursor,null,"c2",listOf(row,row.copy(key=other)))
        })
        assertNull(f.head(key))
        assertNull(f.head(other))
    }

    @Test fun revisionsCannotCrossIdentityOrOverwriteConflicts() {
        val f = Fixture(first,matrix())
        assertEquals(Applied,f.read(first,{live}) { base })
        val newer = row.copy(revision=2,value=weight.copy(text="60126.00"))
        assertEquals(Applied,f.read(f.cursor,{live}) { Page(f.cursor,null,"c1",listOf(newer)) })
        val other = row.copy(key=key.copy(issuer="other"))
        assertEquals(Applied,f.read(f.cursor,{live}) { Page(f.cursor,null,"c2",listOf(other)) })
        assertEquals(other,f.head(other.key))
        val changed = row.copy(value=weight.copy(text="60124.00"))
        for ((i,bad) in listOf(changed.copy(revision=2),changed.copy(client="X",revision=3),
            changed.copy(revision=null),changed.copy(revision=1)).withIndex()) {
            assertEquals(Stopped,f.read(f.cursor,{live}) { Page(f.cursor,null,"bad$i",listOf(bad)) })
            assertEquals("c2",f.cursor.change)
            assertEquals(newer,f.head(key))
        }
    }

    @Test fun noImplicitChangesOrDeletionPermissions() {
        val readOnly = Fixture(first,Matrix(listOf(proof())))
        assertEquals(Applied,readOnly.read(first,{live}) { base })
        assertEquals(Stopped,readOnly.read(readOnly.cursor,{live}) { error("changes not approved") })
        val f = Fixture(first,Matrix(listOf(proof(),proof(op=Op.CHANGES))))
        assertEquals(Applied,f.read(first,{live}) { base })
        assertEquals(Stopped,f.read(f.cursor,{live}) { Page(f.cursor,null,"c1",emptyList(),setOf(key)) })
        assertEquals(row,f.head(key))
    }

    @Test fun noCallbacksAfterLossAndNoCursorCycles() {
        val f = Fixture(first,matrix())
        var checks = 0
        assertEquals(Stopped,f.read(first,{ if (++checks == 3) live.copy(permission=false) else live }) { base })
        assertNull(f.head(key))
        assertEquals(first,f.cursor)
        cycleCheck()
    }

    private fun cycleCheck() {
        val f = Fixture(first,matrix())
        assertEquals(Applied,f.read(first,{live}) { base.copy(nextPage="p1") })
        val second = f.cursor
        assertEquals(Stopped,f.read(second,{live}) { base.copy(expected=second,nextPage="p0") })
        assertEquals(second,f.cursor)
        assertEquals(Stopped,f.read(second,{live.copy(now=end.plusSeconds(45))}) { error("expired") })
    }

    @Test fun noVersionWithoutClientAndNoImplicitMerge() {
        val f = Fixture(first,matrix())
        assertEquals(Stopped,f.read(first,{live}) { base.copy(rows=listOf(row.copy(client=null))) })
        val unversioned = row.copy(revision=null,client=null)
        assertEquals(Applied,f.read(first,{live}) { base.copy(rows=listOf(unversioned)) })
        assertEquals(Stopped,f.read(f.cursor,{live}) {
            Page(f.cursor,null,"c1",listOf(unversioned.copy(value=weight.copy(text="60200.00"))))
        })
        assertEquals(unversioned,f.head(key))
    }

    @Test fun deletionStreamMustBeApprovedBeforeCallingCombinedFeed() {
        val f = Fixture(first,Matrix(listOf(proof(),proof(op=Op.CHANGES))))
        assertEquals(Applied,f.read(first,{live}) { base })
        var fetched = false
        assertEquals(Stopped,f.read(f.cursor,{live}) {
            fetched=true
            Page(f.cursor,null,"c1",emptyList(),setOf(key))
        })
        assertFalse(fetched)
    }

    @Test fun invalidDeletedRecordCannotBypassValidation() {
        val f = Fixture(first,matrix())
        assertEquals(Applied,f.read(first,{live}) { base })
        val checkpoint = f.cursor
        assertEquals(Stopped,f.read(checkpoint,{live}) {
            Page(checkpoint,null,"c1",listOf(row.copy(value=weight.copy(scale=0))),setOf(key))
        })
        assertEquals(row,f.head(key))
        assertEquals(checkpoint,f.cursor)
    }

    @Test fun clockRollbackInvalidatesTrace() {
        val f = Fixture(first,matrix())
        assertEquals(Applied,f.read(first,{live.copy(now=end.plusSeconds(10))}) { base })
        assertEquals(Stopped,f.read(f.cursor,{live}) { error("rollback") })
        assertEquals(Stopped,f.read(f.cursor,{live.copy(now=end.plusSeconds(11))}) { error("retired") })
    }

    @Test fun capabilitiesCannotReplaceUserConsent() {
        assertEquals(Denied,plan(grant.copy(permissions=Permissions()),live,matrix()))
        for (p in listOf(Permissions(true),Permissions(true,true),Permissions(true,false,true))) {
            val c = first.copy(ticket=Ticket(grant.copy(permissions=p)))
            val f = Fixture(c,matrix())
            assertEquals(Applied,f.read(c,{live}) { base.copy(expected=c) })
            assertEquals(Stopped,f.read(f.cursor,{live}) { error("no user grant") })
        }
    }
}
