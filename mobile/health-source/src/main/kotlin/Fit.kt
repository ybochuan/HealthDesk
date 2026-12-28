package org.healthdesk.source

import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.time.Duration
import java.time.Instant

// FIT protocol 1.0/2.0, profiles 21.00/21.60. Deliberately closed subset of activity messages.
private const val U16 = 0x84
private const val U32 = 0x86
private const val S32 = 0x85
private val layouts = mapOf(
    0 to mapOf(0 to 0, 1 to U16, 2 to U16, 3 to 0x8c, 4 to U32),
    49 to mapOf(0 to U16, 1 to 2), // file_creator software/hardware versions only
    20 to mapOf(253 to U32, 0 to S32, 1 to S32, 3 to 2, 4 to 2, 7 to U16),
    19 to mapOf(253 to U32, 2 to U32, 7 to U32, 8 to U32),
    18 to mapOf(253 to U32, 2 to U32, 5 to 0, 7 to U32, 8 to U32, 9 to U32, 26 to U16),
    34 to mapOf(253 to U32, 1 to U16, 0 to U32)
)
private data class Definition(val global: Int, val order: ByteOrder, val fields: Map<Int,Int>, val size: Int)

private fun crc16(bytes: ByteArray, limit: Int): Int {
    var crc = 0
    for (i in 0 until limit) {
        crc = crc xor (bytes[i].toInt() and 255)
        repeat(8) { crc = (crc ushr 1) xor (if ((crc and 1) == 0) 0 else 0xa001) }
    }
    return crc
}

private fun ByteBuffer.u8() = get().toInt() and 255
private fun ByteBuffer.u16() = short.toInt() and 65535
private fun ByteBuffer.u32() = int.toLong() and 0xffffffffL

private fun ByteBuffer.definition(): Definition {
    require(remaining() >= 5 && u8() == 0)
    order(if (u8().also { require(it <= 1) } == 0) ByteOrder.LITTLE_ENDIAN else ByteOrder.BIG_ENDIAN)
    val global = u16()
    val layout = requireNotNull(layouts[global])
    val count = u8()
    require(count in 1..layout.size && remaining() >= count*3)
    val fields = linkedMapOf<Int,Int>()
    var size = 0
    repeat(count) {
        val id = u8()
        val width = u8()
        val type = u8()
        require(layout[id] == type && fields.put(id,type) == null)
        require(width == when (type) { 0,2 -> 1; U16 -> 2; else -> 4 })
        size += width
    }
    return Definition(global,order(),fields,size)
}

private fun ByteBuffer.values(d: Definition): Map<Int,Long?> {
    require(remaining() >= d.size)
    order(d.order)
    return d.fields.mapValues { (_,type) ->
        when (type) {
            0,2 -> u8().toLong().takeUnless { it == 255L }
            U16 -> u16().toLong().takeUnless { it == 65535L }
            U32 -> u32().takeUnless { it == 0xffffffffL }
            // Skip position and serial bytes entirely.
            else -> { position(position()+4); null }
        }
    }
}

private fun Map<Int,Long?>.required(id: Int) = requireNotNull(this[id])
private fun Map<Int,Long?>.time(id: Int) =
    Instant.ofEpochSecond(631065600L + required(id).also { require(it >= 0x10000000) })

private fun Map<Int,Long?>.interval(): Interval {
    val span = Interval(time(2),time(253))
    require(span.start < span.end && span.duration.toMillis() == required(7) && required(8) <= required(7))
    return span
}

internal fun decodeFit(bytes: ByteArray): ExerciseSession {
    require(bytes.size in 15..4_194_304)
    val b = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
    val header = b.u8()
    require(header in listOf(12,14) && b.u8() in listOf(0x10,0x20) && b.u16() in listOf(2100,2160))
    require(b.u32() == (bytes.size-header-2).toLong() && b.int == 0x5449462e)
    if (header == 14) {
        val declared = b.u16()
        require(declared == 0 || declared == crc16(bytes,12))
    }
    require(b.getShort(bytes.size-2).toInt() and 65535 == crc16(bytes,bytes.size-2))
    b.limit(bytes.size-2)
    val definitions = arrayOfNulls<Definition>(16)
    val samples = mutableListOf<Observation>()
    val laps = mutableListOf<Interval>()
    val timers = mutableListOf<Duration>()
    var lapTimer = 0L
    var session: ExerciseSession? = null
    var identified = false
    var complete = false
    var messages = 0
    var last: Instant? = null
    while (b.hasRemaining()) {
        require(!complete && ++messages <= 10000)
        val tag = b.u8()
        require(tag and 0xb0 == 0)
        val local = tag and 15
        if (tag and 64 != 0) {
            definitions[local] = b.definition()
            continue
        }
        val d = requireNotNull(definitions[local])
        require((d.global == 0) == !identified && (d.global == 34) == (session != null))
        val v = b.values(d)
        when (d.global) {
            0 -> {
                require(v.required(0) == 4L)
                v.time(4)
                identified = true
            }
            49 -> Unit
            20 -> {
                val at = v.time(253)
                require(last?.let { it < at } != false && laps.lastOrNull()?.let { at >= it.end } != false)
                last = at
                val before = samples.size
                fun add(id: Int, field: Field) {
                    if (id !in v) return
                    require(samples.size < 4096)
                    samples.add(Observation(at,Reading(field,v[id]?.toString(),field.unit)))
                }
                add(3,Field.HEART_RATE)
                add(4,Field.CADENCE)
                add(7,Field.POWER)
                require(samples.size > before)
            }
            19 -> {
                require(laps.size < 256)
                val lap = v.interval()
                require(laps.lastOrNull()?.end?.let { it == lap.start } != false)
                require(last?.let { it <= lap.end } != false)
                laps.add(lap)
                timers.add(Duration.ofMillis(v.required(8)))
                lapTimer += v.required(8)
            }
            18 -> {
                val span = v.interval()
                require(v.required(5) == 2L && laps.isNotEmpty() && v.required(26) == laps.size.toLong() &&
                    laps.first().start == span.start && laps.last().end == span.end && v.required(8) == lapTimer)
                val distance = v[9]?.let { Reading(Field.DISTANCE,it.toString(),"cm",Statistic.CUMULATIVE) }
                session = ExerciseSession(Sport.CYCLING,span,"UTC","Z","Z",distance,laps=laps,
                    samples=samples,timer=Duration.ofMillis(lapTimer),lapTimers=timers)
            }
            34 -> {
                require(v.required(1) == 1L && v.time(253) == requireNotNull(session).window.end && v.required(0) == lapTimer)
                complete = true
            }
        }
    }
    require(complete)
    return requireNotNull(session)
}
