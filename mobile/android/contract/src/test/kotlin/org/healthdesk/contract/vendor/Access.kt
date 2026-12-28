package org.healthdesk.contract.vendor

import org.healthdesk.contract.*
import java.time.Instant

internal enum class Vendor { HUAWEI, OPPO, FIXTURE }
internal enum class Region { CN, GLOBAL }
internal enum class Path { HC, SDK, REST, PARTNER, OFFICIAL_FILE, SYNTHETIC }
internal enum class Metric { SERVICE, WEIGHT, SLEEP, STEPS, HEART_RATE, EXERCISE, SPO2 }
internal enum class Op { CONNECT, READ, HISTORY, CHANGES, DELETE_NOTICE, STORE, DISPLAY, BACKUP, EXPORT, DESKTOP, REVOKE }
internal enum class Status { UNKNOWN, DENIED, DOCUMENTED, SYNTHETIC }
internal data class Route(val vendor: Vendor, val region: Region, val path: Path, val version: String, val metric: Metric)
internal data class Window(val from: Instant, val until: Instant) {
    init { require(from < until) }
    fun covers(other: Window) = from <= other.from && other.until <= until
}
internal data class Evidence(val route: Route, val op: Op, val status: Status, val ref: String,
    val window: Window? = null, val expires: Instant? = null)
internal class Matrix(rows: List<Evidence>) {
    private val cells = rows.groupBy { it.route to it.op }

    private fun row(route: Route, op: Op) =
        cells[route to op]?.singleOrNull()?.takeIf { it.ref.isNotBlank() }

    fun status(route: Route, op: Op) = row(route, op)?.status ?: Status.UNKNOWN

    fun allowed(route: Route, op: Op, now: Instant): Window? {
        if (route.vendor != Vendor.FIXTURE || route.path != Path.SYNTHETIC ||
            route.version != "1" || route.metric !in setOf(Metric.WEIGHT, Metric.SLEEP, Metric.STEPS) ||
            op !in setOf(Op.READ, Op.CHANGES, Op.DELETE_NOTICE)) return null
        val evidence = row(route, op) ?: return null
        return evidence.window?.takeIf {
            evidence.status == Status.SYNTHETIC && evidence.expires != null && now < evidence.expires
        }
    }
}

// References point to the public evidence table in V1.0, reviewed 2026-12-28.
// Connectivity evidence is service-wide and never a metric permission.
internal val ohealth = Route(Vendor.OPPO, Region.GLOBAL, Path.HC, "4.20.23", Metric.SERVICE)
internal val publicEvidence = Matrix(listOf(
    Evidence(ohealth, Op.CONNECT, Status.DOCUMENTED, "O1"),
    Evidence(Route(Vendor.OPPO, Region.CN, Path.PARTNER, "unverified", Metric.SERVICE),
        Op.CONNECT, Status.DOCUMENTED, "O2"),
    Evidence(Route(Vendor.HUAWEI, Region.CN, Path.SDK, "6.10.0.301", Metric.SERVICE),
        Op.HISTORY, Status.DOCUMENTED, "H5")
))
internal data class Source(val space: String, val instance: String, val accountPartition: String, val route: Route)
internal data class Permissions(val read: Boolean = false, val changes: Boolean = false,
    val deleteNotice: Boolean = false)
internal data class Grant(val source: Source, val scope: ReadScope, val generation: Long,
    val requested: Window, val authorized: Window, val expires: Instant, val permissions: Permissions = Permissions())
internal data class Live(val source: Source, val scope: ReadScope?, val owner: String?, val foreground: Boolean,
    val permission: Boolean, val generation: Long, val now: Instant)
internal sealed interface Decision
internal data object Denied : Decision
internal data class Unsupported(val vendor: Vendor) : Decision
internal data class Confirm(val intersection: Window) : Decision
internal data class Ticket(val grant: Grant)
internal data class Ready(val ticket: Ticket) : Decision
internal fun plan(g: Grant, live: Live, matrix: Matrix): Decision {
    val source = g.source
    if (source != live.source || source.accountPartition.isBlank() || source.space != g.scope.lease.space ||
        source.instance != g.scope.sourceInstance || g.scope.capture != Capture.SYSTEM ||
        !g.permissions.read || !live.foreground || !g.scope.accepts(live.scope, live.permission, live.owner) ||
        g.generation <= 0 || g.generation != live.generation || live.now >= g.expires) return Denied
    val capability = matrix.allowed(source.route, Op.READ, live.now) ?: return Denied
    val from = maxOf(g.requested.from, g.authorized.from, capability.from)
    val until = minOf(g.requested.until, g.authorized.until, capability.until, live.now)
    if (from >= until) return Denied
    val effective = Window(from, until)
    return if (effective == g.requested) Ready(Ticket(g)) else Confirm(effective)
}

internal interface Adapter {
    val vendor: Vendor
    fun open(g: Grant, live: Live, matrix: Matrix): Decision = Unsupported(vendor)
}
internal object Huawei : Adapter { override val vendor = Vendor.HUAWEI }
internal object OppoChina : Adapter { override val vendor = Vendor.OPPO }

internal object Synthetic : Adapter {
    override val vendor = Vendor.FIXTURE
    override fun open(g: Grant, live: Live, matrix: Matrix): Decision = plan(g,live,matrix)
}
