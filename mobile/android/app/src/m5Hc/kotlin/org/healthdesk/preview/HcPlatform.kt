package org.healthdesk.preview

import android.content.Context
import android.content.pm.PackageManager
import android.health.connect.HealthConnectManager
import android.os.Build
import android.os.OutcomeReceiver
import android.os.ext.SdkExtensions
import androidx.health.connect.client.HealthConnectClient
import androidx.health.connect.client.HealthConnectFeatures
import androidx.health.connect.client.changes.DeletionChange
import androidx.health.connect.client.changes.UpsertionChange
import androidx.health.connect.client.permission.HealthPermission
import androidx.health.connect.client.records.SleepSessionRecord
import androidx.health.connect.client.records.StepsRecord
import androidx.health.connect.client.records.WeightRecord
import androidx.health.connect.client.request.AggregateRequest
import androidx.health.connect.client.request.ChangesTokenRequest
import androidx.health.connect.client.request.ReadRecordsRequest
import androidx.health.connect.client.time.TimeRangeFilter
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.healthdesk.contract.DailyStepRules
import org.json.JSONArray
import java.time.Instant
import java.time.ZoneId
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit

private fun HcKind.type() = when (this) {
    HcKind.WEIGHT -> WeightRecord::class
    HcKind.SLEEP -> SleepSessionRecord::class
    HcKind.STEPS -> StepsRecord::class
}
internal fun HcKind.permission() = HealthPermission.getReadPermission(type())

/** MemberGate worker only. System permission is necessary even for a fresh,
 * one-shot local read. Never accept a permission callback as that local grant. */
internal class HcPlatform(
    context: Context, private val owner: HcOwner, private val live: () -> Boolean
) : AutoCloseable {
    private val app = context.applicationContext
    private val extension get() = SdkExtensions.getExtensionVersion(Build.VERSION_CODES.UPSIDE_DOWN_CAKE)
    @Volatile private var closed = false
    override fun close() { closed = true }

    private fun current() {
        if (closed || !live() || app.packageName != "org.healthdesk.preview.m5hc") refuse("session.locked")
    }

    private fun granted(kind: HcKind) =
        app.checkSelfPermission(kind.permission()) == PackageManager.PERMISSION_GRANTED

    fun inspect(): HcProjection {
        current()
        if (owner.slot != Slot.A) return HcProjection(null,null,HcKind.entries.associateWith { HcAccess.FORBIDDEN })
        val status = HealthConnectClient.getSdkStatus(app)
        val client = if (status == HealthConnectClient.SDK_AVAILABLE) HealthConnectClient.getOrCreate(app) else null
        val permissions = runBlocking {
            withTimeout(15_000) { client?.permissionController?.getGrantedPermissions().orEmpty() }
        }
        current()
        // SDK 1.1.0 has no per-feature flag for the three base types. Probe
        // optional features separately and never request either capability.
        val optional = client?.features?.let {
            listOf(it.getFeatureStatus(HealthConnectFeatures.FEATURE_READ_HEALTH_DATA_HISTORY),
                it.getFeatureStatus(HealthConnectFeatures.FEATURE_READ_HEALTH_DATA_IN_BACKGROUND))
        }
        val types = HcKind.entries.associateWith { kind ->
            when {
                status == HealthConnectClient.SDK_UNAVAILABLE_PROVIDER_UPDATE_REQUIRED -> HcAccess.UPDATE_REQUIRED
                client == null -> HcAccess.UNAVAILABLE
                optional == null || app.getSystemService(HealthConnectManager::class.java) == null -> HcAccess.UNSUPPORTED
                !granted(kind) || kind.permission() !in permissions -> HcAccess.NEEDS_PERMISSION
                else -> HcAccess.READY
            }
        }
        current()
        return HcProjection(Build.VERSION.SDK_INT,extension,types,
            extension >= 20 && app.packageManager.hasSystemFeature(PackageManager.FEATURE_SENSOR_STEP_COUNTER),optional)
    }

    // Public extension-22 API. Avoid linking a newer framework class on U17
    // or guessing this app's synthetic package from a vendor name.
    private fun currentSpn(): String? {
        if (extension < 22) return null
        val manager = app.getSystemService(HealthConnectManager::class.java) ?: return null
        val result = CompletableFuture<String?>()
        return runCatching {
            val callback = object : OutcomeReceiver<Any,Exception> {
                override fun onResult(value: Any) {
                    result.complete(runCatching {
                        val origin = value.javaClass.getMethod("getDeviceDataOrigin").invoke(value)
                        origin.javaClass.getMethod("getPackageName").invoke(origin) as String
                    }.getOrNull())
                }
                override fun onError(error: Exception) { result.complete(null) }
            }
            HealthConnectManager::class.java.getMethod("getCurrentDeviceDataSource",
                java.util.concurrent.Executor::class.java,OutcomeReceiver::class.java)
                .invoke(manager,app.mainExecutor,callback)
            result.get(3,TimeUnit.SECONDS)
        }.getOrNull()
    }

    fun read(member: OpenMember, lease: MemberGate.ExperimentLease, kind: HcKind,
             zone: ZoneId, reset: Boolean = false, beforeCommit: () -> Unit = {}): HcProgress =
        scan(member,lease,kind,zone,reset,beforeCommit,null,null)

    /** Optional m5Hc lab path only. A deliberate fresh foreground scan, not a background retry
     * or a browse-history API. Only the one selected item is offered synchronously to the
     * member worker; consumers must not cache it or dispatch it outside the same grant. */
    fun readFreshWithFact(member: OpenMember, lease: MemberGate.ExperimentLease, key: HcLocalKey,
                          zone: ZoneId, consume: (HcLocalFact) -> Unit): HcProgress =
        scan(member,lease,key.kind,zone,true,{},key,consume)

    private fun scan(member: OpenMember, lease: MemberGate.ExperimentLease, kind: HcKind,
                     zone: ZoneId, reset: Boolean, beforeCommit: () -> Unit,
                     key: HcLocalKey?, consume: ((HcLocalFact) -> Unit)?): HcProgress {
        fun verify() {
            current()
            if (owner.slot != Slot.A || member.spaceId != owner.space || member.slot != owner.slot ||
                !lease.live() || !granted(kind)) refuse("session.locked")
        }
        verify()
        if (inspect().types[kind] != HcAccess.READY) refuse("session.locked")
        val client = HealthConnectClient.getOrCreate(app)
        val store = member.sourceStore
        val source = JSONArray(listOf(owner.space,"android.hc.v1",kind.name)).toString()
        val now = Instant.ofEpochMilli(System.currentTimeMillis())
        val date = now.atZone(zone).toLocalDate()
        val today = DailyStepRules.window(date,zone.id)?.start?.instant ?: refuse("input.invalid")
        val days = (7L downTo 1L).map {
            DailyStepRules.window(date.minusDays(it),zone.id) ?: refuse("input.invalid")
        }
        if(key is HcLocalKey.Day && days.none { it.date==key.date }) refuse("input.invalid")
        val from = days.first().start.instant
        fun scope(until: Instant, page: String?) =
            JSONArray(listOf(zone.id,from.toEpochMilli(),until.toEpochMilli(),page)).toString()
        var saved = store.cursor(source)
        val previous = saved?.let { JSONArray(it.scope) }
        val moved = previous != null && (previous.getString(0) != zone.id ||
            previous.getLong(1) != from.toEpochMilli() || previous.getLong(2) > now.toEpochMilli())
        var rebuilt = reset || moved
        var gap = moved || saved?.reason == Rebuild.DISCONTINUITY
        var expired = false
        suspend fun <T> checked(call: suspend () -> T): T {
            verify()
            val permissions = withTimeout(15_000) { client.permissionController.getGrantedPermissions() }
            if (kind.permission() !in permissions) refuse("session.locked")
            verify()
            return withTimeout(15_000) { call() }.also { verify() }
        }
        suspend fun baseline(): HcCursor {
            val token = checked { client.getChangesToken(ChangesTokenRequest(setOf(kind.type()))) }
            require(token.isNotBlank())
            return HcCursor(scope(now,null),token,0,0,reason=when {
                gap -> Rebuild.DISCONTINUITY
                rebuilt -> Rebuild.RESCAN
                else -> Rebuild.INITIAL
            })
        }
        return runBlocking {
            var cursor = saved?.takeUnless { rebuilt } ?: baseline()
            var pages = 0
            repeat(128) {
                verify()
                val batch = HcPage()
                val index = cursor.page
                var done = false
                val next = if (index != null) {
                    val spec = JSONArray(cursor.scope)
                    val end = Instant.ofEpochMilli(spec.getLong(2))
                    val token = if (spec.isNull(3)) null else spec.getString(3)
                    val response = checked {
                        client.readRecords(ReadRecordsRequest(kind.type(),TimeRangeFilter.between(from,end),
                            pageSize=100,pageToken=token))
                    }
                    require(response.records.size <= 100 && (token == null || response.pageToken != token))
                    response.records.forEach { batch.add(it,from,end,today) }
                    cursor.copy(scope=scope(end,response.pageToken),page=response.pageToken?.let { index+1 },serial=newId())
                } else {
                    val response = checked { client.getChanges(cursor.token) }
                    if (response.changesTokenExpired) {
                        if (expired) refuse("operation.conflict")
                        expired = true
                        gap = true
                        rebuilt = true
                        cursor = baseline()
                        return@repeat
                    }
                    require(response.nextChangesToken.isNotBlank() &&
                        (!response.hasMore || response.nextChangesToken != cursor.token))
                    for (change in response.changes) when (change) {
                        is UpsertionChange -> {
                            require(kind.type().isInstance(change.record))
                            batch.add(change.record,from,now,today)
                        }
                        is DeletionChange -> batch.deleted += change.recordId.also { require(it.isNotBlank()) }
                        else -> refuse("internal.unavailable")
                    }
                    done = !response.hasMore
                    cursor.copy(scope=scope(now,null),token=response.nextChangesToken,change=Math.addExact(cursor.change,1),serial=newId())
                }
                val refreshDays = done && kind == HcKind.STEPS
                if (refreshDays) {
                    verify()
                    val spn = currentSpn()
                    for (day in days) {
                        val result = checked { client.aggregate(AggregateRequest(setOf(StepsRecord.COUNT_TOTAL),
                            TimeRangeFilter.between(day.start.instant,day.end.instant))) }
                        batch.day(day,result[StepsRecord.COUNT_TOTAL],result.dataOrigins.map { it.packageName }.toSet(),spn)
                    }
                }
                verify()
                lease.commit {
                    verify()
                    store.write(source,saved,next,index==0,batch.rows,from.toEpochMilli(),now.toEpochMilli(),
                        batch.deleted,batch.segments,refreshDays,batch.excluded,kind == HcKind.STEPS) {
                        beforeCommit()
                        verify()
                    }
                }
                saved = next
                cursor = next
                pages++
                verify()
                if (done) {
                    val missing = store.missingAggregates(source,batch.emptyDays)
                    val progress=store.progress(source,pages,gap,rebuilt,kind)
                        .copy(stepNoRecord=batch.emptyDays.size - missing,stepAggregateGaps=missing)
                    verify()
                    if(key!=null) {
                        // Never consult retained history while denied. The ordinary read() has no
                        // selection and incurs no new probes. No P1 fixture grant or transfer path.
                        fun checkSelection() {
                            verify()
                            if(store.cursor(source)!=next || Instant.now().atZone(zone).toLocalDate()!=date)
                                refuse("operation.conflict")
                        }
                        withVerifiedSdkFact(lease,{ checked { Unit } },::checkSelection,{
                            when(key) {
                                is HcLocalKey.Record -> decodeSdkHead(key,
                                    store.currentSdkHead(kind,key.origin,key.id,next.serial,lease,::verify),from,now)
                                is HcLocalKey.Day -> {
                                    val day=days.single { it.date==key.date }
                                    val empty=day in batch.emptyDays
                                    val item=batch.rows.singleOrNull {
                                        it.row is HcSteps && it.row.id==day.identity(DailyStepRules.PLATFORM_RULE)
                                    }
                                    classifyClosedSdkDay(empty,empty && store.missingAggregates(source,listOf(day))>0,item?.issue)
                                }
                            }
                        },checkNotNull(consume))
                    }
                    return@runBlocking progress
                }
            }
            refuse("internal.unavailable")
        }
    }
}
