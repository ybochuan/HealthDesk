package org.healthdesk.preview

import android.os.ParcelFileDescriptor
import android.view.KeyEvent
import android.view.WindowInsets
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.test.platform.app.InstrumentationRegistry
import org.healthdesk.preview.design.*
import org.junit.Assert.*
import org.junit.Rule
import org.junit.Test

/** Only the synthetic test owns this volatile input. No extra Activity or manifest entry. */
class WindowTest {
    @get:Rule val rule = createAndroidComposeRule<MainActivity>()
    private val driver = InstrumentationRegistry.getInstrumentation()
    private var draft by mutableStateOf("")
    private var selection by mutableIntStateOf(0)
    private var changes = 0
    private var owner: MainActivity? = null

    private fun attach() {
        rule.activityRule.scenario.onActivity { activity ->
            if (owner === activity) return@onActivity
            owner = activity
            activity.setContent {
                HdTheme {
                    AdaptiveHost(windowHinges(), true) { face, _ ->
                        Column(face.verticalScroll(rememberScrollState())) {
                            HdInput("Synthetic", draft, true) { draft = it }
                            HdPicker("Select", listOf("A", "B", "C"), selection) {
                                changes++
                                selection = it
                            }
                        }
                    }
                }
            }
        }
    }

    private fun ime(visible: Boolean) {
        rule.waitUntil(7000) {
            rule.activity.window.decorView.rootWindowInsets?.isVisible(WindowInsets.Type.ime()) == visible
        }
    }

    private fun shell(command: String) =
        ParcelFileDescriptor.AutoCloseInputStream(driver.uiAutomation.executeShellCommand(command))
            .bufferedReader().use { it.readText().trim() }

    @Test fun keyboardAndReflow() {
        val mode = InstrumentationRegistry.getArguments().getString("window") ?: "default"
        require(mode in setOf("default", "ime", "book", "flip", "resize"))
        attach()
        val input = rule.onNodeWithText("Synthetic")
        input.performClick()
        if (mode != "default") ime(true)
        driver.sendKeyDownUpSync(KeyEvent.KEYCODE_X)
        rule.onNodeWithText("x").assertIsDisplayed()
        rule.runOnUiThread {
            rule.activity.window.insetsController?.hide(WindowInsets.Type.ime())
        }
        if (mode != "default") ime(false)
        val slider = rule.onNodeWithContentDescription("Select")
        slider.performScrollTo().performSemanticsAction(SemanticsActions.RequestFocus)
        slider.assertIsFocused()
        driver.sendKeyDownUpSync(KeyEvent.KEYCODE_DPAD_RIGHT)
        driver.waitForIdleSync()
        rule.runOnIdle { assertEquals(1, changes) }
        rule.onNodeWithText("Select · B").assertIsDisplayed()
        if (mode in setOf("default", "ime")) return

        // ADB harness opts in only after checking the disposable API 36 AVD and display.
        val resize = mode == "resize"
        val variants = if (resize) listOf("1198x1800", "1200x1800", "1678x2000", "1680x2000",
            "2000x920") else listOf("1", "2", "3")
        val reset = if (resize) "wm size reset" else "cmd device_state state reset"
        try {
            repeat(20) { round ->
                for (state in variants) {
                    if (resize) {
                        shell("wm size $state")
                        rule.waitUntil(6000) { "Override size: $state" in shell("wm size") }
                    } else {
                        shell("cmd device_state state $state")
                        rule.waitUntil(6000) { shell("cmd device_state print-state") == state }
                    }
                    android.os.SystemClock.sleep(900)
                    attach()
                    rule.onNodeWithText("x").performScrollTo().assertIsDisplayed()
                    rule.onNodeWithText("Select · B").performScrollTo().assertIsDisplayed()
                    rule.runOnIdle {
                        assertEquals("x", draft)
                        assertEquals(1, selection)
                        assertEquals(1, changes)
                    }
                }
                driver.sendStatus(2, android.os.Bundle().apply { putString("stream", "PASS $mode ${round+1}\n") })
            }
        } finally {
            shell(reset)
        }
    }
}
