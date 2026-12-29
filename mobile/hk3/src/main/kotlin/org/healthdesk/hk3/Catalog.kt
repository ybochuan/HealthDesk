package org.healthdesk.hk3

import android.content.Context
import android.database.Cursor
import android.database.sqlite.SQLiteDatabase
import org.json.JSONObject
import java.io.File
import java.security.MessageDigest

data class TextPair(val zh: String, val en: String) {
    fun show(english: Boolean) = if (english) en else zh
}
data class Section(val title: TextPair, val body: TextPair)
data class Source(val title: TextPair, val publisher: String, val version: String, val locator: String,
                  val url: String, val stage: String)
data class Entry(val id: String, val domain: String, val kind: String, val title: TextPair,
                 val unit: String, val lookup: String, val sections: List<Section>, val sources: List<String>)
data class Book(val pack: Pack, val domains: Map<String, TextPair>, val entries: List<Entry>,
                val sources: Map<String, Source>) {
    fun find(input: String, domain: String? = null): List<Entry> {
        val key = term(input) ?: return emptyList()
        return entries.filter { (domain == null || it.domain == domain) && key in it.lookup }
    }
}

internal fun verify(bytes: ByteArray, pack: Pack) {
    require(bytes.size in 1..16 * 1024 * 1024)
    val sha = MessageDigest.getInstance("SHA-256").digest(bytes)
    require(sha.joinToString("") { "%02x".format(it) } == pack.digest)
}

private fun JSONObject.text(name: String) = TextPair(getString(name + "Zh"), getString(name + "En"))
private fun <T> SQLiteDatabase.rows(sql: String, read: Cursor.() -> T) =
    rawQuery(sql, null).use { c -> buildList { while (c.moveToNext()) add(c.read()) } }

// Only compiled assets are accepted. No user-provided SQL, URLs, file names or member DB.
internal fun loadBook(context: Context, pack: Pack): Book {
    val bytes = context.assets.open(pack.profile + ".sqlite").use { it.readNBytes(16 * 1024 * 1024 + 1) }
    verify(bytes, pack)
    val file = File.createTempFile("hk-", ".sqlite", context.cacheDir)
    try {
        file.writeBytes(bytes)
        return SQLiteDatabase.openDatabase(file.path, null,
            SQLiteDatabase.OPEN_READONLY or SQLiteDatabase.NO_LOCALIZED_COLLATORS).use { db ->
            require(db.rows("PRAGMA user_version") { getInt(0) }.single() == 2)
            require(db.rows("PRAGMA application_id") { getInt(0) }.single() == 0x48444B32)
            require(db.rows("SELECT family,schema_version,version,minimum_reader,sequence,profile FROM manifest") {
                getString(0) == "healthdesk.hk.local" && getInt(1) == 2 && getInt(2) == 1 &&
                    getInt(3) == 2 && getInt(4) == 1 && getString(5) == pack.profile
            }.single())
            val domains = db.rows("SELECT id,zh,en FROM categories ORDER BY id") {
                getString(0) to TextPair(getString(1), getString(2))
            }.toMap()
            val sources = db.rows("SELECT id,metadata,stage,distribution FROM sources") {
                require(getString(3) == "blocked")
                val s = JSONObject(getString(1))
                getString(0) to Source(s.text("title"), s.getString("publisher"), s.getString("version"),
                    s.getString("locator"), s.getString("url"), getString(2))
            }.toMap()
            val refs = db.rows("SELECT entry,source FROM entry_sources ORDER BY entry,source") {
                getString(0) to getString(1)
            }.groupBy({ it.first }, { it.second })
            val sections = db.rows("SELECT entry,content FROM sections WHERE status IN ('pending','synthetic') ORDER BY entry,position") {
                val s = JSONObject(getString(1))
                getString(0) to Section(s.text("title"), s.text("body"))
            }.groupBy({ it.first }, { it.second })
            val entries = db.rows("""SELECT id,domain,kind,title_zh,title_en,json_extract(legacy,'$.unit'),terms
                FROM entries JOIN lookup ON entry=id ORDER BY id""") {
                val id = getString(0)
                Entry(id, getString(1), getString(2), TextPair(getString(3), getString(4)),
                    getString(5).orEmpty(), getString(6), sections[id].orEmpty(), refs.getValue(id))
            }
            Book(pack, domains, entries, sources)
        }
    } finally {
        file.delete()
    }
}
