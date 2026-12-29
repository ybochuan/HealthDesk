package org.healthdesk.care

import java.io.*
import java.time.*

/** Version one accepts only local courses and symptoms. */
object EpisodeCodec {
    const val MAX_BYTES=8*1024
    private fun DataOutputStream.nullable(text:String?) {
        writeBoolean(text!=null)
        if(text!=null) writeUTF(text)
    }
    private fun DataInputStream.nullable()=if(readBoolean()) readUTF() else null
    fun encode(version:EpisodeVersion):ByteArray {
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
                    out.writeUTF(r.name);out.writeUTF(r.note)
                    out.writeBoolean(r is Course)
                    when(r) {
                        is Course -> { out.writeUTF(r.source);out.writeUTF(r.start);out.nullable(r.end) }
                        is Symptom -> {
                            out.writeUTF(r.parent);out.writeUTF(r.date);out.writeUTF(r.time)
                            out.writeUTF(r.zone);out.writeInt(r.offset);out.writeUTF(r.utc);out.writeUTF(r.level)
                        }
                    }
                }
            }
        }
        return bytes.toByteArray().also { careRequire(it.size<=MAX_BYTES,"storage.failed") }
    }
    private fun DataInputStream.row():EpisodeRow {
        val name=readUTF();val note=readUTF()
        return if(readBoolean()) Course(name,readUTF(),readUTF(),nullable(),note)
            else Symptom(readUTF(),name,readUTF(),readUTF(),readUTF(),readInt(),readUTF(),readUTF(),note)
    }
    fun replay(book:EpisodeBook,operation:String,bytes:ByteArray):EpisodeBook {
        try {
            require(bytes.size in 1..MAX_BYTES)
            return with(DataInputStream(ByteArrayInputStream(bytes))) {
                require(readInt()==1 && readUTF()==book.source.name)
                val accepted=LocalDateTime.parse(readUTF())
                val saved=Instant.ofEpochMilli(readLong())
                val space=readUTF();val record=readUTF()
                require(readUTF()==operation)
                val edit=EpisodeEdit(space,record,operation,readInt(),nullable(),EpisodeAction.valueOf(readUTF()),
                    row=null,reason=readUTF())
                val next=book.apply(if(readBoolean()) edit.copy(row=row()) else edit,accepted,saved)
                require(next.size==book.size+1 && encode(next.history(record).last()).contentEquals(bytes))
                next
            }
        } catch(_:Exception) { throw CareRejection("storage.failed") }
    }
}
