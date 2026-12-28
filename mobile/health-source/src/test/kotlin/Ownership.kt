package org.healthdesk.source

internal val fixtureOwner = Owner.synthetic { CommitOutcome.COMMITTED }

internal fun ownership(base: Permit, row: Change) {
    val source = base.source.copy(transport = Transport.API)
    val permit = base.copy(source = source)
    val registry = Registry.legacyFixture(listOf(source to base.rights))
    val disabled = Reader(registry, permit) { permit }
    check(disabled.api { _, _ -> error("default route") } == Status.UNAVAILABLE)
    check(disabled.snapshot().phase == Phase.UNAVAILABLE)
    val transactions = mutableListOf<Commit>()
    var fail = false
    var live: Permit? = permit
    val owner = Owner.synthetic { batch ->
        check(batch.binding == permit)
        if (fail) CommitOutcome.NOT_COMMITTED else { transactions.add(batch); CommitOutcome.COMMITTED }
    }
    val r = Reader(registry, permit, owner) { live }
    check(r.api { _, _ -> Page(listOf(row), "c1") } == Status.STAGED)
    check(transactions.single().checkpoint == "c1")
    check(r.api { _, _ -> Page(emptyList(), "c1") } == Status.UNCHANGED)
    check(r.api { _, _ -> Page(listOf(row.copy(id = "r2")), continuation = "page") } == Status.STAGED)
    check(transactions.size == 1)
    val deleted = row.copy(version = 2, body = Delete)
    fail = true
    check(r.api { _, _ -> Page(listOf(deleted), "c2") } == Status.RETRY)
    check(r.snapshot().stale && r.snapshot().lastComplete!!.single().original == row)
    check(transactions.size == 1)
    fail = false
    check(r.api { c, p ->
        check(c == "c1" && p == "page")
        Page(listOf(deleted), "c2")
    } == Status.STAGED)
    check(transactions.size == 2)
    val written = transactions.last()
    check(written.previous == "c1" && written.checkpoint == "c2" && written.rows.contains(deleted))
    check(r.view()!!.single().original.id == "r2")
    val peer = Reader(Registry.legacyFixture(listOf(base.source to base.rights)), base, fixtureOwner) { base }
    check(peer.sdk { Page(listOf(row), "ok") } == Status.STAGED)
    check(select(listOf(peer, r), source) == null)
    check(r.api { _, _ ->
        val worker = Thread { owner.fence { live = null } }
        worker.start()
        worker.join(3000)
        check(!worker.isAlive)
        Page(listOf(row.copy(id = "late")), "c3")
    } == Status.DENIED)
    check(r.snapshot().lastComplete == null && transactions.size == 2)
    live = permit
    check(r.view() == null)
    val after = Owner.synthetic { live = null; CommitOutcome.COMMITTED }
    val retired = Reader(registry, permit, after) { live }
    check(retired.api { _, _ -> Page(listOf(row), "end") } == Status.DENIED)
    check(retired.snapshot().phase == Phase.REVOKED)
    println("PASS U05c default off, atomic batch/retry, cross-owner, revoke during read and after commit")
}
