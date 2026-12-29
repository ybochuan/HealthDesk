package org.healthdesk.care

import java.time.*

const val MAX_DOSE_PLANS=100
fun CareBook.dosePlanCount()=heads().count { it.value is DosePlan }

/** Local acceptance policy only. Old events, even above the limit, remain replayable.
 * Run the original reducer first so conflict codes and exact retries take precedence. */
fun CareJournal.appendForLocalWrite(event:CareEvent):CareJournal {
    val next=append(event)
    if(next!==this && event is CareEvent.Record) {
        val head=next.book.revisions.last()
        if(head.value is DosePlan && !head.voided) careRequire(next.book.dosePlanCount()<=MAX_DOSE_PLANS)
    }
    return next
}

/** A rendered snapshot, never a lease. Keep voided heads addressable for restore. */
class MedicationWorkspace(book:CareBook) {
    private val space=book.space
    private val expected=book.revisions.size
    val definitions=book.dosePlanCount()
    // Omit the entire chain if any version has links outside this slice.
    private val histories=book.revisions.groupBy { it.edit.record }.filterValues { versions ->
        versions.all {
            val value=it.value
            value is DosePlan || (value is MedicationFact && value.kind==MedicineKind.MEDICATION && value.links.isEmpty())
        }
    }
    private val eligible=histories.values.map { it.last() }
    val plans=eligible.filter { it.value is DosePlan }.sortedBy { (it.value as DosePlan).time }
    val records=eligible.filter { it.value is MedicationFact }.sortedWith(
        compareByDescending<CareVersion> { (it.value as MedicationFact).moment.day }
            .thenByDescending { (it.value as MedicationFact).moment.instant })
    fun history(record:String)=histories[record].orEmpty().asReversed().toList()

    fun command(record:String,operation:String,action:CareAction,value:CareValue?,reason:String):CareEdit {
        val head=eligible.find { it.edit.record==record }
        careRequire(if(action==CareAction.ADD) head==null else head!=null,"record.stateConflict")
        careRequire(value==null || value is DosePlan ||
            (value is MedicationFact && value.kind==MedicineKind.MEDICATION && value.links.isEmpty()))
        return CareEdit(space,record,operation,expected,head?.edit?.operation,action,value,reason)
    }
}

/** Require an explicit wall minute, IANA zone and offset. Never normalize a DST gap
 * or guess which instant the member meant during a fold. */
fun medicationMoment(day:LocalDate,time:LocalTime,zone:String,offset:String):CareMoment {
    careRequire(offset.matches(Regex("[+-][0-9]{2}:[0-9]{2}")) && offset!="-00:00")
    val utcOffset=try { ZoneOffset.of(offset) } catch(_:DateTimeException) { throw CareRejection("input.invalid") }
    return CareMoment(day,time,zone,utcOffset.totalSeconds/60,day.atTime(time).toInstant(utcOffset)).also { it.checked() }
}
