package org.healthdesk.ble

import java.math.BigDecimal
import java.time.DateTimeException
import java.time.LocalDateTime

/** Final characteristic values only. No arbitrary GATT operation, no interim measurements. */
internal enum class Profile(val service: Int, val characteristic: Int, val version: String, val notify: Boolean = false) {
    WEIGHT(0x181D, 0x2A9D, "WSS 1.0.1"),
    PRESSURE(0x1810, 0x2A35, "BLS 1.1.1"),
    HEART(0x180D, 0x2A37, "HRS 1.0", true),
    TEMPERATURE(0x1809, 0x2A1C, "HTS 1.0")
}

// Wire projections for local review, never business records. No generated toString with readings.
internal sealed class Measurement(val flags: Int, val localTime: LocalDateTime?, val user: Int?) {
    class Weight(flags: Int, time: LocalDateTime?, user: Int?, val value: BigDecimal,
                 val bmi: BigDecimal?, val height: BigDecimal?) : Measurement(flags, time, user) {
        val unit = if (flags and 1 == 0) "kg" else "lb"
        val heightUnit = if (flags and 1 == 0) "m" else "in"
    }
    class Pressure(flags: Int, time: LocalDateTime?, user: Int?, val systolic: BigDecimal,
                   val diastolic: BigDecimal, val mean: BigDecimal?, val pulse: BigDecimal?,
                   val status: Int?) : Measurement(flags, time, user) {
        val unit = if (flags and 1 == 0) "mmHg" else "kPa"
    }
    class Heart(flags: Int, val bpm: Int, val energyRaw: Int?, val rrTicks1024: List<Int>) :
        Measurement(flags, null, null) {
        val contact = if (flags and 4 == 0) null else flags and 2 != 0
    }
    class Temperature(flags: Int, time: LocalDateTime?, val value: BigDecimal, val site: Int?) :
        Measurement(flags, time, null) {
        val unit = if (flags and 1 == 0) "°C" else "°F"
    }
}

/** GATT Specification Supplement 2026-12-18, §§3.34, 3.80, 3.126, 3.239, 3.276.
 * Reject unsupported flag combinations for these frozen synthetic profiles. */
internal class SigDecoder private constructor(private val bytes: ByteArray) {
    private var pos = 0
    private fun u8(): Int {
        require(pos < bytes.size)
        return bytes[pos++].toInt() and 255
    }
    private fun u16() = u8() or (u8() shl 8)
    private fun timestamp(flags: Int): LocalDateTime? {
        if (flags and 2 == 0) return null
        val year = u16()
        require(year in 1582..9999)
        return LocalDateTime.of(year, u8(), u8(), u8(), u8(), u8())
    }

    // IEEE 11073 decimal floats. The five special encodings have exponent zero.
    private fun sfloat(): BigDecimal? {
        val raw = u16()
        if (raw == 0x07ff) return null
        require(raw !in 0x07fe..0x0802)
        val mantissa = (raw shl 20) shr 20
        val exponent = (raw shl 16) shr 28
        require(mantissa > 0)
        return BigDecimal.valueOf(mantissa.toLong(), -exponent)
    }
    private fun medfloat32(): BigDecimal {
        val raw = u16() or (u16() shl 16)
        require(raw !in 0x007ffffe..0x00800002)
        return BigDecimal.valueOf(((raw shl 8) shr 8).toLong(), -(raw shr 24))
    }

    private fun read(profile: Profile): Measurement {
        val flags = u8()
        val metric = flags and 1 == 0
        return when (profile) {
            Profile.WEIGHT -> {
                require(flags < 16)
                val count = u16()
                require(count in 1..65534)
                val value = if (metric) BigDecimal.valueOf(5L * count, 3) else BigDecimal.valueOf(count.toLong(), 2)
                val time = timestamp(flags)
                val user = if (flags and 4 != 0) u8() else null
                val extras = flags and 8 != 0
                val bmi = if (extras) BigDecimal.valueOf(u16().toLong(), 1) else null
                val height = if (extras) BigDecimal.valueOf(u16().toLong(), if (metric) 3 else 1) else null
                Measurement.Weight(flags, time, user, value, bmi, height)
            }
            Profile.PRESSURE -> {
                require(flags < 32)
                val sys = requireNotNull(sfloat())
                val dia = requireNotNull(sfloat())
                val mean = sfloat()
                val time = timestamp(flags)
                val pulse = if (flags and 4 != 0) sfloat() else null
                val user = if (flags and 8 != 0) u8() else null
                val status = if (flags and 16 != 0) u16().also { require(it < 64 && it and 24 != 24) } else null
                Measurement.Pressure(flags, time, user, sys, dia, mean, pulse, status)
            }
            Profile.HEART -> {
                require(flags < 32)
                val bpm = if (metric) u8() else u16()
                require(bpm > 0)
                val energy = if (flags and 8 != 0) u16() else null
                val rr = buildList {
                    if (flags and 16 != 0) do { add(u16().also { require(it > 0) }) } while (pos < bytes.size)
                }
                Measurement.Heart(flags, bpm, energy, rr)
            }
            Profile.TEMPERATURE -> {
                require(flags < 8)
                val value = medfloat32()
                val time = timestamp(flags)
                val site = if (flags and 4 != 0) u8().also { require(it in 1..9) } else null
                Measurement.Temperature(flags, time, value, site)
            }
        }
    }

    companion object {
        fun decode(profile: Profile, bytes: ByteArray): Measurement? {
            if (bytes.size !in 2..512) return null
            val reader = SigDecoder(bytes)
            return try {
                reader.read(profile).takeIf { reader.pos == bytes.size }
            } catch (_: IllegalArgumentException) {
                null
            } catch (_: DateTimeException) {
                null
            }
        }
    }
}
