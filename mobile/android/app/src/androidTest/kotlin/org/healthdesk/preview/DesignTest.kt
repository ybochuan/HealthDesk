package org.healthdesk.preview

import android.view.WindowManager
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createAndroidComposeRule
import androidx.compose.ui.unit.Density
import org.healthdesk.contract.Hinge
import org.healthdesk.preview.design.*
import org.junit.Assert.*
import org.junit.Rule
import org.junit.Test

class DesignTest {
    @get:Rule val rule = createAndroidComposeRule<MainActivity>()

    @Test fun lockedCapabilityPanel() {
        val activity = rule.activity
        assertTrue(activity.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
        rule.onNodeWithText(activity.getString(R.string.capabilities)).performScrollTo().performClick()
        rule.onNodeWithText(activity.getString(R.string.credential)).assertExists()
        rule.onNodeWithText(activity.getString(R.string.refresh)).performScrollTo().performClick()
        rule.onNodeWithText(activity.getString(R.string.binding)).assertExists()
        for (secure in listOf(true, false)) {
            val facts = DeviceFacts(secure, 0)
            assertEquals(if (secure) Support.AVAILABLE else Support.UNAVAILABLE, facts.support(Capability.CREDENTIAL))
            assertEquals(Support.UNAUTHORIZED, facts.support(Capability.BINDING))
            for (cap in listOf(Capability.HEALTH, Capability.BLUETOOTH, Capability.NETWORK, Capability.BACKUP))
                assertEquals(Support.RESERVED, facts.support(cap))
        }
    }

    @Test fun controlledSelectionAndFoldContinuity() {
        var step by mutableIntStateOf(0)
        var selection by mutableIntStateOf(0)
        var draft by mutableStateOf("")
        var detail by mutableStateOf(false)
        var read = -1
        val width = rule.activity.windowManager.currentWindowMetrics.bounds.width()
        rule.runOnUiThread {
            rule.activity.setContent {
                val scale = if (step % 2 == 0) 1f else 2f
                CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density, scale)) {
                    HdTheme(step % 2 != 0) {
                        val folds = if (step % 2 == 0) emptyList() else listOf(Hinge(true, width/2, width/2))
                        AdaptiveHost(folds, false) { face, _ ->
                            Column(face.verticalScroll(rememberScrollState())) {
                                HdInput("Synthetic", draft, true) { draft = it }
                                HdPicker("Select", listOf("A", "B", "C"), selection) { selection = it }
                                HdMetric("Sample", "1.00 g", detail, "Toggle", { detail = !detail }) {
                                    HdChart(listOf(HdPoint("Day", "1.00", .3f), null,
                                        HdPoint("Next", "2.0", .6f)), "g", "Missing") { read = it }
                                }
                            }
                        }
                    }
                }
            }
        }
        rule.onNodeWithText("Synthetic").performTextInput("abc")
        rule.onNodeWithContentDescription("Select").performSemanticsAction(SemanticsActions.SetProgress) { it(1f) }
        rule.runOnIdle { assertEquals(1, selection) }
        repeat(40) {
            rule.runOnIdle { step++ }
            rule.onNodeWithText("abc").assertExists()
            rule.onNodeWithText("Select · B").assertExists()
        }
        rule.onNodeWithText("Toggle").performScrollTo().performClick()
        rule.onNodeWithText("Day · 1.00 g").performScrollTo().performClick()
        rule.runOnIdle { assertEquals(0, read) }
        rule.onNodeWithText("Toggle").performScrollTo().performClick()
        rule.onNodeWithText("Missing").assertDoesNotExist()
    }
}
