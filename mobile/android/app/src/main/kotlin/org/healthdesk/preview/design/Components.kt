package org.healthdesk.preview.design

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.ui.input.pointer.pointerInput
import kotlin.math.roundToInt
import androidx.compose.ui.semantics.*
import androidx.compose.ui.unit.dp

/** Original display text is independent of the normalized diagram position. */
data class HdPoint(val label: String, val original: String, val position: Float) {
    init { require(position in 0f..1f) }
}

@Composable
fun HdChart(points: List<HdPoint?>, unit: String, empty: String,
            listPoints: Boolean = true, onRead: (Int) -> Unit) {
    if (points.none { it != null }) return HdEmpty(empty)
    val ink = MaterialTheme.colorScheme.primary
    Canvas(Modifier.fillMaxWidth().height(104.dp).padding(8.dp).pointerInput(points, onRead) {
        detectTapGestures { tap ->
            val index = if (size.width == 0) 0 else (tap.x * points.lastIndex / size.width).roundToInt()
            onRead(index.coerceIn(points.indices))
        }
    }) {
        var prior: Offset? = null
        points.forEachIndexed { index, point ->
            if (point == null) prior = null else {
                val x = if (points.size == 1) size.width / 2 else size.width * index / points.lastIndex
                val here = Offset(x, size.height * (1 - point.position))
                prior?.let { drawLine(ink, it, here, 2.dp.toPx()) }
                drawCircle(ink, 4.dp.toPx(), here)
                prior = here
            }
        }
    }
    if (!listPoints) return
    points.forEachIndexed { index, point ->
        if (point != null) TextButton({ onRead(index) }, Modifier.heightIn(min = 48.dp)) {
            Text("${point.label} · ${point.original} $unit")
        } else Text(empty)
    }
}

@Composable
fun HdMetric(title: String, value: String, expanded: Boolean, action: String,
             toggle: () -> Unit, detail: @Composable () -> Unit) {
    // Same composition and focus target throughout. Closing removes the detail immediately.
    HdCard {
        Text(title, Modifier.semantics { heading() }, style = MaterialTheme.typography.titleLarge)
        Text(value, style = MaterialTheme.typography.headlineMedium)
        TextButton(toggle, Modifier.heightIn(min = 48.dp)) { Text(action) }
        if (expanded) detail()
    }
}

@Composable
fun HdEmpty(text: String) = Text(text, color = MaterialTheme.colorScheme.onSurfaceVariant)

@Composable
fun HdError(text: String) = HdStatus(text, failed = true)

@Composable
fun HdSyncState(steps: List<String>, current: Int, status: String) {
    require(current in steps.indices)
    HdStatus("${current + 1} / ${steps.size} · ${steps[current]} · $status")
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HdSheet(close: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    ModalBottomSheet(onDismissRequest = close) {
        Column(Modifier.imePadding().verticalScroll(rememberScrollState()).padding(Hd.gutter), content = content)
    }
}

@Composable
fun HdDialog(title: String, body: String, action: String, cancel: String,
             confirm: () -> Unit, dismiss: () -> Unit) {
    AlertDialog(onDismissRequest = dismiss, title = { Text(title) },
        text = { Text(body, Modifier.verticalScroll(rememberScrollState())) },
        confirmButton = { TextButton(confirm) { Text(action) } },
        dismissButton = { TextButton(dismiss) { Text(cancel) } })
}
