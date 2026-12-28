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
class M6SleepForegroundTest {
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
    @Test fun actualSessionNightNapHistoryAndCard() {
        assumeTrue(InstrumentationRegistry.getArguments().getString("m6SleepForeground")=="yes")
        val marker=rule.activity.cacheDir.resolve("m6-confirmed-test")
        marker.delete()
        await(hasText("Space A · Lock and switch"),65000)
        rule.waitUntil(40000) { marker.exists() }
        marker.delete()
        val wake=LocalDate.of(1990,1,1).plusDays(Math.floorMod(UUID.randomUUID().leastSignificantBits,9000L))
        click("Calendar")
        click("Sleep")
        click("Add sleep period")
        fill("Start date (YYYY-MM-DD)",wake.minusDays(1).toString());fill("Start time (HH:MM)","23:45")
        fill("Wake date (YYYY-MM-DD)",wake.toString());fill("Wake time (HH:MM)","00:30")
        fill("Start time zone (if known)","Asia/Shanghai");fill("Wake time zone (if known)","Asia/Shanghai")
        click("Save")
        visible("Recorded interval: 45 min")
        click("Revision history")
        click("Edit sleep period"); fill("Wake time (HH:MM)","00:40");fill("Reason (required)","Synthetic correction");click("Save")
        visible("Recorded interval: 55 min")
        click("Revision history");click("Void sleep period");fill("Reason (required)","Synthetic duplicate");click("Confirm")
        visible("No manual sleep periods in this range.")
        click("Records");visible("Voided");click("Revision history");click("Restore sleep period")
        fill("Reason (required)","Synthetic restore");click("Confirm")
        visible("Recorded interval: 55 min")
        click("Calendar");click("Add sleep period");click("Nap")
        fill("Start date (YYYY-MM-DD)",wake.toString());fill("Start time (HH:MM)","00:40");fill("Wake time (HH:MM)","01:00")
        fill("Start time zone (if known)","Asia/Shanghai");fill("Wake time zone (if known)","Asia/Shanghai");click("Save")
        visible("Recorded interval: 20 min")
        click("Records");visible("Periods: 2 · Recorded days: 1")
        click("Home");click("Edit cards");click("Add Sleep");click("Save home layout")
        visible("Manual sleep · This device only")
        click("Edit cards");click("Hide Sleep");click("Save home layout")
        visible("Edit cards");rule.onAllNodesWithText("Manual sleep · This device only").assertCountEquals(0)
    }
}
