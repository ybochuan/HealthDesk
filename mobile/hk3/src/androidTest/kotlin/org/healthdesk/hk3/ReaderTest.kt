package org.healthdesk.hk3

import android.view.WindowManager
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.lifecycle.Lifecycle
import org.junit.Assert.*
import org.junit.Rule
import org.junit.Test

class ReaderTest {
    @get:Rule val rule = createAndroidComposeRule<ReaderActivity>()
    private fun waitFor(tag: String) {
        rule.waitUntil(12000) { rule.onAllNodesWithTag(tag).fetchSemanticsNodes().isNotEmpty() }
    }
    private fun click(tag: String) {
        val node = rule.onNodeWithTag(tag)
        if (tag !in setOf("language", "theme")) node.performScrollTo()
        node.assertIsDisplayed().performClick()
    }
    private fun emptyInput() {
        rule.onNodeWithTag("search").assert(SemanticsMatcher.expectValue(
            SemanticsProperties.EditableText, AnnotatedString("")))
    }
    @Test fun adaptiveAndHeldContent() {
        waitFor("domain-metrics")
        val args = androidx.test.platform.app.InstrumentationRegistry.getArguments()
        val cfg = rule.activity.resources.configuration
        val mode = args.getString("expectedMode") ?: if (cfg.screenWidthDp >= 640 && cfg.fontScale < 1.7f) "wide" else "compact"
        rule.onNodeWithTag(mode).assertIsDisplayed()
        args.getString("expectedFont")?.let { assertEquals(it.toFloat(), cfg.fontScale, 0.01f) }
        click("domain-metrics")
        click("item-temp")
        waitFor("detail-temp")
        rule.onAllNodes(hasText("正文待权利核对",substring=true) or hasText("Text withheld",substring=true))
            .onFirst().performScrollTo().assertIsDisplayed()
        click("back")
        rule.onNodeWithTag("item-temp").assertIsDisplayed()
    }
    @Test fun metricAndCitations() {
        waitFor("search")
        rule.onNodeWithTag("search").performTextInput("xueya")
        waitFor("item-bp")
        click("item-bp")
        waitFor("detail-bp")
        rule.onNodeWithText("mmHg", substring=true).performScrollTo().assertIsDisplayed()
        val initial = rule.onNodeWithTag("language").fetchSemanticsNode().config[SemanticsProperties.Text].first().text
        click("language")
        if (initial == "中文") click("language")
        click("theme")
        rule.onNodeWithTag("language").assertTextEquals("中文")
        click("citations")
        rule.onAllNodesWithText("Distribution blocked", substring=true).onFirst().performScrollTo().assertIsDisplayed()
        click("back")
        rule.onNodeWithTag("item-bp").assertExists()
    }
    @Test fun referenceNoticeAndSourceUncertainty() {
        waitFor("domain-metrics")
        // Force Chinese without changing device settings; repeat in English and alternate theme.
        val initial = rule.onNodeWithTag("language").fetchSemanticsNode().config[SemanticsProperties.Text].first().text
        if (initial == "中文") click("language")
        rule.onNodeWithTag("reference-short").performScrollTo().assertIsDisplayed()
            .assertTextEquals("仅供健康科普与资料查阅参考，不替代专业医疗意见。")
        click("domain-metrics")
        click("item-bp")
        waitFor("detail-bp")
        rule.onNodeWithTag("reference-short").assertDoesNotExist()
        rule.onNodeWithTag("reference-full").performScrollTo().assertIsDisplayed()
            .assertTextEquals("本知识库仅供健康科普与资料查阅参考，不作为权威医学结论、诊断或治疗依据，不能替代专业医疗意见。如对健康状况、检查结果或内容有疑问，请咨询合格的专业人员或医疗机构。")
        rule.onNodeWithTag("source-date-note").assertDoesNotExist()
        rule.onNodeWithTag("source-missing").assertDoesNotExist()
        click("citations")
        rule.onAllNodesWithTag("source-date-note").onFirst().performScrollTo().assertIsDisplayed()
            .assertTextEquals("原始日期待核实")
        rule.onAllNodesWithTag("source-check-date-note").onFirst().performScrollTo().assertIsDisplayed()
            .assertTextEquals("核查日期待核实")
        rule.onAllNodesWithText("未批准分发", substring=true).onFirst().performScrollTo().assertIsDisplayed()
        click("language")
        click("theme")
        rule.onAllNodesWithTag("source-date-note").onFirst().performScrollTo().assertIsDisplayed()
            .assertTextEquals("Original date not yet verified")
        rule.onAllNodesWithTag("source-check-date-note").onFirst().performScrollTo().assertIsDisplayed()
            .assertTextEquals("Check date not yet verified")
        rule.onAllNodesWithText("Distribution blocked", substring=true).onFirst().performScrollTo().assertIsDisplayed()
        rule.onNodeWithTag("source-missing").assertDoesNotExist()
        rule.onNodeWithTag("reference-full").performScrollTo().assertIsDisplayed()
            .assertTextEquals("This library is for general health education and reference only. It is not an authoritative medical conclusion, a diagnosis, or a basis for treatment, and it does not replace professional medical advice. If you have questions about your health, test results, or the content, consult a qualified health professional or healthcare institution.")
        click("back")
        click("home")
        rule.onNodeWithTag("reference-short").performScrollTo().assertIsDisplayed()
            .assertTextEquals("For general health education and reference only; does not replace professional medical advice.")
    }
    @Test fun privacyAndStop() {
        waitFor("search")
        assertTrue(rule.activity.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
        rule.onNodeWithTag("search").performTextInput("fixture")
        click("item-demo-privacy")
        waitFor("detail-demo-privacy")
        rule.activityRule.scenario.moveToState(Lifecycle.State.CREATED)
        rule.activityRule.scenario.moveToState(Lifecycle.State.RESUMED)
        waitFor("domain-metrics")
        rule.onNodeWithTag("detail-demo-privacy").assertDoesNotExist()
        emptyInput()
        rule.activityRule.scenario.recreate()
        waitFor("domain-metrics")
        emptyInput()
    }
    private var exercisedWithdrawal = false
    @org.junit.After fun resetSyntheticReceipt() {
        if (exercisedWithdrawal) {
            val ctx = androidx.test.platform.app.InstrumentationRegistry.getInstrumentation().targetContext
            check(ctx.getSharedPreferences("hk3-pack", 0).edit().remove("state").commit())
        }
    }
    @Test fun withdrawalAndExplicitFallback() {
        exercisedWithdrawal = true
        waitFor("search")
        rule.onNodeWithTag("search").performTextInput("fixture")
        click("item-demo-privacy")
        waitFor("detail-demo-privacy")
        rule.runOnIdle { rule.activity.withdrawSample() }
        waitFor("blocked")
        rule.onNodeWithTag("search").assertDoesNotExist()
        rule.onNodeWithTag("detail-demo-privacy").assertDoesNotExist()
        rule.activityRule.scenario.recreate()
        waitFor("blocked")
        click("fallback")
        waitFor("domain-metrics")
        rule.onNodeWithTag("search").performTextInput("fixture")
        rule.onNodeWithTag("item-demo-privacy").assertDoesNotExist()
        rule.runOnIdle { rule.activity.withdrawVersion() }
        waitFor("blocked")
        rule.activityRule.scenario.recreate()
        waitFor("blocked")
        rule.onNodeWithTag("fallback").assertDoesNotExist()
    }
    @Test fun keyboardAndBack() {
        waitFor("search")
        val host = rule.activity
        rule.onNodeWithTag("search").performClick()
        // Visibility may precede the end of the IME resize. Observe the insets on the UI
        // thread and send input through Android rather than inspecting a moving semantics tree.
        val ime = android.view.WindowInsets.Type.ime()
        var previous = 0
        var changedAt = 0L
        rule.waitUntil(12000) {
            val bottom = rule.runOnUiThread {
                val insets = host.window.decorView.rootWindowInsets
                if (host.hasWindowFocus() && insets?.isVisible(ime) == true) insets.getInsets(ime).bottom else 0
            }
            val now = android.os.SystemClock.uptimeMillis()
            if (bottom != previous) { previous = bottom; changedAt = now }
            bottom > 0 && now - changedAt >= 350
        }
        val instrumentation = androidx.test.platform.app.InstrumentationRegistry.getInstrumentation()
        instrumentation.sendStringSync("xueya")
        instrumentation.waitForIdleSync()
        waitFor("item-bp")
        click("item-bp")
        waitFor("detail-bp")
        rule.waitUntil(8000) {
            rule.runOnUiThread {
                host.window.decorView.rootWindowInsets?.isVisible(android.view.WindowInsets.Type.ime()) == false
            }
        }
        rule.runOnUiThread { host.onBackPressedDispatcher.onBackPressed() }
        rule.onNodeWithTag("item-bp").assertIsDisplayed()
    }

    @Test fun adjacentWindow() {
        val args = androidx.test.platform.app.InstrumentationRegistry.getArguments()
        org.junit.Assume.assumeTrue(args.getString("adjacent") == "hk3-avd" &&
            android.os.Build.HARDWARE.startsWith("ranchu"))
        waitFor("domain-metrics")
        val host = rule.activity
        rule.runOnUiThread {
            host.startActivity(android.content.Intent(android.provider.Settings.ACTION_SETTINGS)
                .addFlags(android.content.Intent.FLAG_ACTIVITY_NEW_TASK or
                    android.content.Intent.FLAG_ACTIVITY_MULTIPLE_TASK or android.content.Intent.FLAG_ACTIVITY_LAUNCH_ADJACENT))
        }
        rule.waitUntil(12000) { rule.runOnUiThread { host.isInMultiWindowMode } }
        val expected = args.getString("splitMode") ?: "compact"
        rule.waitUntil(12000) {
            val config = host.resources.configuration
            config.screenWidthDp < 600 || config.screenHeightDp < 600
        }
        waitFor(expected)
        rule.onNodeWithTag(expected).assertIsDisplayed()
        val config = host.resources.configuration
        assertEquals(expected, if (config.screenWidthDp >= 624) "wide" else "compact")
        click("domain-metrics")
        click("item-bp")
        waitFor("detail-bp")
        rule.onNodeWithText("mmHg", substring=true).performScrollTo().assertIsDisplayed()
    }
}
