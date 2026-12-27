package org.healthdesk.preview

import androidx.health.connect.client.records.Record
import androidx.health.connect.client.records.SleepSessionRecord
import androidx.health.connect.client.records.StepsRecord
import androidx.health.connect.client.records.WeightRecord
import org.healthdesk.contract.*
import org.json.JSONArray
import java.math.BigDecimal
import java.time.Instant
import java.time.ZoneOffset

private fun ZoneOffset.minutes() = (totalSeconds / 60).takeIf { totalSeconds % 60 == 0 }

private fun Record.evidence() = with(metadata) {
    listOf(id, dataOrigin.packageName, clientRecordId, clientRecordVersion,
        lastModifiedTime.toString(), recordingMethod,
        device?.let { listOf(it.type, it.manufacturer, it.model) })
}

internal class HcPage {
    val rows = mutableListOf<HcPrepared>()
    val segments = mutableListOf<HcSegment>()
    val excluded = mutableSetOf<String>()
    val deleted = mutableListOf<String>()
    val emptyDays = mutableListOf<StepDayWindow>()

    fun add(r: Record, from: Instant, until: Instant, today: Instant) {
        val id = r.metadata.id
        val origin = r.metadata.dataOrigin.packageName
        require(id.isNotBlank() && origin.isNotBlank())
        val version = r.metadata.clientRecordVersion.takeIf { it > 0 }
        fun keep(fact: HcFact, sdk: Any) {
            val item = fact.prepare(from,until)
            // Identity and metadata remain immutable even when a value cannot
            // be represented by the local precision or stage vocabulary.
            rows += item.copy(raw=JSONArray(listOf(item.raw,r.evidence(),sdk)).toString())
        }
        when (r) {
            is WeightRecord -> {
                if (r.time < from || r.time >= until) { excluded += id; return }
                // Android 14+ bridge exposes platform Mass in grams. No inference
                // of a scale display unit or trailing zeros from a double.
                val grams = r.weight.inGrams
                val value = BigDecimal.valueOf(grams).toPlainString()
                keep(HcWeight(origin,id,version,value,"g",value.substringAfter('.',"").length,
                    r.time,r.zoneOffset?.minutes(),null),listOf(grams.toRawBits().toString(),r.zoneOffset?.totalSeconds))
            }
            is SleepSessionRecord -> {
                val stages = r.stages.map {
                    val kind = when (it.stage) {
                        SleepSessionRecord.STAGE_TYPE_UNKNOWN -> "unknown"
                        SleepSessionRecord.STAGE_TYPE_LIGHT -> "light"
                        SleepSessionRecord.STAGE_TYPE_DEEP -> "deep"
                        SleepSessionRecord.STAGE_TYPE_REM -> "rem"
                        SleepSessionRecord.STAGE_TYPE_AWAKE -> "awake"
                        else -> "unmapped"
                    }
                    SleepStage(kind,it.startTime,it.endTime)
                }
                val fact = HcSleep(origin,id,version,
                    SleepMoment(r.startTime,r.startZoneOffset?.minutes(),null),
                    SleepMoment(r.endTime,r.endZoneOffset?.minutes(),null),stages.takeIf { it.isNotEmpty() })
                if (!fact.within(from,until)) { excluded += id; return }
                keep(fact, listOf(r.startZoneOffset?.totalSeconds,
                    r.endZoneOffset?.totalSeconds,r.stages.map { it.stage }))
            }
            is StepsRecord -> {
                // Segment evidence for closed days only. Never add these counts.
                if (r.startTime >= from && r.endTime <= today)
                    segments += HcSegment(id,JSONArray(listOf(r.evidence(),r.startTime.toString(),
                        r.endTime.toString(),r.startZoneOffset?.totalSeconds,r.endZoneOffset?.totalSeconds,r.count)).toString(),
                        r.startTime.toEpochMilli(),r.endTime.toEpochMilli())
                else excluded += id
            }
            else -> refuse("input.invalid")
        }
    }

    fun day(window: StepDayWindow, value: Long?, sources: Set<String>, spn: String?) {
        val absent = value == null && sources.isEmpty()
        if (absent) { emptyDays += window; return }
        val origins = sources.sorted().map { name ->
            val kind = when {
                name == "android" -> StepOriginKind.NATIVE_PHONE
                name == spn -> StepOriginKind.DEVICE_SPN
                name.startsWith("com.android.healthconnect.") -> StepOriginKind.UNKNOWN
                else -> StepOriginKind.VENDOR_APP
            }
            // Priority and contributing zone are not supplied by Aggregate.
            StepOrigin(name,spn?.takeIf { name == it },kind,0,null)
        }
        val rule = DailyStepRules.PLATFORM_RULE
        val sample = StepSample(window.date,window.start,window.end,value,
            if (value == null) StepPresence.EXPLICIT_MISSING else StepPresence.VALUE,
            "count",rule,false,origins)
        rows += HcSteps(HcSteps.PLATFORM,window.identity(rule),null,sample)
            .prepare(window.start.instant,window.end.instant)
    }
}
