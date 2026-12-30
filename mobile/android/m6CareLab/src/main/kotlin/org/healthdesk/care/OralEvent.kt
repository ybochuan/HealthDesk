package org.healthdesk.care

import java.io.*
import java.time.*

/** A closed local event format for unlinked care, supplies and clinical records.
 * Replay uses the original acceptance clock, not the current device zone. */
object OralEvent {
    const val MAX_BYTES=16384
    fun encode(version:OralVersion):ByteArray {
        val bytes=ByteArrayOutputStream()
        DataOutputStream(bytes).use { out ->
            out.writeInt(1)
            out.writeUTF(version.source.name)
            out.writeUTF(version.accepted.toString())
            out.writeLong(version.saved.toEpochMilli())
            with(version.edit) {
                out.writeUTF(space);out.writeUTF(record);out.writeUTF(operation)
                out.writeInt(expected);out.writeUTF(parent.orEmpty())
                out.writeUTF(action.name);out.writeUTF(reason)
                out.writeBoolean(row!=null)
                row?.let { r ->
                    out.writeUTF(r.kind.key);out.writeUTF(r.date);out.writeUTF(r.time)
                    out.writeBoolean(r.seconds!=null);r.seconds?.let(out::writeInt)
                    out.writeByte(r.teeth.size);r.teeth.forEach(out::writeByte)
                    out.writeUTF(r.product);out.writeUTF(r.detail);out.writeUTF(r.note)
                }
            }
        }
        return bytes.toByteArray().also { careRequire(it.size<=MAX_BYTES,"storage.failed") }
    }

    fun replay(book:OralBook,operation:String,bytes:ByteArray):OralBook {
        try {
            require(bytes.size in 1..MAX_BYTES)
            return with(DataInputStream(ByteArrayInputStream(bytes))) {
                require(readInt()==1 && readUTF()==book.source.name)
                val accepted=LocalDateTime.parse(readUTF())
                val saved=Instant.ofEpochMilli(readLong())
                val space=readUTF();val record=readUTF()
                require(readUTF()==operation)
                val expected=readInt();val parent=readUTF().ifEmpty { null }
                val action=OralAction.valueOf(readUTF());val reason=readUTF()
                val row=if(readBoolean()) {
                    val key=readUTF()
                    val kind=OralKind.entries.single { it.key==key }
                    val day=readUTF();val time=readUTF()
                    val seconds=if(readBoolean()) readInt() else null
                    val teeth=List(readUnsignedByte()) { readUnsignedByte() }
                    OralRow(kind,day,time,seconds,teeth,readUTF(),readUTF(),readUTF())
                } else null
                val edit=OralEdit(space,record,operation,expected,parent,action,row,reason)
                val next=book.apply(edit,accepted,saved)
                require(next.size==book.size+1 && encode(next.history(record).last()).contentEquals(bytes))
                next
            }
        } catch(_:Exception) { throw CareRejection("storage.failed") }
    }
}
