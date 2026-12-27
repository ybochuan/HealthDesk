package org.healthdesk.preview

import android.os.Build
import android.os.SystemClock
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import java.security.SecureRandom
import java.time.ZoneId
import org.junit.Assert.*
import org.junit.Assume.assumeTrue
import org.junit.Test

/** Explicit companion to p0/hc05e/check.py only, never a default permission request. */
class HcEmulatorTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val owner = HcOwner(newId(), Slot.A, 1)
    private val key = ByteArray(32).also(SecureRandom()::nextBytes)
    private val path = context.noBackupFilesDir.resolve("hc05e-" + owner.space)
    private var active = true
    private val lease = object : MemberGate.ExperimentLease() {
        override fun live() = active
        override fun <T> commit(work: () -> T): T {
            check(active)
            return work()
        }
    }
    private fun open(create: Boolean) =
        MemberStore.attach(context, path.path, Slot.A, owner.space, key.copyOf(), create)

    private fun verifyEvidence() {
        net.zetetic.database.sqlcipher.SQLiteDatabase.openDatabase(
            path.path, key.copyOf(), null, 0, null
        ).use { db ->
            fun count(query: String): Int = db.rawQuery(query, null).use {
                check(it.moveToFirst())
                it.getInt(0)
            }
            assertEquals(3, count("SELECT count(DISTINCT source) FROM hc_cursor WHERE page IS NULL"))
            assertEquals(1, count("SELECT count(*) FROM hc_head WHERE revision=2 AND deleted=0 " +
                "AND origin='org.healthdesk.synthetic.hc05e' AND raw LIKE '%63001%'"))
            assertEquals(1, count("SELECT count(*) FROM hc_event WHERE revision=1 " +
                "AND raw LIKE '%62001%' AND raw LIKE '%Emulator05e%'"))
            assertEquals(1, count("SELECT count(*) FROM hc_head WHERE deleted=1"))
            assertEquals(1, count("SELECT count(*) FROM hc_sleep_range WHERE elapsed_ms=28800000"))
            assertEquals(2, count("SELECT count(*) FROM hc_step_segment WHERE deleted=0"))
            val amounts = db.rawQuery("SELECT raw FROM hc_event WHERE state='source-incomplete'", null).use {
                buildList { while (it.moveToNext()) add(org.json.JSONArray(it.getString(0)).getLong(7)) }
            }
            assertEquals(listOf(0L, 1234L), amounts.sorted())
            assertEquals(0, count("SELECT count(*) FROM weight_record"))
            assertEquals(0, count("SELECT count(*) FROM weight_outbox"))
        }
    }

    private fun awaitWriter(mode: String) {
        val done = context.cacheDir.resolve("hc05e-$mode-done")
        check(!done.exists())
        check(context.cacheDir.resolve("hc05e-$mode-ready").createNewFile())
        val deadline = SystemClock.elapsedRealtime() + 60000
        while (!done.exists() && SystemClock.elapsedRealtime() < deadline) Thread.sleep(200)
        check(done.delete())
    }

    @Test fun platformRoundTrip() {
        val mode = InstrumentationRegistry.getArguments().getString("synthetic05e")
        assumeTrue(mode in listOf("denied", "all", "fresh", "seeded", "revoked"))
        check(Build.VERSION.SDK_INT == 36 && Build.HARDWARE == "ranchu" &&
            Build.SUPPORTED_ABIS.first() == "x86_64" && Build.MODEL == "sdk_gphone64_x86_64")
        check(context.packageName == "org.healthdesk.preview.m5hc")
        System.loadLibrary("sqlcipher")
        val zone = ZoneId.of("Etc/UTC")
        ActivityScenario.launch(MainActivity::class.java).use {
            HcPlatform(context, owner) { active }.use { api ->
                val access = api.inspect().types
                if (mode == "denied" || mode == "revoked") {
                    open(true).use { member ->
                        for (kind in HcKind.entries) {
                            if (mode == "revoked" && kind != HcKind.WEIGHT) {
                                assertEquals(HcAccess.READY, access[kind])
                                continue
                            }
                            assertTrue(access[kind] in setOf(HcAccess.NEEDS_PERMISSION, HcAccess.DENIED, HcAccess.REVOKED))
                            assertTrue(runCatching { api.read(member, lease, kind, zone) }.isFailure)
                        }
                    }
                    return
                }
                for (kind in HcKind.entries) assertEquals(HcAccess.READY, access[kind])
                if (mode == "all" || mode == "fresh") {
                    open(true).use { member ->
                        for (kind in HcKind.entries) {
                            val empty = api.read(member, lease, kind, zone)
                            assertEquals(0, empty.active + empty.review + empty.deleted)
                        }
                    }
                    awaitWriter("initial")
                }
                open(mode == "seeded").use { member ->
                    var reached = false
                    val failed = runCatching {
                        api.read(member, lease, HcKind.WEIGHT, zone, true) {
                            reached = true
                            error("interrupt")
                        }
                    }
                    assertTrue(reached && failed.isFailure)
                    val weights = api.read(member, lease, HcKind.WEIGHT, zone, true)
                    assertEquals(105, weights.active)
                    assertTrue(weights.pages >= 3)
                    assertEquals(0, weights.review + weights.deleted)
                    val sleep = api.read(member, lease, HcKind.SLEEP, zone, true)
                    assertEquals(1, sleep.active)
                    val steps = api.read(member, lease, HcKind.STEPS, zone, true)
                    assertEquals(0, steps.active)
                    assertEquals(5, steps.stepNoRecord)
                    if (mode == "fresh") {
                        assertEquals(2, steps.stepAggregateGaps)
                        assertEquals(0, steps.review)
                        return
                    }
                    assertEquals(0, steps.stepAggregateGaps)
                    assertEquals(2, steps.review)
                    assertEquals(2, steps.stepIncompleteSources)
                    assertEquals(105, api.read(member, lease, HcKind.WEIGHT, zone).active)
                }
                // Stop inside page two. The first page checkpoint must survive reopening.
                open(false).use { member ->
                    var pages = 0
                    assertTrue(runCatching {
                        api.read(member, lease, HcKind.WEIGHT, zone, true) {
                            if (++pages == 2) error("second-page")
                        }
                    }.isFailure)
                    assertEquals(2, pages)
                }
                open(false).use { member ->
                    val resume = api.read(member, lease, HcKind.WEIGHT, zone)
                    assertEquals(105, resume.active)
                    assertEquals(2, resume.pages)
                    assertFalse(resume.rebuilt)
                }
                awaitWriter("delta")
                open(false).use { member ->
                    val delta = api.read(member, lease, HcKind.WEIGHT, zone)
                    assertFalse(delta.rebuilt)
                    assertEquals(104, delta.active)
                    assertEquals(1, delta.deleted)
                    assertEquals(0, delta.review)
                    assertEquals(1, api.read(member, lease, HcKind.SLEEP, zone).active)
                    assertEquals(104, api.read(member, lease, HcKind.WEIGHT, zone).active)
                    active = false
                    assertTrue(runCatching { api.read(member, lease, HcKind.WEIGHT, zone) }.isFailure)
                }
                verifyEvidence()
            }
        }
    }
}
