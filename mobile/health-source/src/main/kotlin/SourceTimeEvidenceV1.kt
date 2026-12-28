package org.healthdesk.source

import java.time.Instant
import java.time.ZoneId
import java.time.ZoneOffset
import org.healthdesk.contract.SleepAssessment
import org.healthdesk.contract.SleepMoment
import org.healthdesk.contract.SleepRules

/** Exact evidence shape, not a claim of source authorization or medical validity. */
enum class TimeEvidenceKindV1 { UTC_ONLY, OFFSET_ONLY, IANA_AND_OFFSET }

/**
 * Versioned, independent time evidence for a read-only source view. The caller
 * must prove that these fields actually came from its authorized observation.
 * Never convert this into Point/Change by guessing a zone, offset, or precision.
 * Missing IANA and missing offset have different meanings. No local day is
 * manufactured from an unknown offset.
 *
 * This type is deliberately NOT a Body, exchange envelope, or storage grant.
 */
@ConsistentCopyVisibility
data class SourceMomentV1 private constructor(
    val utc: Instant,
    val originalOffsetSeconds: Int?,
    val originalZoneId: String?
) {
    val schemaVersion get() = 1
    val kind: TimeEvidenceKindV1 get() = when {
        originalZoneId != null -> TimeEvidenceKindV1.IANA_AND_OFFSET
        originalOffsetSeconds != null -> TimeEvidenceKindV1.OFFSET_ONLY
        else -> TimeEvidenceKindV1.UTC_ONLY
    }
    override fun toString() = "SourceMomentV1(${kind.name})"
    companion object {
        private val first = Instant.parse("0001-01-01T00:00:00Z")
        private val last = Instant.parse("9999-12-31T23:59:59.999Z")
        private val zones = ZoneId.getAvailableZoneIds()

        /** Only exact millisecond UTC and known minute offsets in the current
         * source-contract range. Reject incompatible evidence; raw provider
         * records remain with the native source owner, not in a second journal. */
        fun of(utc: Instant, originalOffsetSeconds: Int?, originalZoneId: String?): SourceMomentV1? {
            if (utc < first || utc > last || utc.nano % 1_000_000 != 0) return null
            if (originalOffsetSeconds == null)
                return if (originalZoneId == null) SourceMomentV1(utc,null,null) else null
            if (originalOffsetSeconds !in -50400..50400 || originalOffsetSeconds % 60 != 0) return null
            val offset = ZoneOffset.ofTotalSeconds(originalOffsetSeconds)
            if (utc.atOffset(offset).year !in 1..9999) return null
            if (originalZoneId != null) {
                if (originalZoneId !in zones || originalZoneId == "localtime" ||
                    originalZoneId.startsWith("posix/") || originalZoneId.startsWith("right/")) return null
                if (ZoneId.of(originalZoneId).rules.getOffset(utc) != offset) return null
            }
            return SourceMomentV1(utc,originalOffsetSeconds,originalZoneId)
        }

        /** The native contract has already named minute offsets; no UTC
         * offset or IANA is synthesized when the field was absent. */
        fun fromMoment(moment: SleepMoment): SourceMomentV1? {
            val seconds = moment.offsetMinutes?.let {
                if (it !in -840..840) return null
                it * 60
            }
            return of(moment.instant,seconds,moment.zoneId)
        }
    }
}

/** Endpoint evidence only (no stages, quality verdict, wake date, or daily
 * bucket). Reuse the existing interval rule; passing does not mean a sleep
 * observation was admitted or stages were absent. */
@ConsistentCopyVisibility
data class SourceIntervalTimeV1 private constructor(
    val start: SourceMomentV1,
    val end: SourceMomentV1
) {
    val schemaVersion get() = 1
    override fun toString() = "SourceIntervalTimeV1"

    companion object {
        fun fromMoments(start: SleepMoment, end: SleepMoment): SourceIntervalTimeV1? {
            val a=SourceMomentV1.fromMoment(start) ?: return null
            val b=SourceMomentV1.fromMoment(end) ?: return null
            if (SleepRules.evaluate(start,end,null) !is SleepAssessment.Valid) return null
            return SourceIntervalTimeV1(a,b)
        }
    }
}
