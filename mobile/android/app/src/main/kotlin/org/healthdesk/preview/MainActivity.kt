package org.healthdesk.preview

import android.os.Bundle
import android.content.res.Configuration
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.lifecycleScope
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import kotlinx.coroutines.launch
import androidx.activity.viewModels
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.enableEdgeToEdge
import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.material3.adaptive.currentWindowAdaptiveInfo
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.unit.LayoutDirection
import org.healthdesk.preview.design.*
import org.healthdesk.contract.Pane
import org.healthdesk.contract.regions
import java.util.Date
import java.text.DateFormat
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.IntOffset
import org.healthdesk.contract.Hinge
import androidx.activity.compose.setContent
import androidx.compose.foundation.*
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.*
import androidx.compose.ui.unit.dp
import java.time.LocalDate
import java.time.YearMonth

class MainActivity : ComponentActivity() {
    private val shell by viewModels<ShellState>()
    private lateinit var gate: MemberGate
    override fun onUserLeaveHint() { gate.leave(); super.onUserLeaveHint() }
    override fun onPause() { gate.pause(); super.onPause() }
    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (::gate.isInitialized) gate.focus(hasFocus)
    }
    override fun onTopResumedActivityChanged(isTopResumedActivity: Boolean) {
        super.onTopResumedActivityChanged(isTopResumedActivity)
        gate.top(isTopResumedActivity)
    }
    override fun onUserInteraction() { super.onUserInteraction(); gate.touch() }
    override fun onMultiWindowModeChanged(inMultiWindowMode:Boolean,newConfig:Configuration) {
        if (::gate.isInitialized) gate.cancelExperiment()
        super.onMultiWindowModeChanged(inMultiWindowMode,newConfig)
    }
    override fun onConfigurationChanged(newConfig:Configuration) {
        if (::gate.isInitialized) gate.cancelExperiment()
        super.onConfigurationChanged(newConfig)
    }
    override fun onDestroy() { gate.destroy(); super.onDestroy() }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        setRecentsScreenshotEnabled(false)
        enableEdgeToEdge()
        gate = MemberGate(this)
        gate.register()
        // onPostResume precedes AndroidX ON_RESUME. A top-resumed/focus callback
        // arriving before it must not leave the credential selector disabled.
        lifecycle.addObserver(LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) gate.resume()
        })
        // Native posture state includes FLAT/HALF_OPENED and separating/occlusion
        // even when hinge geometry is identical. Invalidate before re-rendering.
        lifecycleScope.launch {
            var prior: List<String>?=null
            WindowInfoTracker.getOrCreate(this@MainActivity).windowLayoutInfo(this@MainActivity).collect { info ->
                val posture=info.displayFeatures.filterIsInstance<FoldingFeature>().map {
                    "${it.bounds}|${it.state}|${it.isSeparating}|${it.occlusionType}|${it.orientation}"
                }
                if(prior!=null && prior!=posture) gate.cancelExperiment()
                prior=posture
            }
        }
        setContent {
            HdTheme {
                val slot = gate.active
                if (slot == null) SideEffect {
                    window.decorView.alpha = 1f
                    window.decorView.importantForAccessibility = android.view.View.IMPORTANT_FOR_ACCESSIBILITY_AUTO
                }
                // No member identity, permission, value or credential in saved state.
                val epoch = slot?.let { gate.dailyEpoch }
                val daily = remember(epoch) { if (epoch == null) null else DailyState(gate) }
                val home = remember(epoch) { if (epoch == null) null else HomeState(gate) }
                LaunchedEffect(daily) { daily?.loadDraft(); home?.load() }
                val hinges = windowHinges()
                val page = shell.page
                val select: (Int) -> Unit = { if(it!=page) gate.cancelExperiment(); shell.accept(ShellEvent.Navigate(it)) }
                var showFacts by rememberSaveable { mutableStateOf(false) }
                PredictiveBackHandler(enabled = slot != null || gate.busy) { progress ->
                    progress.collect { }
                    if (home?.back() != true && daily?.back() != true) {
                        if (slot == null || page == 0) gate.lock() else select(0)
                    }
                }
                AdaptiveHost(hinges, slot != null, daily?.editing == true || daily?.manual?.open == true || home?.editing == true || gate.experimentOpen) { face, rail ->
                    if (slot == null) LockedScreen(face, gate, showFacts, { showFacts = it }) { selected ->
                        shell.accept(ShellEvent.Choose(selected))
                        gate.authenticate(selected)
                    } else key(epoch) {
                        PreviewApp(face, rail, slot, page, select, gate::lock, shell.day,
                            { shell.accept(ShellEvent.Calendar(it)) }, gate.capabilities, gate::refresh,
                            checkNotNull(daily), checkNotNull(home), hinges, gate)
                    }
                }
            }
        }
    }
}

private val pages = listOf(R.string.home, R.string.records, R.string.calendar, R.string.me)

@Composable
internal fun windowHinges() = currentWindowAdaptiveInfo().windowPosture.hingeList.map {
    val b = it.bounds
    if (it.isVertical) Hinge(true, b.left.toInt(), b.right.toInt())
    else Hinge(false, b.top.toInt(), b.bottom.toInt())
}

@Composable
internal fun AdaptiveHost(folds: List<Hinge>, allowRail: Boolean, lowerWork: Boolean = false,
                          content: @Composable (Modifier, Modifier?) -> Unit) {
    BoxWithConstraints(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
        val density = LocalDensity.current
        val insets = WindowInsets.safeContent.union(WindowInsets.ime)
        val l = insets.getLeft(density, LayoutDirection.Ltr)
        val r = insets.getRight(density, LayoutDirection.Ltr)
        val t = insets.getTop(density)
        val b = insets.getBottom(density)
        if (folds.any { it.end > if (it.vertical) constraints.maxWidth else constraints.maxHeight })
            return@BoxWithConstraints
        val safe = Pane(l, t, constraints.maxWidth-l-r, constraints.maxHeight-t-b)
        with(density) {
            val parts = regions(safe, folds, 12.dp.roundToPx())
            val largest = parts.maxByOrNull { it.width.toLong() * it.height } ?: return@BoxWithConstraints
            fun face(area: Pane) = Modifier.absoluteOffset { IntOffset(area.x, area.y) }
                .size(area.width.toDp(), area.height.toDp()).clipToBounds()
            if (allowRail && parts.size == 2 && parts.all { it.height.toDp() >= 200.dp } &&
                parts[0].width.toDp() >= 280.dp && parts[1].width.toDp() >= 320.dp) {
                val menu = if (folds.first().vertical || lowerWork) 0 else 1
                content(face(parts[1-menu]), face(parts[menu]))
            } else if (allowRail && largest.width.toDp() >= 600.dp && largest.height.toDp() >= 400.dp) {
                val width = (if (largest.width.toDp() >= 840.dp) 280.dp else 168.dp).roundToPx()
                content(face(largest.copy(x = largest.x+width, width = largest.width-width)),
                    face(largest.copy(width = width)))
            } else content(face(largest), null)
        }
    }
}

@Composable
private fun LockedScreen(modifier: Modifier, gate: MemberGate, showFacts: Boolean, expand: (Boolean) -> Unit, choose: (Slot) -> Unit) {
    Column(modifier.verticalScroll(rememberScrollState()).padding(Hd.gutter),
        verticalArrangement = Arrangement.spacedBy(Hd.gutter)) {
        Image(painterResource(R.drawable.brand), "HealthDesk", Modifier.width(172.dp))
        Text(stringResource(R.string.unlock), style = MaterialTheme.typography.headlineMedium)
        HdStatus(stringResource(R.string.operator_note))
        HdCard {
            for (slot in Slot.entries) {
                val label = if (slot in gate.existing) R.string.unlock_space else R.string.create_space
                HdButton(stringResource(label, slot.name),
                    gate.ready && gate.foregroundReady && !gate.busy && gate.capabilities.secure) { choose(slot) }
            }
            if (gate.interrupted) HdStatus(stringResource(R.string.interrupted))
            if (!gate.capabilities.secure) HdStatus(stringResource(R.string.need_lock))
            if (!gate.foregroundReady && !gate.busy && gate.capabilities.secure)
                HdStatus(stringResource(R.string.auth_focus_required))
            if (gate.busy) HdStatus(stringResource(R.string.running))
            gate.error?.let { error ->
                val zh = androidx.compose.ui.platform.LocalConfiguration.current.locales[0].language == "zh"
                HdStatus(error.text(zh), failed = true)
                if (error.definition.code == "storage.failed") HdStatus(stringResource(R.string.recover))
                var preview by remember(error) { mutableStateOf(false) }
                TextButton({ preview = !preview }) { Text(stringResource(R.string.diagnostics)) }
                if (preview) Text(error.diagnostic(), style = MaterialTheme.typography.bodySmall)
            }
        }
        Text(stringResource(R.string.boundary))
        Capabilities(gate.capabilities, gate::refresh, showFacts, expand)
    }
}

@Composable
private fun Capabilities(facts: DeviceFacts, refresh: () -> Unit, expanded: Boolean, expand: (Boolean) -> Unit) {
    HdCard {
        TextButton({ expand(!expanded); if (!expanded) refresh() }, Modifier.heightIn(min = 48.dp)) {
            Text(stringResource(R.string.capabilities))
        }
        if (expanded) {
            Capability.entries.forEach { item ->
                val message = when (facts.support(item)) {
                    Support.AVAILABLE -> R.string.available
                    Support.UNAVAILABLE -> R.string.need_lock
                    Support.UNAUTHORIZED -> R.string.unbound
                    Support.RESERVED -> R.string.reserved
                }
                HdPermissionRow(stringResource(item.label), stringResource(message))
            }
            HdStatus(stringResource(R.string.checked, DateFormat.getDateTimeInstance().format(Date(facts.checkedAt))))
            TextButton(refresh) { Text(stringResource(R.string.refresh)) }
        }
    }
}

@Composable
private fun PreviewApp(modifier: Modifier, rail: Modifier?, slot: Slot, page: Int, select: (Int) -> Unit,
                       lock: () -> Unit, date: Long, change: (Long) -> Unit, facts: DeviceFacts, refresh: () -> Unit,
                       daily: DailyState, home: HomeState, geometry: List<Hinge>, gate: MemberGate) {
    val end = LocalDate.now()
    val chosen = LocalDate.ofEpochDay(date)
    val month = daily.recordMonth
    val homeCards = home.layout?.let { deliveredCards.shown(it.items) }
    val range = when (page) {
        0 -> if (homeCards?.any { it.id == CardId.weight } == true)
            WeightWindow(end.minusDays(daily.trendDays - 1L)..end) else null
        1 -> WeightWindow(month.atDay(1)..month.atEndOfMonth(), includeVoids = true)
        2 -> WeightWindow(calendarWindow(chosen, daily.calendarMonth))
        else -> null
    }
    LaunchedEffect(range, daily.refresh) { range?.let(daily::loadRows) }
    val rows = range?.let(daily::rows)
    val detailState = rememberUpdatedState<@Composable (Modifier) -> Unit> { area ->
        Detail(area, page, chosen, { change(it.toEpochDay()) }, facts, refresh, daily, rows, end, home, homeCards, geometry, gate)
    }
    val detail = remember { movableContentOf { area: Modifier -> detailState.value(area) } }
    val navigate: (Int) -> Unit = { if (!home.back() && !daily.back()) select(it) }
    if (rail != null) {
        Navigation(rail, slot, page, navigate, lock)
        detail(modifier)
    } else {
        Column(modifier) {
            TextButton(onClick = lock, modifier = Modifier.align(Alignment.End)) {
                Text(stringResource(R.string.space, slot.name) + " · " + stringResource(R.string.lock))
            }
            detail(Modifier.weight(1f))
            Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState())) {
                pages.forEachIndexed { i, id ->
                    TabButton(id, page == i, Modifier.widthIn(min = 76.dp)) { navigate(i) }
                }
            }
        }
    }
}

@Composable
internal fun Navigation(modifier: Modifier, slot: Slot, page: Int, select: (Int) -> Unit, lock: () -> Unit) {
    Column(modifier.verticalScroll(rememberScrollState()).padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(R.string.space, slot.name), style = MaterialTheme.typography.titleLarge)
        Text(stringResource(if (slot == Slot.A) R.string.space_self else R.string.space_care))
        TextButton(onClick = lock) { Text(stringResource(R.string.lock)) }
        pages.forEachIndexed { i, id -> TabButton(id, page == i, Modifier.fillMaxWidth()) { select(i) } }
    }
}

@Composable
private fun Detail(modifier: Modifier, page: Int, date: LocalDate, change: (LocalDate) -> Unit, facts: DeviceFacts,
                   refresh: () -> Unit, daily: DailyState, rows: List<WeightVersion>?, end: LocalDate,
                   home: HomeState, homeCards: List<CardItem>?, geometry: List<Hinge>, gate: MemberGate) {
    val confirmation = daily.confirmation
    val history = daily.history
    val scroll = key(page, daily.manual.open, daily.manual.scrollKey, daily.editing, history != null, confirmation != null, daily.quickChooser,
        home.editing, home.exitPrompt, home.defaultPreview != null) { rememberScrollState() }
    Column(modifier.verticalScroll(scroll).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Image(painterResource(R.drawable.brand), "HealthDesk", Modifier.width(146.dp))
        Text(stringResource(R.string.offline), color = MaterialTheme.colorScheme.primary)
        Text(stringResource(pages[page]), Modifier.semantics { heading() },
            style = MaterialTheme.typography.headlineMedium)
        Surface(shape = RoundedCornerShape(20.dp), modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                DailyError(daily)
                when {
                    daily.manual.open -> ManualEditor(daily.manual) { if(page==2) change(it) }
                    home.editing -> HomeCardEditor(home, geometry)
                    confirmation != null -> WeightConfirmation(daily, confirmation)
                    daily.editing -> WeightEditor(daily)
                    history != null -> WeightHistory(daily, history)
                    daily.quickChooser -> QuickChooser(daily)
                    else -> when (page) {
                        0 -> {
                            WeightQuick(daily)
                            TextButton({ daily.quickChooser = true }, Modifier.heightIn(min = 48.dp)) {
                                Text(stringResource(R.string.local_quick_record))
                            }
                            HomeLayoutError(home)
                            TextButton(home::open, Modifier.heightIn(min = 48.dp), enabled = !home.busy) {
                                Text(stringResource(R.string.home_edit))
                            }
                            when {
                                homeCards == null && home.failure == null -> HdStatus(stringResource(R.string.local_loading))
                                homeCards?.isEmpty() == true -> HdStatus(stringResource(R.string.home_empty))
                                else -> homeCards?.forEach { card ->
                                    if (card.id == CardId.weight) HdCard {
                                        WeightOverview(daily, rows, end, card.density == CardDensity.COMPACT)
                                    } else MeasurementCard(daily.manual,card,end)
                                }
                            }
                        }
                        1 -> MeasurementPage(daily.manual,null,change) {
                            WeightQuick(daily)
                            RecordMonth(daily, daily.recordMonth, rows)
                        }
                        2 -> MeasurementPage(daily.manual,date,change) { WeightCalendar(daily, date, change, rows) }
                        3 -> {
                            var expanded by remember { mutableStateOf(false) }
                            Text(stringResource(R.string.opened))
                            TextButton({ home.appearance = !home.appearance }, Modifier.heightIn(min = 48.dp)) {
                                Text(stringResource(R.string.home_appearance))
                            }
                            if (home.appearance) {
                                HomeLayoutError(home)
                                HdButton(stringResource(R.string.home_cards), !home.busy, home::open)
                            }
                            Capabilities(facts, refresh, expanded) { expanded = it }
                            M4Entry(gate, geometry)
                            M5Entry(gate, geometry)
                            M7NativeEntry(gate)
                        }
                    }
                }
            }
        }
        Text(stringResource(R.string.boundary), style = MaterialTheme.typography.bodyMedium)
    }
}

@Composable
private fun TabButton(id: Int, active: Boolean, modifier: Modifier, action: () -> Unit) {
    TextButton(onClick = action, modifier = modifier.heightIn(min = 48.dp).semantics { selected = active; role = Role.Tab },
        shape = RoundedCornerShape(10.dp), contentPadding = PaddingValues(4.dp),
        colors = ButtonDefaults.textButtonColors(
            containerColor = animateColorAsState(
                if (active) MaterialTheme.colorScheme.primaryContainer else Color.Transparent,
                tween(Hd.feedback), label = "selection").value,
            contentColor = if (active) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface
        )) { Text(stringResource(id)) }
}
