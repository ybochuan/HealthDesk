package org.healthdesk.preview

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.*
import androidx.compose.ui.unit.dp
import org.healthdesk.preview.design.*

// Fixed display-01 snapshots only. No Intent parameters, records or clock.
class MotionWeekPreviewActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { HdTheme { MotionWeekPreview() } }
    }
}

private enum class WeekSample(val range: String, val starts: String, val minutes: String,
                           val km: String?, val steps: String?, val point: Int?) {
    Tail("2026-12-14", "0", "10", null, null, 0),
    Start("2026-12-07 – 2026-12-13", "1", "10", "1.23 km", "0", 6),
    Empty("2026-12-07 – 2026-12-13", "0", "0", null, null, null)
}

@Composable
private fun MotionWeekPreview() {
    Surface(color = MaterialTheme.colorScheme.background) {
        Column(Modifier.fillMaxSize().windowInsetsPadding(WindowInsets.safeDrawing)
            .verticalScroll(rememberScrollState()).padding(Hd.gutter),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(Hd.gutter)) {
            Text(stringResource(R.string.mwp_badge), color = MaterialTheme.colorScheme.primary,
                style = MaterialTheme.typography.titleMedium)
            Text(stringResource(R.string.mwp_scope))
            WeekSample.entries.forEach { sample ->
                Box(Modifier.widthIn(max = 840.dp).fillMaxWidth()) {
                    HdCard {
                        Text(stringResource(R.string.mwp_title, sample.range),
                            Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge)
                        BoxWithConstraints(Modifier.fillMaxWidth()) {
                            if (maxWidth >= 600.dp && LocalDensity.current.fontScale <= 1.3f) {
                                Row(horizontalArrangement = Arrangement.spacedBy(Hd.gutter)) {
                                    Column(Modifier.weight(1f)) { Summary(sample) }
                                    Column(Modifier.weight(1f)) { Daily(sample) }
                                }
                            } else {
                                Column(verticalArrangement = Arrangement.spacedBy(Hd.inset)) {
                                    Summary(sample)
                                    Daily(sample)
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Summary(sample: WeekSample) {
    val unknown = stringResource(R.string.mwp_unknown)
    val minutes = stringResource(R.string.mwp_minutes)
    val starts = stringResource(R.string.mwp_starts)
    val distance = stringResource(R.string.mwp_distance)
    val steps = stringResource(R.string.mwp_steps)
    val spoken = stringResource(R.string.mwp_summary, minutes, sample.minutes, starts,
        sample.starts, distance, sample.km ?: unknown, steps, sample.steps ?: unknown)
    Column(Modifier.clearAndSetSemantics { contentDescription = spoken }) {
        Text("$minutes · ${sample.minutes}", style = MaterialTheme.typography.headlineMedium,
            color = MaterialTheme.colorScheme.primary)
        Text("$starts · ${sample.starts}")
        Text("$distance · ${sample.km ?: "—"}")
        Text("$steps · ${sample.steps ?: "—"}")
    }
}

@Composable
private fun Daily(sample: WeekSample) {
    val empty = stringResource(R.string.mwp_empty)
    val day = sample.point ?: return HdEmpty(empty)
    val caption = stringResource(if (day == 0) R.string.mwp_tail else R.string.mwp_start)
    val axis = stringResource(R.string.mwp_axis).split("|")
    // Only the one observed day has a point. The other six slots are gaps.
    val points = axis.mapIndexed { index, label ->
        if (index == day) HdPoint(label, sample.minutes, 1f) else null
    }
    Column(Modifier.clearAndSetSemantics { contentDescription = caption }) {
        Text(caption)
        HdChart(points, stringResource(R.string.mwp_minutes), empty, listPoints = false) {}
        Row(Modifier.fillMaxWidth().padding(horizontal = 8.dp),
            horizontalArrangement = Arrangement.SpaceBetween) {
            axis.forEachIndexed { index, label ->
                Text(label, style = MaterialTheme.typography.labelMedium,
                    color = if (index == day) MaterialTheme.colorScheme.primary
                        else MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}
