package org.healthdesk.preview

import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Rule
import org.junit.Test
import org.junit.Assume.assumeTrue
import java.time.LocalDate

/** Explicit foreground harness only. Host authenticates through the OS prompt. */
class M6ForegroundTest {
    @get:Rule val rule=createAndroidComposeRule<MainActivity>()
    private fun await(m:SemanticsMatcher,timeout:Long=10000) {
        rule.waitUntil(timeout) { rule.onAllNodes(m).fetchSemanticsNodes().isNotEmpty() }
    }
    private fun visible(text:String)=await(hasText(text))
    private fun click(text:String) {
        val m=hasText(text) and hasClickAction() and isEnabled()
        await(m)
        val target=rule.onAllNodes(m).onFirst()
        if(text !in listOf("Calendar","Records","Home","Me")) target.performScrollTo()
        target.performClick()
    }
    private fun fill(label:String,value:String) {
        val m=hasText(label) and hasSetTextAction()
        await(m)
        rule.onNode(m).performScrollTo().performTextReplacement(value)
        rule.onNode(m).assertTextContains(value)
    }
    @Test fun fourLocalFlows() {
        assumeTrue(InstrumentationRegistry.getArguments().getString("m6Foreground")=="yes")
        val marker=rule.activity.cacheDir.resolve("m6-confirmed-test")
        marker.delete()
        await(hasText("Space A · Lock and switch"),65000)
        rule.waitUntil(40000) { marker.exists() }
        marker.delete()
        click("Quick record")
        click("Temperature")
        visible("Site · Recorded locally")
        click("Cancel")
        click("Records")
        val suffix=System.nanoTime().toString().takeLast(4)
        click("Pulse")
        click("Add reading")
        val yesterday=LocalDate.now().minusDays(1).toString()
        fill("Original reading","77.123")
        fill("Date (YYYY-MM-DD)",yesterday)
        click("Save and add another")
        rule.waitUntil(10000) { rule.onAllNodes(hasText("77.123") and hasSetTextAction()).fetchSemanticsNodes().isEmpty() }
        await(hasText(yesterday) and hasSetTextAction())
        click("Cancel")
        click("Today")
        val cases=listOf(
            listOf("Blood pressure","120","80.00","Left arm","mmHg"),
            listOf("Pulse","72","","","bpm"),
            listOf("Blood glucose","5","","Fasting","mmol/L"),
            listOf("Temperature","36","","Ear","°C"))
        for((name,whole,second,scene,unit) in cases) {
            click(name)
            if(scene!="") click(scene)
            click("Add reading")
            if(scene!="") {
                rule.onNodeWithText("Unknown").assertIsSelected()
                click(scene)
            }
            val label=if(second=="") "Original reading" else "Systolic"
            val value="$whole.$suffix"
            val tail=(if(second=="") "" else " / $second")+" "+unit
            fill(label,value)
            if(second!="") fill("Diastolic",second)
            fill("Note (optional)","test-$suffix")
            click("Save")
            visible(value+tail)
            click("Calendar")
            visible(value+tail)
            click("Revision history")
            click("Edit reading")
            val edited="${whole.toInt()+1}.$suffix"
            fill(label,edited)
            fill("Reason (required)","correction")
            click("Save")
            visible(edited+tail)
            click("Revision history")
            click("Void reading")
            fill("Reason (required)","duplicate")
            click("Confirm")
            rule.waitUntil(10000) { rule.onAllNodesWithText(edited+tail).fetchSemanticsNodes().isEmpty() }
            click("Records")
            visible("Voided")
            val row=hasText("Revision history") and hasClickAction() and
                hasAnyAncestor(hasAnyChild(hasText(edited+tail)))
            await(row)
            rule.onAllNodes(row).onLast().performScrollTo().performClick()
            click("Restore reading")
            fill("Reason (required)","undo")
            click("Confirm")
            click("Calendar")
            visible(edited+tail)
            click("Records")
        }
        click("Home")
        click("Edit cards")
        click("Add Pulse")
        click("Save home layout")
        visible("73.$suffix bpm")
        click("Edit cards")
        click("Hide Pulse")
        click("Save home layout")
        visible("Edit cards")
        rule.onAllNodesWithText("73.$suffix bpm").assertCountEquals(0)
    }
}
