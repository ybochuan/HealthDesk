package org.healthdesk.care

import java.io.*
import java.time.Instant
import java.time.LocalDate

/** The acceptance day is local date-only. Never derive a period date from the audit instant. */
data class CycleEvent(val edit:CycleEdit,val source:CareSource,val accepted:LocalDate,val saved:Instant) {
    fun encode():ByteArray {
        val bytes=ByteArrayOutputStream()
        DataOutputStream(bytes).use { out ->
            out.writeInt(1)
            out.writeUTF(source.name)
            out.writeUTF(accepted.toString())
            out.writeLong(saved.toEpochMilli())
            with(edit) {
                out.writeUTF(space);out.writeUTF(record);out.writeUTF(operation)
                out.writeInt(expected);out.writeUTF(parent.orEmpty())
                out.writeUTF(action.name);out.writeUTF(reason)
                out.writeBoolean(period!=null)
                period?.let {
                    out.writeUTF(it.start);out.writeUTF(it.end.orEmpty());out.writeBoolean(it.confirmed)
                    out.writeUTF(it.gap.name);out.writeUTF(it.notes);out.writeUTF(it.summary)
                }
            }
        }
        return bytes.toByteArray().also { careRequire(it.size<=MAX_BYTES,"storage.failed") }
    }

    companion object {
        const val MAX_BYTES=16384
        fun decode(bytes:ByteArray):CycleEvent {
            try {
                require(bytes.size in 1..MAX_BYTES)
                val input=DataInputStream(ByteArrayInputStream(bytes))
                return with(input) {
                    require(readInt()==1)
                    val source=CareSource.valueOf(readUTF())
                    val day=LocalDate.parse(readUTF())
                    val instant=Instant.ofEpochMilli(readLong())
                    require(careInstant(instant))
                    val space=readUTF();val record=readUTF();val operation=readUTF()
                    val expected=readInt();val parent=readUTF().ifEmpty { null }
                    val action=CycleAction.valueOf(readUTF());val reason=readUTF()
                    val period=if(readBoolean()) CyclePeriod(readUTF(),readUTF().ifEmpty { null },
                        readBoolean(),CycleGap.valueOf(readUTF()),readUTF(),readUTF()) else null
                    val edit=CycleEdit(space,record,operation,expected,parent,action,period,reason)
                    CycleEvent(edit,source,day,instant).also { require(it.encode().contentEquals(bytes)) }
                }
            } catch(_:Exception) { throw CareRejection("storage.failed") }
        }
    }
}
