package org.healthdesk.preview

import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.platform.app.InstrumentationRegistry
import java.time.LocalDate
import java.util.UUID
import org.junit.Rule
import org.junit.Test
import org.junit.Assume.assumeTrue

/** Opt-in: the host authenticates the named AVD with its actual system credential. */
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
    }
    @Test fun authenticatedFollowPlanRetainsHistoryWithoutRecordingAResult() {
        assumeTrue(InstrumentationRegistry.getArguments().getString("m6FollowForeground")=="yes")
        val proof=InstrumentationRegistry.getArguments().getString("m6FollowRun")
        require(proof!=null && proof.matches(Regex("[0-9a-f]{32}"))) { "Missing isolated run ID" }
        val marker=rule.activity.cacheDir.resolve("m6-confirmed-test")
        marker.delete()
        await(hasText("Space A · Lock and switch"),65000)
        rule.waitUntil(40000) { marker.exists() }
        marker.delete()
        val name="synthetic-follow-"+UUID.randomUUID().toString().take(8)
        val due=LocalDate.now().plusDays(2);val later=due.plusDays(3)
        click("Records");click("Follow-up plans");click("Add follow-up")
        fill("Due date (YYYY-MM-DD)",due.toString());fill("Original reason",name);click("Save")
        visible(due.toString()+" · Open");visible(name)
        click("Postpone follow-up");fill("Due date (YYYY-MM-DD)",later.toString())
        fill("Reason for change","synthetic-postpone");click("Save")
        visible(later.toString()+" · Open");visible(due.toString()+" · "+name);visible("synthetic-postpone")
        click("Dismiss follow-up");fill("Reason for change","synthetic-dismiss");click("Save")
        visible(later.toString()+" · Dismissed");click("Reopen follow-up")
        fill("Reason for change","synthetic-reopen");click("Save");visible(later.toString()+" · Open")
        visible("synthetic-reopen");visible("synthetic-dismiss")
        rule.onAllNodes(hasText("Completed") and hasClickAction()).assertCountEquals(0)
        click("Back");click(later.toString()+" · "+name+" · Open");visible("synthetic-postpone")
        rule.activity.cacheDir.resolve("m6-follow-proof").writeText(proof)
    }
}
