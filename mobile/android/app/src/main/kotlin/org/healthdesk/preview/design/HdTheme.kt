package org.healthdesk.preview.design

import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.tween
import androidx.compose.foundation.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.*
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.*
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

object Hd {
    val inset = 10.dp
    val gutter = 16.dp
    val outer = RoundedCornerShape(20.dp)
    val inner = RoundedCornerShape(10.dp)
    const val feedback = 150
    const val layout = 300
    val track: Color @Composable get() = if (MaterialTheme.colorScheme.background == Color.White)
        Color(0xffebebeb) else Color(0xff303238)
    val blue = Brush.horizontalGradient(listOf(Color(0xff1766da), Color(0xff155dfc)))
}

@Composable
fun HdTheme(dark: Boolean = isSystemInDarkTheme(), content: @Composable () -> Unit) {
    val ink = if (dark) Color(0xfff8f8f8) else Color(0xff101114)
    val colors = if (dark) darkColorScheme(
        background = Color(0xff131416), surface = Color(0xff202125),
        surfaceVariant = Color(0xff16171a), outline = Color(0xff383a41),
        primary = Color(0xff80b2ff), primaryContainer = Color(0xff213555),
        onSurface = ink, onBackground = ink, onSurfaceVariant = Color(0xffb2b5be)
    ) else lightColorScheme(
        background = Color.White, surface = Color(0xfff7f7f7),
        surfaceVariant = Color.White, outline = Color(0xffe5e6e9),
        primary = Color(0xff155dfc), primaryContainer = Color(0xffeaf2ff),
        onSurface = ink, onBackground = ink, onSurfaceVariant = Color(0xff68696d)
    )
    MaterialTheme(colors, typography = Typography().run { copy(
        headlineMedium = headlineMedium.copy(fontSize = 28.sp),
        titleLarge = titleLarge.copy(fontSize = 20.sp),
        bodyLarge = bodyLarge.copy(fontSize = 16.sp)
    ) }, shapes = Shapes(small = Hd.inner, medium = Hd.inner, large = Hd.outer), content = content)
}

@Composable
fun HdButton(label: String, enabled: Boolean = true, action: () -> Unit) {
    val bg = if (enabled) Modifier.background(Hd.blue, Hd.inner) else Modifier
    Button(action, Modifier.fillMaxWidth().heightIn(min = 48.dp).then(bg), enabled,
        shape = Hd.inner, colors = ButtonDefaults.buttonColors(
            containerColor = Color.Transparent, contentColor = Color.White)) { Text(label) }
}

@Composable
fun HdCard(content: @Composable ColumnScope.() -> Unit) {
    Surface(Modifier.fillMaxWidth(), shape = Hd.outer) {
        Column(Modifier.animateContentSize(tween(Hd.layout)).padding(Hd.inset),
            verticalArrangement = Arrangement.spacedBy(Hd.inset), content = content)
    }
}

@Composable
fun HdStatus(message: String, failed: Boolean = false) {
    Text(message, Modifier.semantics { liveRegion = LiveRegionMode.Polite },
        color = if (failed) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurface)
}

@Composable
fun HdPermissionRow(label: String, state: String) {
    Column(Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.surfaceVariant, Hd.inner)
        .semantics(mergeDescendants = true) {}.padding(Hd.inset)) {
        Text(label, style = MaterialTheme.typography.titleMedium)
        Text(state, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

/** A single controlled selection. Slider semantics include keyboard and setProgress. */
@Composable
fun HdPicker(label: String, options: List<String>, selected: Int, select: (Int) -> Unit) {
    require(options.size >= 2 && selected in options.indices)
    HdStatus("$label · ${options[selected]}")
    val forward = if (LocalLayoutDirection.current == LayoutDirection.Ltr) 1 else -1
    fun choose(index: Int) {
        if (index in options.indices && index != selected) select(index)
    }
    Slider(selected.toFloat(), { choose(kotlin.math.round(it).toInt()) },
        Modifier.heightIn(min = 48.dp).onPreviewKeyEvent { event ->
            val next = when (event.key) {
                Key.DirectionLeft -> selected - forward
                Key.DirectionRight -> selected + forward
                Key.DirectionUp -> selected + 1
                Key.DirectionDown -> selected - 1
                Key.MoveHome -> 0
                Key.MoveEnd -> options.lastIndex
                else -> return@onPreviewKeyEvent false
            }
            if (event.type == KeyEventType.KeyDown) choose(next)
            true
        }.semantics {
            contentDescription = label
            stateDescription = options[selected]
        }, valueRange = 0f..options.lastIndex.toFloat(), steps = options.size - 2)
}

@Composable
fun HdInput(label: String, value: String, enabled: Boolean, change: (String) -> Unit) {
    OutlinedTextField(value, change, Modifier.fillMaxWidth(), enabled = enabled,
        label = { Text(label) }, singleLine = true, shape = Hd.inner)
}
