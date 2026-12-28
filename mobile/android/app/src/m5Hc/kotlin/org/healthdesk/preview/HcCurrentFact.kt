package org.healthdesk.preview

import org.json.JSONArray
import org.healthdesk.contract.SleepMoment
import java.time.Instant
import java.time.LocalDate

/** Local-only selection. A record key cannot select aggregate segments or an arbitrary source. */
internal sealed interface HcLocalKey {
    val kind: HcKind
    class Record(override val kind: HcKind, val origin: String, val id: String) : HcLocalKey {
        init { require(kind != HcKind.STEPS && origin.isNotBlank() && id.isNotBlank()) }
    }
    class Day(val date: LocalDate) : HcLocalKey { override val kind = HcKind.STEPS }
}

/** No IPC/serialization; the ledger remains the sole raw history. */
internal sealed interface HcLocalFact {
    data object NotCurrent : HcLocalFact
    data object NoRecord : HcLocalFact
    data object AggregateGap : HcLocalFact
    data object SourcesIncomplete : HcLocalFact
    data object NeedsReview : HcLocalFact
    class Identity(val origin: String, val recordId: String, val clientId: String?, val revision: Long?)
    class Weight(val identity: Identity, val grams: String, val time: SleepMoment) : HcLocalFact
    class Sleep(val identity: Identity, val start: SleepMoment, val end: SleepMoment) : HcLocalFact
}

private fun JSONArray.nullableLong(i: Int): Long? = if (isNull(i)) null else getLong(i)
private fun JSONArray.nullableText(i: Int): String? = if (isNull(i)) null else getString(i)

/** Decode only the two exact SDK envelopes emitted by HcPage.add and admitted by hc_head.
 * Summaries intentionally do not release device metadata, raw stage details, or an audit journal. */
internal fun decodeSdkHead(key: HcLocalKey.Record, head: HcCurrentSdkHead?,
                           from: Instant, until: Instant): HcLocalFact {
    if (head == null) return HcLocalFact.NotCurrent
    return try {
        val env = JSONArray(head.raw)
        require(env.length() == 3)
        val row = JSONArray(env.getString(0))
        val meta = env.getJSONArray(1)
        val sdk = env.getJSONArray(2)
        require(meta.length() == 7)
        require(meta.getString(0) == key.id && meta.getString(1) == key.origin)
        val client = meta.nullableText(2)?.takeIf { it.isNotBlank() }
        require(client == head.clientId && sdkComparableVersion(client, meta.getLong(3)) == head.revision)
        val identity = HcLocalFact.Identity(key.origin, key.id, client, head.revision)
        fun time(at: String, minutes: Int, zoneIsNull: Boolean, seconds: Long?): SleepMoment {
            require(zoneIsNull && minutes in -1080..1080 && seconds == minutes * 60L)
            return SleepMoment(Instant.parse(at), minutes, null)
        }
        when (key.kind) {
            HcKind.WEIGHT -> {
                require(row.length() == 11 && row.getString(0) == key.origin && row.getString(1) == key.id &&
                    row.nullableLong(2) == head.revision && !row.getBoolean(9) && row.getString(10) == "WEIGHT")
                val grams = row.getString(3)
                val value = Double.fromBits(sdk.getString(0).toLong())
                require(value.isFinite() && row.getString(4) == "g" &&
                    java.math.BigDecimal.valueOf(value).toPlainString() == grams &&
                    row.getInt(5) == grams.substringAfter('.', "").length)
                val at = time(row.getString(6), row.getInt(7), row.isNull(8), sdk.nullableLong(1))
                if (at.instant < from || at.instant >= until) HcLocalFact.NotCurrent
                else HcLocalFact.Weight(identity, grams, at)
            }
            HcKind.SLEEP -> {
                require(row.length() == 9 && row.getString(0) == "SLEEP" && row.getString(1) == key.origin &&
                    row.getString(2) == key.id && row.nullableLong(3) == head.revision &&
                    !row.getBoolean(7) && !row.getBoolean(8))
                fun endpoint(index: Int, sidecar: Int): SleepMoment {
                    val t = row.getJSONArray(index)
                    val minutes = t.nullableLong(1)
                    require(t.length() == 3 && t.isNull(2))
                    return if (minutes == null) {
                        require(sdk.isNull(sidecar))
                        SleepMoment(Instant.parse(t.getString(0)), null, null)
                    } else {
                        require(minutes in -1080L..1080L)
                        time(t.getString(0), minutes.toInt(), true, sdk.nullableLong(sidecar))
                    }
                }
                val start = endpoint(4, 0); val end = endpoint(5, 1)
                require(start.instant < end.instant)
                if (start.instant < from || end.instant > until) HcLocalFact.NotCurrent
                else HcLocalFact.Sleep(identity, start, end)
            }
            HcKind.STEPS -> HcLocalFact.NeedsReview
        }
    } catch (_: Exception) { HcLocalFact.NeedsReview }
}

/** In 05e official aggregates lack a proven complete/ordered provenance set.
 * Even an SDK count of zero is NOT an admitted zero in this candidate. */
internal fun classifyClosedSdkDay(empty: Boolean, overlap: Boolean, issue: String?): HcLocalFact =
    when {
        empty && issue != null -> HcLocalFact.NeedsReview
        empty && overlap -> HcLocalFact.AggregateGap
        empty -> HcLocalFact.NoRecord
        issue == "source-incomplete" || issue == "source-proof" -> HcLocalFact.SourcesIncomplete
        else -> HcLocalFact.NeedsReview
    }
