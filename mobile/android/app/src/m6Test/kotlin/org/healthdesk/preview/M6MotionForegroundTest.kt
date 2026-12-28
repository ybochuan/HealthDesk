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
class M6MotionForegroundTest {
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
    @Test fun actualSessionMotionAndCards() {
        assumeTrue(InstrumentationRegistry.getArguments().getString("m6MotionForeground")=="yes")
        val marker=rule.activity.cacheDir.resolve("m6-confirmed-test")
        marker.delete()
        await(hasText("Space A · Lock and switch"),65000)
        rule.waitUntil(40000) { marker.exists() }
        marker.delete()
        val start=LocalDate.of(1980,1,1).plusDays(Math.floorMod(UUID.randomUUID().leastSignificantBits,13000L))
        click("Calendar");click("Activity");click("Add activity")
        click("Running");click("Moderate")
        fill("Start date (YYYY-MM-DD)",start.toString());fill("Start time (HH:MM)","23:45")
        fill("End date (YYYY-MM-DD)",start.plusDays(1).toString());fill("End time (HH:MM)","00:30")
        fill("Start time zone (if known)","Asia/Shanghai");fill("End time zone","Asia/Shanghai")
        fill("Distance in km (up to 3 decimals)","003.040");fill("Activity steps (up to 8 digits)","0000")
        click("Save")
        visible("Duration: 45 min");visible("Started: 1 · 15 min");visible("Recorded distance 3040 m · Activity steps 0")
        click("Revision history");click("Edit entry");fill("End time (HH:MM)","00:40")
        fill("Reason (required)","Synthetic correction");click("Save");visible("Duration: 55 min")
        click("Revision history");click("Void entry");fill("Reason (required)","Synthetic duplicate");click("Confirm")
        visible("No manual entries here.")
        click("Records");visible("Voided");click("Revision history");click("Restore entry")
        fill("Reason (required)","Synthetic restore");click("Confirm");visible("Duration: 55 min")
        click("30 days");visible("Duration: 55 min");click("90 days");visible("Duration: 55 min")
        click("Calendar");click("Body measurements");click("Add body measurements")
        click("Female");fill("Height (cm)","0170.1000");fill("Waist (cm)","63")
        fill("Local time (HH:mm)","10:00");click("Save")
        visible("Latest daily weight · —")
        visible("Height · 0170.1000 cm");visible("Chest · — cm")
        click("Records");visible(start.toString()+" · 0170.1000 cm")
        click("Waist");visible(start.toString()+" · 63 cm")
        click("Home");click("Edit cards");click("Add Activity");click("Add Body measurements");click("Save home layout")
        visible("Add activity");visible("Add body measurements")
        click("Edit cards");click("Hide Activity");click("Hide Body measurements");click("Save home layout")
        visible("Edit cards");rule.onAllNodesWithText("Add body measurements").assertCountEquals(0)
    }
}
