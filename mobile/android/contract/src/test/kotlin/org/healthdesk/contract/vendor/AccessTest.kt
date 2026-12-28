package org.healthdesk.contract.vendor

import org.healthdesk.contract.*
import org.junit.Assert.*
import org.junit.Test
import java.time.Instant

internal val start = Instant.parse("2026-12-01T00:00:00Z")
internal val end = start.plusSeconds(86400)
internal val window = Window(start, end)
internal val scope = ReadScope(SpaceLease("local", "A", 2, Mode.SELF), Capture.SYSTEM, "one")
internal val route = Route(Vendor.FIXTURE, Region.CN, Path.SYNTHETIC, "1", Metric.WEIGHT)
internal val source = Source("local", "one", "account", route)
internal val grant = Grant(source, scope, 3, window, window, end.plusSeconds(60), Permissions(true,true,true))
internal val live = Live(source, scope, "local", true, true, 3, end)
internal fun proof(r: Route = route, op: Op = Op.READ) =
    Evidence(r, op, Status.SYNTHETIC, "D1", window, end.plusSeconds(45))
internal fun matrix(r: Route = route) = Matrix(listOf(proof(r), proof(r, Op.CHANGES), proof(r, Op.DELETE_NOTICE)))

class AccessTest {
    @Test fun exactEvidenceOnly() {
        assertTrue(plan(grant, live, matrix()) is Ready)
        val row = proof()
        for (rows in listOf(emptyList(), listOf(row,row), listOf(row.copy(op=Op.STORE)),
            listOf(row.copy(status=Status.UNKNOWN)), listOf(row.copy(status=Status.DENIED)),
            listOf(row.copy(ref="")), listOf(row.copy(expires=end)),
            listOf(proof(route.copy(region=Region.GLOBAL))), listOf(proof(route.copy(version="2"))),
            listOf(proof(route.copy(metric=Metric.SLEEP))), listOf(proof(route.copy(path=Path.HC))))) {
            assertEquals(Denied, plan(grant, live, Matrix(rows)))
        }
    }

    @Test fun selfForegroundAndExactGeneration() {
        for (bad in listOf(live.copy(foreground=false), live.copy(permission=false), live.copy(owner="other"),
            live.copy(source=source.copy(accountPartition="other")), live.copy(scope=null), live.copy(generation=4), live.copy(now=grant.expires),
            live.copy(scope=scope.copy(lease=scope.lease.copy(epoch=4))))) {
            assertEquals(Denied, plan(grant, bad, matrix()))
        }
        for (bad in listOf(scope.copy(lease=scope.lease.copy(mode=Mode.DELEGATE)),
            scope.copy(capture=Capture.MANUAL), scope.copy(sourceInstance="two"),
            scope.copy(lease=scope.lease.copy(space="other")))) {
            assertEquals(Denied, plan(grant.copy(scope=bad), live.copy(scope=bad,owner=bad.lease.space), matrix()))
        }
    }

    @Test fun requireExplicitNewRequestForPartialIntersection() {
        val g = grant.copy(authorized=Window(start.plusSeconds(2),end))
        val partial = Window(start.plusSeconds(2),end.minusSeconds(1))
        val m = Matrix(listOf(proof().copy(window=Window(start,partial.until))))
        assertEquals(Confirm(partial), plan(g,live,m))
        assertTrue(plan(g.copy(requested=partial),live,m) is Ready)
        assertEquals(Denied, plan(g.copy(requested=Window(end,end.plusSeconds(1))),live,m))
    }

    @Test fun realRoutesNeverUseFixtureEvenWithFabricatedApproval() {
        for (adapter in listOf(Huawei, OppoChina)) {
            for (path in Path.entries) {
                val r = route.copy(vendor=adapter.vendor,path=path)
                val g = grant.copy(source=source.copy(route=r))
                assertEquals(Unsupported(adapter.vendor),adapter.open(g,live,matrix(r)))
                assertFalse(plan(g,live.copy(source=g.source),matrix(r)) is Ready)
            }
        }
        assertEquals(Status.UNKNOWN, publicEvidence.status(route.copy(vendor=Vendor.OPPO,path=Path.HC),Op.READ))
        assertEquals(Status.DOCUMENTED, publicEvidence.status(ohealth,Op.CONNECT))
        assertEquals(Status.UNKNOWN, publicEvidence.status(ohealth.copy(region=Region.CN),Op.CONNECT))
        assertEquals(Status.UNKNOWN, publicEvidence.status(ohealth,Op.READ))
    }

    @Test fun fixtureAdapterNeverFallsBack() {
        assertTrue(Synthetic.open(grant,live,matrix()) is Ready)
        assertEquals(Denied,Synthetic.open(grant,live,publicEvidence))
        for (r in listOf(route.copy(path=Path.OFFICIAL_FILE), route.copy(vendor=Vendor.HUAWEI),
            route.copy(vendor=Vendor.OPPO), route.copy(metric=Metric.HEART_RATE))) {
            val s = source.copy(route=r)
            assertEquals(Denied,Synthetic.open(grant.copy(source=s),live.copy(source=s),matrix(r)))
        }
    }
}
