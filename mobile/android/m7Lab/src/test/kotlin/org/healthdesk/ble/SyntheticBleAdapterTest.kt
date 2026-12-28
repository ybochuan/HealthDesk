package org.healthdesk.ble

import org.healthdesk.ble.ProcessBleOwner.Handle
import org.healthdesk.contract.Capture
import org.healthdesk.contract.Mode
import org.healthdesk.contract.ReadScope
import org.healthdesk.contract.SpaceLease
import org.junit.Assert.*
import org.junit.Test
import java.time.Instant
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit

class SyntheticBleAdapterTest {
    private val lease = SpaceLease("fixture-a", "A", 1, Mode.SELF)
    private val scope = ReadScope(lease, Capture.SYSTEM, "fixture.scale")
    private val scale = SyntheticPeripheral(Profile.WEIGHT, scope)
    private val replacement = SyntheticPeripheral(Profile.WEIGHT, scope.copy(lease = lease.copy(epoch = 2)))
    private val signals = Signals(scope, lease.space, ble = true, enabled = true, scan = true,
        connect = true, foreground = true, adapterEnabled = true)
    private val proof = ForegroundProof(true, true, true, true)
    private fun state(serial: Long, live: Signals = signals, front: ForegroundProof = proof) =
        AdapterState(BleObservation(serial, live, front), interactive = true, secure = true, locked = false)
    private var clock = 0L
    private val cleanup = mutableListOf<Pair<Handle, CloseStep>>()
    private fun adapter(initial: AdapterState = state(1),
                        port: FixtureConnectionPort = FixtureConnectionPort { h, step -> cleanup += h to step }) =
        SyntheticBleAdapter(listOf(scale, replacement), initial, { clock }, port)

    private fun selected(a: SyntheticBleAdapter, device: SyntheticPeripheral = scale): Handle {
        val h = requireNotNull(a.discoverByUser(device))
        assertTrue(a.selectByUser(h, device))
        return h
    }

    @Test fun cachedOrUnsolicitedBondCannotReplaceTheExplicitPairingTransition() {
        adapter().use { a ->
            val h = selected(a)
            assertFalse(a.event(h, scale, Bond.BONDING))
            assertFalse(a.event(h, scale, Bond.BONDED))
            assertTrue(a.pairByUser(h))
            assertFalse(a.event(h, scale, Bond.BONDED))
            assertFalse(a.bindSelfByUser(h, scope))
            assertTrue(a.event(h, scale, Bond.BONDING))
            assertFalse(a.bindSelfByUser(h, scope))
            assertTrue(a.event(h, scale, Bond.BONDED))
            assertFalse(a.authorizeOnceByUser(h))
            assertTrue(a.bindSelfByUser(h, scope))
            assertTrue(cleanup.isEmpty()) // No connection allocated before a one-shot authorization.
        }
        assertTrue(cleanup.isEmpty())
    }

    @Test fun pairingSignalsCannotOutliveTheAttemptEvenBeforeTheFirstBond() {
        adapter().use { a ->
            val first = selected(a)
            assertTrue(a.pairByUser(first))
            clock = 90_000L
            assertFalse(a.event(first, scale, Bond.BONDING))
            val second = selected(a)
            assertTrue(a.pairByUser(second))
            assertFalse(a.event(first, scale, Bond.BONDING))
            assertFalse(a.event(second, SyntheticPeripheral(Profile.WEIGHT, scope), Bond.BONDING))
            assertFalse(a.event(second, scale, Bond.BONDED))
            a.close()
            assertFalse(a.event(second, scale, Bond.BONDING))
            assertTrue(cleanup.isEmpty())
        }
    }

    @Test fun deviceReadinessAndLifecycleLossRequireANewMemberLease() {
        val lost = listOf(state(2).copy(interactive = false), state(2).copy(secure = false),
            state(2).copy(locked = true), state(2, front = proof.copy(topResumed = false)),
            state(2, front = proof.copy(focusCallback = false)))
        for (snapshot in lost) {
            adapter(snapshot).use { a ->
                assertNull(a.discoverByUser(scale))
                a.publish(state(3))
                assertNull(a.discoverByUser(scale))
            }
            adapter().use { a ->
                val old = selected(a)
                assertTrue(a.pairByUser(old))
                assertTrue(a.publish(snapshot))
                assertFalse(a.event(old, scale, Bond.BONDING))
                assertTrue(a.publish(state(3)))
                assertNull(a.discoverByUser(scale))
                assertTrue(a.publish(state(4, signals.copy(scope = replacement.registration))))
                assertNotNull(a.discoverByUser(replacement))
            }
        }
    }

    @Test fun contradictoryDeviceReadinessAtTheSameSerialRetiresTheAdapter() {
        adapter(state(1).copy(locked = true)).use { a ->
            assertFalse(a.publish(state(1).copy(interactive = false)))
            assertFalse(a.publish(state(2, signals.copy(scope = replacement.registration))))
        }
        adapter().use { a ->
            val h = selected(a)
            assertTrue(a.publish(state(1)))
            assertFalse(a.publish(state(1).copy(locked = true)))
            assertFalse(a.pairByUser(h))
            assertFalse(a.publish(state(2, signals.copy(scope = replacement.registration))))
            assertNull(a.discoverByUser(replacement))
        }
    }

    private val connected = ConnectionChange(status = 0, connected = true)
    private val encrypted = EncryptionChange(Transport.LE, 0, true, Algorithm.AES, 16)
    private val weight = Services(authenticated = true, service = 0x181D, characteristic = 0x2A9D, notify = false)
    private val stamp = Instant.parse("2026-12-27T00:00:00Z")

    private fun connecting(a: SyntheticBleAdapter): Handle {
        val h = selected(a)
        assertTrue(a.pairByUser(h))
        assertTrue(a.event(h, scale, Bond.BONDING))
        assertTrue(a.event(h, scale, Bond.BONDED))
        assertTrue(a.bindSelfByUser(h, scope))
        assertTrue(a.authorizeOnceByUser(h))
        return h
    }

    private fun send(a: SyntheticBleAdapter, h: Handle, bytes: ByteArray = hex("00 b132")) =
        a.receive(h, scale, 0x2A9D, 1, bytes, stamp)

    @Test fun servicesRequireAConnectedLeLinkAndIndependentAuthentication() {
        adapter().use { a ->
            val h = connecting(a)
            assertFalse(a.event(h, scale, encrypted)) // Do not pre-authorize a future link.
            assertFalse(a.event(h, scale, weight))
            assertTrue(a.event(h, scale, connected))
            assertFalse(a.event(h, scale, encrypted.copy(transport = Transport.BR_EDR)))
            assertFalse(a.event(h, scale, weight))
            assertEquals(Delivery.IGNORED, send(a, h))
            assertTrue(a.event(h, scale, encrypted))
            assertFalse(a.event(h, scale, weight.copy(authenticated = false)))
            assertFalse(a.event(h, scale, weight))
            assertEquals(Delivery.IGNORED, send(a, h))

            val fresh = connecting(a)
            assertTrue(a.event(fresh, scale, connected))
            assertTrue(a.event(fresh, scale, encrypted))
            assertTrue(a.event(fresh, scale, weight))
            assertEquals(Delivery.REVIEW, send(a, fresh))
        }
    }

    @Test fun incompleteFailedOrDowngradedLeEncryptionEndsTheSubscription() {
        val bad = listOf(encrypted.copy(transport = null), encrypted.copy(status = null),
            encrypted.copy(status = 5), encrypted.copy(enabled = false), encrypted.copy(enabled = null),
            encrypted.copy(algorithm = null), encrypted.copy(algorithm = Algorithm.E0),
            encrypted.copy(keyBytes = null), encrypted.copy(keyBytes = 15), encrypted.copy(keyBytes = 17))
        adapter().use { a ->
            for (change in bad) {
                val h = subscribed(a)
                assertFalse(a.event(h, scale, change))
                assertFalse(a.event(h, scale, encrypted))
                assertEquals(Delivery.IGNORED, send(a, h))
            }
        }
    }

    private fun subscribed(a: SyntheticBleAdapter): Handle {
        val h = connecting(a)
        assertTrue(a.event(h, scale, connected))
        assertTrue(a.event(h, scale, encrypted))
        assertTrue(a.event(h, scale, weight))
        return h
    }

    @Test fun lostKeyOrBondRequiresFreshPairBindingAndPermissionDespiteRestoredEncryption() {
        for (loss in listOf(KeyMissing, Bond.NONE, Bond.BONDING, Bond.UNKNOWN)) {
            adapter().use { a ->
                val old = subscribed(a)
                assertFalse(a.event(old, scale, loss))
                assertEquals(Delivery.IGNORED, send(a, old))
                assertFalse(a.event(old, scale, Bond.BONDED))
                assertFalse(a.event(old, scale, encrypted))
                val h = selected(a)
                assertTrue(a.pairByUser(h))
                assertFalse(a.event(h, scale, Bond.BONDED)) // Android may still have the cached bond.
                assertFalse(a.event(h, scale, encrypted))
                assertFalse(a.bindSelfByUser(h, scope))
                assertTrue(a.event(h, scale, Bond.BONDING))
                assertTrue(a.event(h, scale, Bond.BONDED))
                assertFalse(a.authorizeOnceByUser(h))
                assertTrue(a.bindSelfByUser(h, scope))
                assertFalse(a.event(h, scale, connected))
                assertTrue(a.authorizeOnceByUser(h))
                assertTrue(a.event(h, scale, connected))
                assertTrue(a.event(h, scale, encrypted))
                assertTrue(a.event(h, scale, weight))
                assertFalse(a.event(old, scale, loss))
                assertFalse(a.event(h, replacement, loss))
                assertFalse(a.event(h, SyntheticPeripheral(Profile.WEIGHT, scope), loss))
                assertTrue(a.event(h, scale, encrypted)) // Repeated success cannot reset subscription.
                assertEquals(Delivery.REVIEW, send(a, h))
            }
        }
    }

    @Test fun failedConnectionOrEncryptionWhileConnectingCannotBeRescuedByALateSuccess() {
        for (failure in listOf(connected.copy(status = 133), connected.copy(connected = false),
                encrypted.copy(enabled = false), KeyMissing)) {
            adapter().use { a ->
                val h = connecting(a)
                assertFalse(a.event(h, scale, failure))
                assertFalse(a.event(h, scale, connected))
                assertFalse(a.event(h, scale, encrypted))
                assertFalse(a.event(h, scale, weight))
                assertEquals(Delivery.IGNORED, send(a, h))
            }
        }
    }

    private fun fullRelease(h: Handle) =
        listOf(h to CloseStep.UNSUBSCRIBE, h to CloseStep.DISCONNECT, h to CloseStep.CLOSE)

    @Test fun oneMeasurementClosesTheClientButOnlyTheLiveGrantCanReviewIt() {
        adapter().use { a ->
            val h = subscribed(a)
            assertEquals(Delivery.REVIEW, send(a, h))
            assertEquals(fullRelease(h), cleanup)
            assertEquals(Delivery.IGNORED, send(a, h, hex("00 b232")))
            assertFalse(a.event(h, scale, connected.copy(connected = false)))
            assertSame(scale, a.preview(h)?.peripheral)
            assertArrayEquals(hex("00 b132"), a.rawCopy(h))
            assertFalse(a.event(h, scale, KeyMissing))
            assertNull(a.preview(h))
            assertNull(a.rawCopy(h))
            a.close()
            assertEquals(fullRelease(h), cleanup)
        }
    }

    @Test fun cleanupMatchesOnlyResourcesHeldAtThePointOfTermination() {
        adapter().use { a ->
            val pairing = selected(a)
            assertTrue(a.pairByUser(pairing))
            assertTrue(a.cancel(pairing))
            assertTrue(cleanup.isEmpty())
            val pending = connecting(a)
            assertTrue(a.cancel(pending))
            assertFalse(a.cancel(pending))
            assertEquals(listOf(pending to CloseStep.DISCONNECT, pending to CloseStep.CLOSE), cleanup)

            val remote = subscribed(a)
            assertFalse(a.event(remote, scale, connected.copy(connected = false)))
            assertEquals(listOf(remote to CloseStep.CLOSE), cleanup.filter { it.first === remote })
            val last = subscribed(a)
            assertFalse(a.event(remote, scale, KeyMissing))
            assertFalse(a.revoke(remote))
            assertEquals(Delivery.IGNORED, send(a, remote))
            assertTrue(cleanup.none { it.first === last })
            a.close()
            a.close()
            assertEquals(fullRelease(last), cleanup.filter { it.first === last })
            assertNull(a.discoverByUser(scale))
        }
    }

    @Test fun ownerRetirementAlwaysDetachesTheOriginalSubscriptionExactlyOnce() {
        val endings = listOf<(SyntheticBleAdapter, Handle) -> Unit>(
            { a, h -> a.revoke(h) },
            { a, h -> a.event(h, scale, KeyMissing) },
            { a, h -> a.event(h, scale, Bond.NONE) },
            { a, h -> a.event(h, scale, encrypted.copy(status = 5)) },
            { a, h -> assertEquals(Delivery.INVALID, send(a, h, byteArrayOf())) },
            { a, _ -> a.publish(state(2, signals.copy(connect = false))) },
            { a, _ -> a.publish(state(2, signals.copy(enabled = false))) },
            { a, _ -> a.publish(state(2).copy(locked = true)) },
            { a, _ -> a.publish(state(3)) },
            { a, h ->
                clock = 90_000L
                assertNull(a.preview(h))
            }
        )
        for (end in endings) {
            clock = 0
            cleanup.clear()
            adapter().use { a ->
                val h = subscribed(a)
                end(a, h)
                assertEquals(fullRelease(h), cleanup)
                assertEquals(Delivery.IGNORED, send(a, h))
                assertFalse(a.revoke(h))
                assertNull(a.rawCopy(h))
                a.close()
                assertEquals(fullRelease(h), cleanup)
            }
        }
    }

    @Test fun aFailedStepStillAttemptsCloseAndForbidsReviewOrReuse() {
        for (failure in CloseStep.entries) {
            cleanup.clear()
            adapter { h, step ->
                cleanup += h to step
                if (step == failure) throw SecurityException()
            }.use { a ->
                val h = subscribed(a)
                assertEquals(Delivery.IGNORED, send(a, h))
                assertNull(a.preview(h))
                assertNull(a.rawCopy(h))
                assertNull(a.discoverByUser(scale))
                assertFalse(a.publish(state(2)))
                a.close()
                assertEquals(CleanupState.FAILED, a.cleanupState)
                assertEquals(fullRelease(h), cleanup)
            }
        }
    }

    @Test fun revocationCanWinDuringCloseWithoutWaitingForThePortOrPublishingAResult() {
        val closing = CountDownLatch(1)
        val resume = CountDownLatch(1)
        val workers = Executors.newFixedThreadPool(2)
        try {
            adapter { h, step ->
                cleanup += h to step
                if (step == CloseStep.CLOSE) {
                    closing.countDown()
                    check(resume.await(5, TimeUnit.SECONDS))
                }
            }.use { a ->
                val h = subscribed(a)
                val result = workers.submit<Delivery> { send(a, h) }
                try {
                    assertTrue(closing.await(3, TimeUnit.SECONDS))
                    workers.submit {
                        assertEquals(CleanupState.PENDING, a.cleanupState)
                        assertNull(a.preview(h))
                        assertNull(a.rawCopy(h))
                        assertTrue(a.revoke(h))
                        assertEquals(Delivery.IGNORED, send(a, h))
                        assertNull(a.discoverByUser(scale))
                    }.get(3, TimeUnit.SECONDS)
                } finally {
                    resume.countDown()
                }
                assertEquals(Delivery.IGNORED, result.get(3, TimeUnit.SECONDS))
                assertEquals(CleanupState.IDLE, a.cleanupState)
                assertEquals(fullRelease(h), cleanup)
                assertNull(a.rawCopy(h))
                assertNotNull(a.discoverByUser(scale))
            }
        } finally {
            resume.countDown()
            workers.shutdownNow()
        }
    }

    @Test fun initiallyUnpairedIsDistinctFromLosingTheBondDuringPairing() {
        adapter().use { a ->
            val h = selected(a)
            assertFalse(a.event(h, scale, Bond.NONE))
            assertFalse(a.bindSelfByUser(h, scope))
            assertTrue(a.pairByUser(h))
            assertTrue(a.event(h, scale, Bond.BONDING))
            assertFalse(a.event(h, scale, Bond.NONE))
            assertFalse(a.event(h, scale, Bond.BONDED))
            assertFalse(a.bindSelfByUser(h, scope))
            assertTrue(cleanup.isEmpty())
            assertNotNull(a.discoverByUser(scale))
        }
    }

    @Test fun failedStatusDoesNotProveThatTheClientAlreadyDisconnected() {
        adapter().use { a ->
            val h = subscribed(a)
            assertFalse(a.event(h, scale, connected.copy(status = 133)))
            assertEquals(fullRelease(h), cleanup)
            assertEquals(Delivery.IGNORED, send(a, h))
        }
    }

    @Test fun securityLossDuringTeardownStillSuppressesTheOneShotReview() {
        lateinit var a: SyntheticBleAdapter
        a = adapter { h, step ->
            cleanup += h to step
            if (step == CloseStep.UNSUBSCRIBE) a.event(h, scale, encrypted.copy(enabled = false))
        }
        a.use {
            val h = subscribed(a)
            assertEquals(Delivery.IGNORED, send(a, h))
            assertNull(a.preview(h))
            assertNull(a.rawCopy(h))
            assertEquals(fullRelease(h), cleanup)
        }
    }

    @Test fun cleanupFailureAtPermissionWithdrawalIsVisibleOnTheSameCall() {
        adapter { h, step ->
            cleanup += h to step
            if (step == CloseStep.CLOSE) throw SecurityException()
        }.use { a ->
            val h = subscribed(a)
            assertFalse(a.publish(state(2, signals.copy(connect = false))))
            assertEquals(CleanupState.FAILED, a.cleanupState)
            assertEquals(fullRelease(h), cleanup)
            assertNull(a.preview(h))
            assertFalse(a.publish(state(3)))
            assertNull(a.discoverByUser(scale))
        }
    }
}
