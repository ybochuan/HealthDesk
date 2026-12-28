package org.healthdesk.preview

import android.os.Build
import android.os.Bundle
import android.os.ext.SdkExtensions
import androidx.health.connect.client.HealthConnectClient
import androidx.health.connect.client.permission.HealthPermission
import androidx.health.connect.client.records.StepsRecord
import androidx.health.connect.client.records.metadata.DataOrigin
import androidx.health.connect.client.request.AggregateRequest
import androidx.health.connect.client.request.ReadRecordsRequest
import androidx.health.connect.client.time.TimeRangeFilter
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import java.time.LocalDate
import java.time.ZoneId
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.junit.Assert.*
import org.junit.Test
import org.healthdesk.contract.DailyStepRules

/** Observation only: no seed, write, local ledger or raw measurement logging. */
class HcAggregateDiagnosticTest {
    @Test fun seededAggregateVisibility() {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val context = instrumentation.targetContext
        check(InstrumentationRegistry.getArguments().getString("synthetic05eDiagnostic") == "existing-seed-only")
        check(Build.VERSION.SDK_INT == 36 && Build.HARDWARE == "ranchu" &&
            Build.SUPPORTED_ABIS.first() == "x86_64" && Build.MODEL == "sdk_gphone64_x86_64")
        check(context.packageName == "org.healthdesk.preview.m5hc")
        val writer = "org.healthdesk.synthetic.hc05e"
        val expectedOrigin = setOf(DataOrigin(writer))
        val zone = ZoneId.of("Etc/UTC")
        val today = LocalDate.now(zone)
        val observations = mutableListOf<String>()
        ActivityScenario.launch(MainActivity::class.java).use {
            check(HealthConnectClient.getSdkStatus(context) == HealthConnectClient.SDK_AVAILABLE)
            val client = HealthConnectClient.getOrCreate(context)
            runBlocking {
                suspend fun <T> checked(call: suspend () -> T): T {
                    check(HealthPermission.getReadPermission(StepsRecord::class) in
                        withTimeout(15_000) { client.permissionController.getGrantedPermissions() })
                    return withTimeout(15_000) { call() }
                }
                data class Day(val ago: Long, val range: TimeRangeFilter, val segments: Int)
                val days = (7L downTo 1L).map { ago ->
                    val window = requireNotNull(DailyStepRules.window(today.minusDays(ago), zone.id))
                    val range = TimeRangeFilter.between(window.start.instant, window.end.instant)
                    val raw = checked {
                        client.readRecords(ReadRecordsRequest(StepsRecord::class, range, pageSize=100))
                    }
                    // Abort before requesting aggregate if this is not the exact synthetic fixture.
                    check(raw.pageToken == null)
                    check(raw.records.all { record ->
                        record.metadata.dataOrigin.packageName == writer &&
                            record.metadata.clientRecordId in setOf("walk-0", "walk-1")
                    })
                    Day(ago, range, raw.records.size)
                }
                assertEquals(2, days.sumOf { it.segments })
                assertEquals(listOf(2L,1L), days.filter { it.segments > 0 }.map { it.ago })
                assertTrue(days.filter { it.segments > 0 }.all { it.segments == 1 })
                observations += "HC05E_DIAG sdk=36 extension=" +
                    SdkExtensions.getExtensionVersion(Build.VERSION_CODES.UPSIDE_DOWN_CAKE)
                for (day in days) {
                    val default = checked {
                        client.aggregate(AggregateRequest(setOf(StepsRecord.COUNT_TOTAL), day.range))
                    }
                    val filtered = checked {
                        client.aggregate(AggregateRequest(setOf(StepsRecord.COUNT_TOTAL), day.range,
                            dataOriginFilter=expectedOrigin))
                    }
                    // Check provenance, not values. Never print a measurement or package name.
                    check(default.dataOrigins.all { it.packageName == writer })
                    check(filtered.dataOrigins.all { it.packageName == writer })
                    observations += "HC05E_DIAG ago=" + day.ago +
                        " segments=" + day.segments +
                        " defaultMetric=" + (default[StepsRecord.COUNT_TOTAL] != null) +
                        " defaultSources=" + default.dataOrigins.size +
                        " defaultWriter=" + default.dataOrigins.containsAll(expectedOrigin) +
                        " filteredMetric=" + (filtered[StepsRecord.COUNT_TOTAL] != null) +
                        " filteredSources=" + filtered.dataOrigins.size +
                        " filteredWriter=" + filtered.dataOrigins.containsAll(expectedOrigin)
                }
            }
        }
        instrumentation.sendStatus(2, Bundle().apply {
            putString("stream", "\n" + observations.joinToString("\n") + "\n")
        })
    }
}
