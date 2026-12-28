package org.healthdesk.care

import java.time.LocalDate
import java.time.format.DateTimeParseException

/** Member-local read projection, never a grant of authority. Retains the whole CareBook's
 * revision count for CAS, but only explicitly requested follow-up facts leave the worker. */
class FollowWorkspace private constructor(private val space:String,private val expected:Int,
    private val rows:List<CareVersion>) {
    val plans get()=rows.asReversed().distinctBy { it.edit.record }
    fun history(record:String)=rows.asReversed().filter { it.edit.record==record }
    private fun date(value:String):LocalDate=try { LocalDate.parse(value).also { careRequire(careDay(it)) } }
        catch(_:DateTimeParseException) { throw CareRejection("input.invalid") }
    fun create(record:String,operation:String,day:String,original:String)=CareEdit(space,record,operation,
        expected,null,CareAction.ADD,FollowPlan(date(day),original),"")
    fun revise(record:String,operation:String,action:CareAction,day:String,reason:String):CareEdit {
        val prior=rows.lastOrNull { it.edit.record==record } ?: throw CareRejection("record.stateConflict")
        val plan=prior.value as FollowPlan
        val next=when(action) {
            CareAction.POSTPONE -> plan.copy(due=date(day)) // Original reason and source link are not rewritten.
            CareAction.DISMISS,CareAction.RESTORE -> null
            else -> throw CareRejection("record.stateConflict") // no automatic completion or record creation
        }
        return CareEdit(space,record,operation,expected,prior.edit.operation,action,next,reason)
    }
    companion object {
        fun from(book:CareBook):FollowWorkspace {
            val events=book.revisions
            return FollowWorkspace(book.space,events.size,events.filter { it.value is FollowPlan })
        }
    }
}
