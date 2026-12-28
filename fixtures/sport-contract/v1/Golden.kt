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
    exactRatios()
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


// Audit repair 0a61386: exact ratio is authoritative; display never replaces it.
private fun exactRatios() {
    var good = 0
    var rejected = 0
    File("ratio.tsv").readLines().forEach { line ->
        val c = line.split('\t')
        val r = Reading(Field.valueOf(c[0]), c[1].takeUnless { it == "-" }, c[2], Statistic.valueOf(c[3]))
        if (c[4] == "REJECT") {
            check(!r.valid()) { line }
            rejected++
        } else {
            check(r.valid()) { line }
            val ratio = r.exactAmount
            val actual = listOf(
                ratio?.first?.toPlainString() ?: "-", ratio?.second?.toString() ?: "-",
                r.amount?.stripTrailingZeros()?.toPlainString() ?: "-", r.amountRounded.toString()
            )
            check(actual == c.drop(4)) { line }
            good++
        }
    }
    check(good == 19 && rejected == 9)
    val recurring = Reading(Field.SPEED, "1000", "0.01-km/h")
    val sameDisplay = Reading(Field.SPEED, "2.777777778", "m/s")
    check(recurring.amount == sameDisplay.amount && recurring != sameDisplay)
    check(recurring.exactAmount != sameDisplay.exactAmount)
    println("PASS exact ratio $good positive/$rejected negative, source identity distinguished")
}
