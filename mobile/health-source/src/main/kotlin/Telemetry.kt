package org.healthdesk.source

/** Measurements only. No transport, control points, pairing, or inferred event times. */
internal class Telemetry(val values: List<Reading>, val turns: Int? = null, val eventTicks: Int? = null)

internal fun SportDevice.measurement(input: ByteArray): Telemetry? {
    if (input.size !in 2..6) return null
    val frame = input.copyOf()
    fun byte(i: Int) = frame[i].toInt() and 255
    fun word(i: Int) = byte(i) or (byte(i+1) shl 8)
    val flags = byte(0)
    val values = mutableListOf<Reading>()
    fun add(field: Field, n: Int, unit: String = field.unit): Boolean {
        return values.add(decode(field,n,unit) ?: return false)
    }

    when (this) {
        SportDevice.HRS -> {
            val bpm = when {
                flags==0 && frame.size==2 -> byte(1)
                flags==1 && frame.size==3 -> word(1)
                else -> return null
            }
            if (!add(Field.HEART_RATE,bpm)) return null
        }
        SportDevice.CSC -> {
            if (flags!=2 || frame.size!=5) return null
            return Telemetry(emptyList(),word(1),word(3))
        }
        SportDevice.RSC -> {
            if (flags!=0 || frame.size!=4 || !add(Field.SPEED,word(1),"1/256-m/s") ||
                !add(Field.STEP_RATE,byte(3))) return null
        }
        SportDevice.FTMS_INDOOR_BIKE -> {
            if (!(word(0)==0 && frame.size==4 || word(0)==4 && frame.size==6)) return null
            if (!add(Field.SPEED,word(2),"0.01-km/h") ||
                (frame.size==6 && !add(Field.CADENCE,word(4),"half-rpm"))) return null
        }
        SportDevice.CYCLING_POWER -> {
            if (frame.size!=4 || word(0)!=0 || !add(Field.POWER,word(2).toShort().toInt())) return null
        }
        else -> return null
    }
    return Telemetry(values.frozen())
}
