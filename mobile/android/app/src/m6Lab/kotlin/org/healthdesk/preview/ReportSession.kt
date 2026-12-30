package org.healthdesk.preview

import java.time.Instant
import org.healthdesk.care.*

/** One synthetic text document per open member. No media input, durable storage or export. */
internal class ReportSession(private val room:MemberDatabase,private val space:String,slot:Slot) {
    private val source=if(slot==Slot.A) CareSource.SELF_MANUAL else CareSource.CAREGIVER_MANUAL
    private var current:ReportBook?=null

    private fun checkAccess(live:()->Boolean) {
        if(!live() || room.members().read().spaceId!=space) refuse("session.locked")
    }

    @Synchronized fun read(live:()->Boolean):ReportBook {
        checkAccess(live)
        val book=current ?: ReportBook.sample(space,newId(),source,Instant.ofEpochMilli(System.currentTimeMillis()))
        checkAccess(live)
        current=book
        return book
    }

    @Synchronized fun change(edit:ReportEdit,live:()->Boolean):ReportBook {
        checkAccess(live)
        val old=current ?: refuse("record.stateConflict")
        val next=try { old.apply(edit,Instant.ofEpochMilli(System.currentTimeMillis())) }
            catch(e:CareRejection) { refuse(e.code) }
        checkAccess(live)
        current=next
        return next
    }
}

internal class ReportController(private val gate:MemberGate,private val epoch:Long) {
    fun read(done:(Result<ReportBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        member.measurements.reports.read(lease::live)
    },done)
    fun change(edit:ReportEdit,done:(Result<ReportBook>)->Unit)=gate.experiment(epoch,{ member,lease ->
        lease.commit { member.measurements.reports.change(edit,lease::live) }
    },done)
}
