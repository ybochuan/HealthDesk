package org.healthdesk.source

import java.io.File
import java.security.MessageDigest

// Test adapter compiled against the pinned U07 JVM candidate, never packaged.
private fun ExerciseSession.canonical() = buildString {
    fun millis(at: java.time.Instant) = at.toEpochMilli() - window.start.toEpochMilli()
    fun reading(r: Reading?) = if (r == null) "-" else listOf(
        r.field, r.raw ?: "-", r.unit, r.amount?.stripTrailingZeros()?.toPlainString() ?: "-",
        r.field.unit, r.statistic, r.calculation
    ).joinToString(" ")
    appendLine("v1 $sport ${window.start.toEpochMilli()} ${window.end.toEpochMilli()} $startOffset $endOffset ${timer?.toMillis() ?: "-"}")
    appendLine(reading(distance))
    check(pauses == null)
    laps.forEachIndexed { i, lap ->
        appendLine("lap ${millis(lap.start)} ${millis(lap.end)} ${lapTimers.getOrNull(i)?.toMillis() ?: "-"} ${lapMetres.getOrNull(i) ?: "-"}")
    }
    segments.forEach { appendLine("segment ${millis(it.start)} ${millis(it.end)}") }
    samples.forEach { appendLine("point ${millis(it.at)} ${reading(it.reading)}") }
}

fun main(args: Array<String>) {
    speedContract()
    val dir = File(args.single())
    File("fixtures.sha256").readLines().forEach { row ->
        val (hash, name) = row.split("  ")
        val bytes = File(dir,name).readBytes()
        check(MessageDigest.getInstance("SHA-256").digest(bytes).joinToString("") { "%02x".format(it) } == hash)
        val actual = try {
            when (name) {
                "run.tcx" -> decodeSportXml(bytes,SportFormat.TCX)
                "walk.gpx" -> decodeSportXml(bytes,SportFormat.GPX)
                else -> decodeFit(bytes)
            }
        } catch (_: IllegalArgumentException) { null }
        val expected = File("vectors.tsv").readLines().single { it.substringBefore('\t') == name }.substringAfter('\t')
        if (expected == "reject") check(actual == null)
        else check(requireNotNull(actual).canonical() == File(expected).readText()) { name }
    }
}

private fun speedContract() {
    fun speed(raw: String?) = Reading(Field.SPEED,raw,"0.01-km/h")
    val digest = MessageDigest.getInstance("SHA-256")
    fun exact(r: Reading) = r.exactAmount?.let { "${it.first.toPlainString()}/${it.second}" } ?: "-"
    File("speed.tsv").readLines().forEach { line ->
        val (raw,ratio,display,rounded) = line.split('\t')
        val r = speed(raw.takeUnless { it == "-" })
        check(r.valid() == (ratio != "reject"))
        if (r.valid()) {
            check(exact(r) == ratio && (r.amount?.stripTrailingZeros()?.toPlainString() ?: "-") == display)
            check(r.amountRounded.toString() == rounded)
            check(r == r.copy())
        }
    }
    check(speed(null) != speed("0"))
    check(speed("3600") != Reading(Field.SPEED,"10","m/s"))
    check(speed("3600").amount!!.compareTo(Reading(Field.SPEED,"10","m/s").amount!!) == 0)
    for (i in 0..65536) {
        val r = speed(i.takeUnless { it == 65536 }?.toString())
        check(r.valid() == (i <= 54000 || i == 65536))
        if (r.valid()) digest.update("v1 ${r.field} ${r.raw ?: "-"} ${r.unit} ${exact(r)} ${r.field.unit} ${r.statistic} ${r.calculation}\n".toByteArray())
    }
    check(digest.digest().joinToString("") { "%02x".format(it) } == File("speed.sha256").readText().trim())
    println("PASS exact speed, projection and digest")
}
