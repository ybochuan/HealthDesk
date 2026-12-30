package org.healthdesk.care

import java.io.*
import java.time.*

/** Version one accepts only local unlinked encounters. */
object EncounterCodec {
    const val MAX_BYTES=64*1024
    private fun DataOutputStream.nullable(text:String?) {
        writeBoolean(text!=null)
        if(text!=null) writeUTF(text)
    }
    private fun DataInputStream.nullable()=if(readBoolean()) readUTF() else null
    fun encode(version:EncounterVersion):ByteArray {
        val bytes=ByteArrayOutputStream()
        DataOutputStream(bytes).use { out ->
            out.writeInt(1)
            out.writeUTF(version.source.name)
            out.writeUTF(version.accepted.toString())
            out.writeLong(version.saved.toEpochMilli())
            with(version.edit) {
                out.writeUTF(space);out.writeUTF(record);out.writeUTF(operation)
                out.writeInt(expected);out.nullable(parent)
                out.writeUTF(action.name);out.writeUTF(reason)
                out.writeBoolean(row!=null)
                row?.let { r ->
                    out.writeUTF(r.date);out.writeUTF(r.hospital);out.writeUTF(r.department)
                    out.writeUTF(r.doctor);out.writeUTF(r.reason);out.writeUTF(r.diagnosis)
                    out.writeUTF(r.advice);out.writeUTF(r.revisit);out.writeUTF(r.note)
                }
            }
        }
        return bytes.toByteArray().also { careRequire(it.size<=MAX_BYTES,"storage.failed") }
    }
    private fun DataInputStream.row()=EncounterRow(readUTF(),readUTF(),readUTF(),readUTF(),
        readUTF(),readUTF(),readUTF(),readUTF(),readUTF())
    fun replay(book:EncounterBook,operation:String,bytes:ByteArray):EncounterBook {
        try {
            require(bytes.size in 1..MAX_BYTES)
            return with(DataInputStream(ByteArrayInputStream(bytes))) {
                require(readInt()==1 && readUTF()==book.source.name)
                val accepted=LocalDateTime.parse(readUTF())
                val saved=Instant.ofEpochMilli(readLong())
                val space=readUTF();val record=readUTF()
                require(readUTF()==operation)
                val edit=EncounterEdit(space,record,operation,readInt(),nullable(),EncounterAction.valueOf(readUTF()),
                    row=null,reason=readUTF())
                val next=book.apply(if(readBoolean()) edit.copy(row=row()) else edit,accepted,saved)
                require(next.size==book.size+1 && encode(next.history(record).last()).contentEquals(bytes))
                next
            }
        } catch(_:Exception) { throw CareRejection("storage.failed") }
    }
}
