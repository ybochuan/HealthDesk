package org.healthdesk.ble

import org.healthdesk.ble.Profile.*
import org.junit.Assert.*
import org.junit.Test
import java.time.LocalDateTime

internal fun hex(value: String) = value.replace(" ", "").chunked(2).map { it.toInt(16).toByte() }.toByteArray()
private const val date = "e807 02 1d 17 3b 3a"
private fun decode(profile: Profile, frame: String) = SigDecoder.decode(profile, hex(frame))

class SigMeasurementTest {
    @Test fun metricAndImperialScale() {
        val a = decode(WEIGHT, "0e b132 $date 03 ea00 d606") as Measurement.Weight
        assertEquals("64.885", a.value.toPlainString())
        assertEquals("kg", a.unit)
        assertEquals(3, a.user)
        assertEquals("23.4", a.bmi.toString())
        assertEquals("1.750", a.height.toString())
        assertEquals("m", a.heightUnit)
        assertEquals(LocalDateTime.of(2024, 2, 29, 23, 59, 58), a.localTime)
        val b = decode(WEIGHT, "09 983a e600 9902") as Measurement.Weight
        assertEquals("150.00", b.value.toPlainString())
        assertEquals("lb", b.unit)
        assertEquals("66.5", b.height.toString())
        assertEquals("in", b.heightUnit)
        assertNull(b.user)
        assertNull(b.localTime)
    }

    @Test fun bloodPressureDecimalStatusAndMissingOptional() {
        val a = decode(PRESSURE, "1f a0f0 64f0 ff07 $date ff07 04 2100") as Measurement.Pressure
        assertEquals("16.0", a.systolic.toPlainString())
        assertEquals("10.0", a.diastolic.toPlainString())
        assertEquals("kPa", a.unit)
        assertNull(a.mean)
        assertNull(a.pulse)
        assertEquals(4, a.user)
        assertEquals(33, a.status)
        val b = decode(PRESSURE, "04 0c10 5000 5a00 4800") as Measurement.Pressure
        assertEquals("120", b.systolic.toPlainString())
        assertEquals("mmHg", b.unit)
        assertEquals("90", b.mean.toString())
        assertEquals("72", b.pulse.toString())
    }

    @Test fun heartContactEnergyAndOldestRrFirst() {
        val a = decode(HEART, "1f 0101 ffff 0004 0003") as Measurement.Heart
        assertEquals(257, a.bpm)
        assertEquals(true, a.contact)
        assertEquals(65535, a.energyRaw)
        assertEquals(listOf(1024, 768), a.rrTicks1024)
        assertEquals(false, (decode(HEART, "04 3c") as Measurement.Heart).contact)
        assertNull((decode(HEART, "00 3d") as Measurement.Heart).contact)
        assertNull(a.localTime)
    }

    @Test fun signedTemperatureAndSite() {
        val a = decode(TEMPERATURE, "07 da0300ff $date 06") as Measurement.Temperature
        assertEquals("98.6", a.value.toPlainString())
        assertEquals("°F", a.unit)
        assertEquals(6, a.site)
        val b = decode(TEMPERATURE, "00 f4ffffff") as Measurement.Temperature
        assertEquals("-1.2", b.value.toPlainString())
        assertEquals("°C", b.unit)
        assertNull(b.site)
    }

    @Test fun specialValuesNeverTurnIntoZero() {
        for (special in 0x07fe..0x0802) {
            val frame = hex("00 7800 5000 5a00")
            frame[1] = special.toByte()
            frame[2] = (special shr 8).toByte()
            assertNull(SigDecoder.decode(PRESSURE, frame))
        }
        for (special in 0x007ffffe..0x00800002) {
            val frame = ByteArray(5) { if (it == 0) 0 else (special shr (8 * (it - 1))).toByte() }
            assertNull(SigDecoder.decode(TEMPERATURE, frame))
        }
        assertNull(decode(WEIGHT, "00 ffff"))
        assertNull(decode(WEIGHT, "00 0000"))
        assertNull(decode(HEART, "00 00"))
        assertNull(decode(HEART, "10 42 0000"))
        assertNull(decode(PRESSURE, "00 7800 ffff 5000"))
    }

    @Test fun badTimeAndReservedValues() {
        for (wrong in listOf("e707021d173b3a", "0000021d173b3a", "e807001d173b3a",
            "e8070200173b3a", "e807021d183b3a", "e807021d173c3a", "e807021d173b3c"))
            assertNull(decode(WEIGHT, "02 b132 $wrong"))
        assertNull(decode(WEIGHT, "10 b132"))
        assertNull(decode(TEMPERATURE, "08 710100ff"))
        assertNull(decode(TEMPERATURE, "04 710100ff 0a"))
        assertNull(decode(HEART, "20 3c"))
        assertNull(decode(PRESSURE, "20 7800 5000 5a00"))
        for (status in listOf("1800", "4000", "0080"))
            assertNull(decode(PRESSURE, "10 7800 5000 5a00 $status"))
    }

    @Test fun allOptionalLayoutsAndEveryTruncation() {
        fun check(profile: Profile, flags: Int, payload: String) {
            val frame = byteArrayOf(flags.toByte()) + hex(payload)
            assertNotNull(SigDecoder.decode(profile, frame))
            for (length in frame.indices) assertNull(SigDecoder.decode(profile, frame.copyOf(length)))
            assertNull(SigDecoder.decode(profile, frame + byteArrayOf(0)))
            assertNull(SigDecoder.decode(profile, ByteArray(513)))
        }
        for (f in 0..31) {
            fun opt(mask: Int, text: String) = if (f and mask != 0) text else ""
            if (f < 16) check(WEIGHT, f, "b132" + opt(2, date) + opt(4, "01") + opt(8, "ea00d606"))
            if (f < 8) check(TEMPERATURE, f, "710100ff" + opt(2, date) + opt(4, "06"))
            check(PRESSURE, f, "780050005a00" + opt(2, date) + opt(4, "4800") + opt(8, "01") + opt(16, "0000"))
            check(HEART, f, "3c" + opt(1, "00") + opt(8, "1000") + opt(16, "0004"))
        }
    }
}
