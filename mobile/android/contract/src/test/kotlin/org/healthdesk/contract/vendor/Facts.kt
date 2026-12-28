package org.healthdesk.contract.vendor

import org.healthdesk.contract.*
import java.time.Instant
import java.time.ZoneId

// The synthetic issuer guarantees stable IDs, terminal deletes and (when present)
// positive, monotone revisions for a single client. No real vendor inherits this.
internal data class Key(val source: Source, val issuer: String, val id: String) {
    fun belongsTo(expected: Source) = source == expected && issuer.isNotBlank() && id.isNotBlank()
}

internal data class Reading(val key: Key, val client: String?, val revision: Long?, val value: Value) {
    fun valid(source: Source, window: Window, now: Instant): Boolean =
        key.belongsTo(source) && value.metric == source.route.metric &&
            (client == null || client.isNotBlank()) &&
            (revision == null || (client != null && revision in 1..9007199254740991L)) &&
            value.valid(window, now)

    fun follows(old: Reading?): Boolean = old == null || this == old ||
        (key == old.key && client == old.client && revision != null && old.revision != null &&
            revision > old.revision && (value !is Steps || value == old.value))
}

internal sealed interface Value {
    val metric: Metric
    fun valid(window: Window, now: Instant): Boolean
}

// Preserve the R0-compatible decimal lexeme. Never parse through floating point.
internal data class Weight(val at: SleepMoment, val text: String, val unit: String, val scale: Int) : Value {
    override val metric = Metric.WEIGHT

    override fun valid(window: Window, now: Instant): Boolean {
        if (!text.matches(Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")) ||
            unit !in setOf("kg", "g") || scale != text.substringAfter('.', "").length) return false
        if (at.instant < window.from || at.instant >= window.until || at.instant > now ||
            at.instant.nano % 1_000_000 != 0 || at.instant < Instant.parse("0001-01-01T00:00:00Z") ||
            at.instant > Instant.parse("9999-12-31T23:59:59.999Z")) return false
        val offset = at.offsetMinutes ?: return false
        if (offset !in -840..840 || at.instant.plusSeconds(60L * offset).atZone(ZoneId.of("UTC")).year !in 1..9999)
            return false
        val zone = at.zoneId ?: return true
        return zone in ZoneId.getAvailableZoneIds() && zone != "localtime" &&
            !zone.startsWith("right/") && !zone.startsWith("posix/") &&
            ZoneId.of(zone).rules.getOffset(at.instant).totalSeconds == offset * 60
    }
}

internal data class Sleep(val start: SleepMoment, val end: SleepMoment, val stages: List<SleepStage>?) : Value {
    override val metric = Metric.SLEEP

    override fun valid(window: Window, now: Instant): Boolean =
        start.instant >= window.from && end.instant <= minOf(window.until, now) &&
            (SleepRules.evaluate(start,end,stages) as? SleepAssessment.Valid)?.wakeDate != null
}

internal data class Steps(val sample: StepSample) : Value {
    override val metric = Metric.STEPS

    override fun valid(window: Window, now: Instant): Boolean =
        sample.start.instant >= window.from && sample.end.instant <= window.until &&
            sample.rule == DailyStepRules.RULE && DailyStepRules.evaluate(sample,now) is DailyStepAssessment.Fact
}

// Detach collection-valued fields on ingress and egress.
internal fun Reading.snapshot(): Reading = when (value) {
    is Weight -> this
    is Sleep -> copy(value=value.copy(stages=value.stages?.toList()))
    is Steps -> copy(value=Steps(value.sample.copy(sources=value.sample.sources.toList())))
}
