package org.healthdesk.preview

import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.platform.app.InstrumentationRegistry
import java.time.LocalDate
import java.util.UUID
import org.healthdesk.contract.Failure
import org.junit.Rule
import org.junit.Test
import org.junit.Assume.assumeTrue

/** Opt-in synthetic AVD. Diagnostics are fixed stage names and counts, never semantics text. */
class M6FollowForegroundTest {
    @get:Rule val rule=createAndroidComposeRule<MainActivity>()
    private fun await(m:SemanticsMatcher,ms:Long=12000) {
        rule.waitUntil(ms) { rule.onAllNodes(m).fetchSemanticsNodes().isNotEmpty() }
    }
    private fun visible(t:String)=await(hasText(t))
    private fun click(t:String,exact:SemanticsMatcher?=null) {
        val m=(exact ?: hasText(t)) and hasClickAction() and isEnabled()
        await(m)
        val node=rule.onAllNodes(m).onFirst()
        if(t !in listOf("Calendar","Records","Home")) node.performScrollTo()
        node.performClick()
    }
    private fun fill(t:String,v:String) {
        val m=hasText(t) and hasSetTextAction()
        await(m)
        rule.onNode(m).performScrollTo().performTextReplacement(v)
        // Prove the synthetic value was entered before any save.
        rule.onNode(m).assertTextContains(v)
    }
    private fun count(m:SemanticsMatcher):Int = try {
        rule.onAllNodes(m).fetchSemanticsNodes().size.coerceAtMost(999)
    } catch(_:Throwable) { -1 } // hierarchy unavailable is not zero nodes
    private fun enabled(t:String)=hasText(t) and hasClickAction() and isEnabled()
    private fun aActive()=count(hasText("Space A · Lock and switch"))==1

    private fun snapshot(name:String?,due:LocalDate?):Map<String,Int> {
        val values=linkedMapOf(
            "active_a" to count(hasText("Space A · Lock and switch")),
            "active_b" to count(hasText("Space B · Lock and switch")),
            "locked_a_unlock" to count(hasText("Unlock space A")),
            "locked_a_create" to count(hasText("Create space A")),
            "title" to count(hasText("Follow-up plans")),
            "entry_enabled" to count(enabled("Follow-up plans")),
            "loading" to count(hasText("Loading…")),
            "save_any" to count(hasText("Save") and hasClickAction()),
            "save_enabled" to count(enabled("Save")),
            "reload_enabled" to count(enabled("Reload plans")),
            "cancel_enabled" to count(enabled("Cancel")),
            "back_enabled" to count(enabled("Back")),
            "create_enabled" to count(enabled("Add follow-up")),
            "history" to count(hasText("Revision history")),
            "due_input" to count(hasText("Due date (YYYY-MM-DD)") and hasSetTextAction()),
            "reason_input" to count(hasText("Original reason") and hasSetTextAction()),
            "change_reason_input" to count(hasText("Reason for change") and hasSetTextAction()),
            "no_records" to count(hasText("No records")),
            "expected_open" to (due?.let{count(hasText(it.toString()+" · Open"))} ?: -1),
            "expected_dismissed" to (due?.let{count(hasText(it.toString()+" · Dismissed"))} ?: -1),
            "expected_reason" to (name?.let{count(hasText(it))} ?: -1),
            "expected_list_row" to (if(due!=null && name!=null) count(hasText(due.toString()+" · "+name+" · Open")) else -1)
        )
        for(code in listOf("input.invalid","record.stateConflict","record.revisionConflict",
            "record.linkLost","operation.conflict","session.locked","storage.failed","app.unexpected")) {
            val local=Failure.local(code)
            values["error."+code]=if(local.definition.code==code) count(hasText(local.text(false))) else -1
        }
        return values
    }

    private fun uniqueClick(t:String):Boolean {
        val m=enabled(t)
        if(!aActive() || count(m)!=1 || count(hasText("Loading…"))!=0) return false
        rule.onNode(m).performScrollTo().performClick()
        return true
    }

    /** Failure-only, read-only navigation under the still-active A lease. Never clicks Save,
     * reauthenticates, changes data, or turns a test failure into success. A visible current row
     * and its history are positive evidence; a missing row is only "not observed". */
    private fun readbackCreated(name:String,due:LocalDate):String {
        if(!aActive() || count(hasText("Loading…"))!=0) return "unavailable"
        for(i in 0 until 3) {
            if(count(enabled("Follow-up plans"))==1) break
            val back=count(enabled("Back"));val cancel=count(enabled("Cancel"))
            if(back==1 && cancel==0) {
                if(!uniqueClick("Back")) return "unavailable"
            } else if(cancel==1 && back==0) {
                if(!uniqueClick("Cancel")) return "unavailable"
            } else return "unavailable"
        }
        if(!uniqueClick("Follow-up plans")) return "unavailable"
        // Reopening the panel re-reads through the existing member-scoped CareController.
        try {
            rule.waitUntil(12000) {
                !aActive() || count(enabled("Add follow-up"))==1 || count(enabled("Reload plans"))==1
            }
        } catch(_:Throwable) { return "unavailable" }
        if(!aActive() || count(enabled("Add follow-up"))!=1) return "unavailable"
        val row=due.toString()+" · "+name+" · Open"
        val rows=count(enabled(row))
        if(rows<0) return "unavailable"
        if(rows==0) return "not_observed"
        if(rows!=1) return "ambiguous"
        if(!uniqueClick(row)) return "row_only"
        try {
            rule.waitUntil(12000) {
                !aActive() || (count(hasText("Revision history"))>0 &&
                    count(hasText("Add follow-up · Open"))>0 &&
                    count(hasText(due.toString()+" · "+name))>0)
            }
        } catch(_:Throwable) { return "row_only" }
        return if(aActive() && count(hasText("Add follow-up · Open"))>0 &&
            count(hasText(due.toString()+" · "+name))>0) "row_and_revision" else "row_only"
    }

    @Test fun authenticatedFollowPlanRetainsHistoryWithoutRecordingAResult() {
        assumeTrue(InstrumentationRegistry.getArguments().getString("m6FollowForeground")=="yes")
        val proof=InstrumentationRegistry.getArguments().getString("m6FollowRun")
        require(proof!=null && proof.matches(Regex("[0-9a-f]{32}"))) { "Missing isolated run ID" }
        val cache=InstrumentationRegistry.getInstrumentation().targetContext.cacheDir
        val diag=cache.resolve("m6-follow-diag-"+proof+".txt")
        diag.writeText("m6diag.v1 "+proof+"\n")
        fun note(line:String) { diag.appendText(line+"\n") }
        var stage="setup"
        fun step(label:String,work:()->Unit) {
            stage=label;note("stage="+label)
            work()
            note("pass="+label)
        }
        val marker=rule.activity.cacheDir.resolve("m6-confirmed-test")
        marker.delete()
        var createdName:String?=null
        var originalDue:LocalDate?=null
        var expectedDue:LocalDate?=null
        var createSaveReturned=false
        try {
            step("auth_member"){ await(hasText("Space A · Lock and switch"),65000) }
            step("auth_host_marker"){ rule.waitUntil(40000) { marker.exists() } }
            marker.delete()
            val name="synthetic-follow-"+UUID.randomUUID().toString().take(8)
            val due=LocalDate.now().plusDays(2);val later=due.plusDays(3)
            createdName=name;originalDue=due;expectedDue=due
            step("records"){ click("Records") }
            step("follow_entry"){ click("Follow-up plans") }
            step("create_open"){ click("Add follow-up") }
            step("create_due_input"){ fill("Due date (YYYY-MM-DD)",due.toString()) }
            step("create_reason_input"){ fill("Original reason",name) }
            step("create_save"){ click("Save");createSaveReturned=true }
            step("create_due_open"){ visible(due.toString()+" · Open") }
            step("create_reason_visible"){ visible(name) }
            step("postpone_open"){ click("Postpone follow-up") }
            step("postpone_due_input"){ fill("Due date (YYYY-MM-DD)",later.toString()) }
            step("postpone_reason_input"){ fill("Reason for change","synthetic-postpone") }
            expectedDue=later
            step("postpone_save"){ click("Save") }
            step("postpone_due_open"){ visible(later.toString()+" · Open") }
            step("postpone_original"){ visible(due.toString()+" · "+name) }
            step("postpone_reason_visible"){ visible("synthetic-postpone") }
            step("dismiss_open"){ click("Dismiss follow-up") }
            step("dismiss_reason_input"){ fill("Reason for change","synthetic-dismiss") }
            step("dismiss_save"){ click("Save") }
            step("dismissed_due"){ visible(later.toString()+" · Dismissed") }
            step("reopen_open"){ click("Reopen follow-up") }
            step("reopen_reason_input"){ fill("Reason for change","synthetic-reopen") }
            step("reopen_save"){ click("Save") }
            step("reopen_due_open"){ visible(later.toString()+" · Open") }
            step("reopen_reason_visible"){ visible("synthetic-reopen") }
            step("dismiss_reason_visible"){ visible("synthetic-dismiss") }
            step("no_direct_complete"){ rule.onAllNodes(hasText("Completed") and hasClickAction()).assertCountEquals(0) }
            step("back_to_list"){ click("Back") }
            step("reopen_detail"){ click(later.toString()+" · "+name+" · Open") }
            step("history_postpone_visible"){ visible("synthetic-postpone") }
            step("final_proof"){ rule.activity.cacheDir.resolve("m6-follow-proof").writeText(proof) }
        } catch(failure:Throwable) {
            // Preserve the failing stage and original stack, but avoid any exception messages
            // containing raw semantics text, field values, health data or trace IDs.
            runCatching {
                note("failed="+stage)
                for((key,value) in snapshot(createdName,expectedDue)) note("count."+key+"="+value)
                val check=if(createSaveReturned && stage in setOf("create_due_open","create_reason_visible") &&
                    createdName!=null && originalDue!=null) {
                    runCatching { readbackCreated(checkNotNull(createdName),checkNotNull(originalDue)) }.getOrDefault("unavailable")
                } else "not_attempted"
                note("readback="+check)
            }
            throw AssertionError("M6_FOLLOW_STAGE="+stage+" exception="+failure.javaClass.simpleName).also {
                it.stackTrace=failure.stackTrace
            }
        }
    }
}
