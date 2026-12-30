package org.healthdesk.hk3

import android.os.Bundle
import android.view.View
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class ReaderActivity : ComponentActivity() {
    private val policy = Policy()
    private val receipt by lazy { getSharedPreferences("hk3-pack", MODE_PRIVATE) }
    private var generation by mutableIntStateOf(0)
    private var blocked by mutableStateOf(false)
    private var fallback by mutableStateOf(false)

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        window.decorView.importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
        window.decorView.importantForContentCapture = View.IMPORTANT_FOR_CONTENT_CAPTURE_NO_EXCLUDE_DESCENDANTS
        when (receipt.getString("state", "initial")) {
            "initial" -> Unit
            "hold" -> { policy.withdraw(Pack.SAMPLE); fallback = true }
            "base" -> { policy.withdraw(Pack.SAMPLE); policy.fallback(Pack.BASE) }
            else -> policy.withdrawVersion(1)
        }
        blocked = policy.selected() == null
        setContent {
            val systemDark = isSystemInDarkTheme()
            var dark by remember(systemDark) { mutableStateOf(systemDark) }
            val locale = LocalConfiguration.current.locales[0].language
            var en by remember(locale) { mutableStateOf(locale != "zh") }
            val text = Labels(en)
            MaterialTheme(colorScheme = if (dark) darkColorScheme(primary = Color(0xffed9ab3),
                background = Color(0xff141519), surface = Color(0xff202126))
                else lightColorScheme(primary = Color(0xff8b2942), background = Color(0xfff8f6f4),
                    surface = Color.White)) {
                Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
                    Column(Modifier.safeDrawingPadding().imePadding().padding(horizontal = 12.dp)) {
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                            TextButton(onClick = { en = !en }, modifier = Modifier.testTag("language")) {
                                Text(if (en) "中文" else "EN")
                            }
                            TextButton(onClick = { dark = !dark }, modifier = Modifier.testTag("theme")) {
                                Text(if (dark) text.light else text.dark)
                            }
                        }
                        key(generation) {
                            val pack = policy.selected()
                            if (blocked || pack == null) {
                                Column(Modifier.verticalScroll(remember { ScrollState(0) })) {
                                    Text(text.withdrawn, Modifier.testTag("blocked"))
                                    if (fallback) Button(onClick = { useBase() }, modifier = Modifier.testTag("fallback")) {
                                        Text(text.useBase)
                                    }
                                }
                            } else {
                                var book by remember { mutableStateOf<Book?>(null) }
                                var failed by remember { mutableStateOf(false) }
                                LaunchedEffect(pack) {
                                    val epoch = generation
                                    val result = withContext(Dispatchers.IO) {
                                        runCatching { loadBook(applicationContext, pack) }.getOrNull()
                                    }
                                    if (epoch == generation && pack == policy.selected()) {
                                        book = result
                                        failed = result == null
                                    }
                                }
                                when {
                                    failed -> Text(text.failed, Modifier.testTag("error"))
                                    book == null -> CircularProgressIndicator()
                                    else -> Library(book!!, text)
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    // Local test receipts only. No exported intent, remote action, or user record.
    internal fun withdrawSample() {
        if (blocked || policy.selected() != Pack.SAMPLE) return
        policy.withdraw(Pack.SAMPLE)
        blocked = true
        generation++
        fallback = receipt.edit().putString("state", "hold").commit()
    }

    internal fun withdrawVersion() {
        policy.withdrawVersion(1)
        blocked = true
        fallback = false
        generation++
        receipt.edit().putString("state", "withdrawn").commit()
    }

    private fun useBase() {
        if (!fallback || !blocked || !receipt.edit().putString("state", "base").commit()) return
        if (!policy.fallback(Pack.BASE)) return
        fallback = false
        blocked = false
        generation++
    }

    override fun onStop() {
        generation++
        super.onStop()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        // No navigation, input, or scroll state in the task snapshot.
        outState.clear()
    }
}

@Composable
private fun Library(book: Book, text: Labels) {
    var domain by remember { mutableStateOf<String?>(null) }
    var query by remember { mutableStateOf("") }
    var active by remember { mutableStateOf<Entry?>(null) }
    val list = remember(domain, query) { ScrollState(0) }
    val focus = LocalFocusManager.current
    val home = domain == null && query.isEmpty()
    fun back() {
        focus.clearFocus()
        if (active != null) active = null else { domain = null; query = "" }
    }
    BackHandler(enabled = !home || active != null) { back() }
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val wide = maxWidth >= 600.dp && LocalConfiguration.current.fontScale < 1.7f
        Row(Modifier.fillMaxSize().testTag(if (wide) "wide" else "compact"),
            horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            if (wide || active == null) {
                Column(Modifier.weight(if (wide) .44f else 1f).fillMaxHeight().verticalScroll(list)) {
                    if (!home) TextButton(onClick = { active = null; back() },
                        modifier = Modifier.testTag("home")) { Text(text.home) }
                    Text(text.title, style = MaterialTheme.typography.headlineSmall)
                    Text(text.preview, style = MaterialTheme.typography.bodySmall)
                    if (home) Text(text.referenceShort, Modifier.testTag("reference-short").padding(vertical = 8.dp),
                        style = MaterialTheme.typography.bodySmall)
                    OutlinedTextField(value = query, onValueChange = {
                        if (it.length <= 128) { query = it; active = null }
                    }, label = { Text(text.search) }, modifier = Modifier.fillMaxWidth().testTag("search"),
                        singleLine = true, keyboardOptions = KeyboardOptions(autoCorrect = false, imeAction = ImeAction.Search))
                    Spacer(Modifier.height(12.dp))
                    if (home) {
                        for (id in listOf("metrics","prevention","training","nutrition","sleep","men","women","sexual")) {
                            val amount = book.entries.count { it.domain == id }
                            ListCard("domain-$id", book.domains.getValue(id).show(text.en),
                                when { amount == 0 -> text.planned; id == "sexual" -> text.sample; else -> "$amount" },
                                amount > 0) { domain = id; focus.clearFocus() }
                        }
                        Text("HK1 · v1 · " + book.pack.profile, style = MaterialTheme.typography.labelMedium)
                        Text(book.pack.digest, style = MaterialTheme.typography.bodySmall)
                    } else {
                        val rows = if (query.isEmpty()) book.entries.filter { it.domain == domain }
                            else book.find(query, domain)
                        if (rows.isEmpty()) Text(text.empty)
                        rows.forEach { entry ->
                            ListCard("item-" + entry.id, entry.title.show(text.en), entry.title.show(!text.en), true) {
                                focus.clearFocus()
                                active = entry
                            }
                        }
                    }
                    Spacer(Modifier.height(24.dp))
                }
            }
            val item = active
            if (item != null) {
                key(item.id) {
                    Column(Modifier.weight(.56f).fillMaxHeight().testTag("detail-" + item.id)
                        .verticalScroll(remember { ScrollState(0) })) {
                        TextButton(onClick = { back() }, modifier = Modifier.testTag("back")) { Text(text.back) }
                        Text(item.title.show(text.en), style = MaterialTheme.typography.headlineSmall)
                        Text(item.title.show(!text.en))
                        if (item.unit.isNotEmpty()) Text(text.unit + " · " + item.unit)
                        Text(if (item.kind == "metric") text.pending else text.sample,
                            color = MaterialTheme.colorScheme.primary, modifier = Modifier.padding(vertical = 12.dp))
                        if (item.sections.isEmpty()) Text(text.hold)
                        for (part in item.sections) {
                            Text(part.title.show(text.en), style = MaterialTheme.typography.titleMedium)
                            Text(part.body.show(text.en), Modifier.padding(bottom = 16.dp))
                        }
                        if (item.sources.isEmpty()) Text(text.sourceMissing, Modifier.testTag("source-missing"),
                            style = MaterialTheme.typography.bodySmall)
                        var expanded by remember { mutableStateOf(false) }
                        OutlinedButton(onClick = { expanded = !expanded },
                            modifier = Modifier.testTag("citations")) { Text(text.sources + " · " + item.sources.size) }
                        if (expanded) item.sources.forEach { id ->
                            val source = book.sources.getValue(id)
                            Text(source.title.show(text.en), style = MaterialTheme.typography.titleMedium)
                            Text(source.publisher + " · " + source.version)
                            Text(source.locator)
                            if (id == "cn-sleep-literacy") Text(text.draft)
                            Text(text.stage(source.stage) + " · " + text.blocked)
                            // Do not infer source-page dates from the version or locator strings.
                            Text(text.originalDateNote, Modifier.testTag("source-date-note"),
                                style = MaterialTheme.typography.bodySmall)
                            Text(text.checkDateNote, Modifier.testTag("source-check-date-note"),
                                style = MaterialTheme.typography.bodySmall)
                            Text(source.url, style = MaterialTheme.typography.bodySmall, modifier = Modifier.padding(bottom = 20.dp))
                        }
                        Text(text.referenceFull, Modifier.testTag("reference-full").padding(vertical = 16.dp),
                            style = MaterialTheme.typography.bodySmall)
                    }
                }
            } else if (wide) {
                Column(Modifier.weight(.56f).verticalScroll(remember { ScrollState(0) })) {
                    Text(text.intro, style = MaterialTheme.typography.headlineSmall)
                    Text(text.pending, Modifier.padding(vertical = 16.dp))
                    Text(text.privacy)
                }
            }
        }
    }
}

@Composable
private fun ListCard(tag: String, heading: String, sub: String, enabled: Boolean, click: () -> Unit) {
    OutlinedCard(onClick = click, enabled = enabled,
        modifier = Modifier.fillMaxWidth().padding(bottom = 8.dp).testTag(tag)) {
        Column(Modifier.padding(16.dp)) {
            Text(heading, style = MaterialTheme.typography.titleMedium)
            Text(sub, style = MaterialTheme.typography.bodySmall)
        }
    }
}
