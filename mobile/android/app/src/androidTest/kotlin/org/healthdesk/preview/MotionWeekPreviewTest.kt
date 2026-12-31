package org.healthdesk.preview

import android.content.ComponentName
import androidx.compose.ui.test.*
import androidx.compose.ui.test.junit4.createEmptyComposeRule
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assume.assumeFalse
import org.junit.Rule
import org.junit.Test

class MotionWeekPreviewTest {
    @get:Rule val ui = createEmptyComposeRule()

    @Test fun readOnlyWeeklyCards() {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        // These experiments replace the entire debug manifest.
        assumeFalse(context.packageName.substringAfterLast('.') in setOf("m4", "m5hc", "m5readiness"))
        val host = MotionWeekPreviewActivity::class.java
        val component = ComponentName(context, host)
        check(!context.packageManager.getActivityInfo(component, 0).exported)
        ActivityScenario.launch(host).use {
            fun label(id: Int) = context.getString(id)
            fun summary(minutes: String, starts: String, distance: String, steps: String) =
                context.getString(R.string.mwp_summary, label(R.string.mwp_minutes), minutes,
                    label(R.string.mwp_starts), starts, label(R.string.mwp_distance), distance,
                    label(R.string.mwp_steps), steps)
            val unknown = label(R.string.mwp_unknown)
            ui.onNodeWithText(label(R.string.mwp_badge)).assertIsDisplayed()
            listOf(summary("10", "0", unknown, unknown), label(R.string.mwp_tail),
                summary("10", "1", "1.23 km", "0"), label(R.string.mwp_start),
                summary("0", "0", unknown, unknown)).forEach { expected ->
                ui.onNodeWithContentDescription(expected).performScrollTo().assertIsDisplayed()
            }
            ui.onNodeWithText(label(R.string.mwp_empty)).performScrollTo().assertIsDisplayed()
            ui.onAllNodes(hasClickAction() or hasSetTextAction()).assertCountEquals(0)
        }
    }
}
