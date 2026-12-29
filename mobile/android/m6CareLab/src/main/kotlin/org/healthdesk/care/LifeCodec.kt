package org.healthdesk.care

import java.io.*
import java.time.*

/** Local, closed, single-reading format. No batch/import/undo or other source authority. */
object LifeCodec {
    const val MAX_BYTES=8192
    fun encode(event:LifeEvent):ByteArray {
        val bytes=ByteArrayOutputStream()
        DataOutputStream(bytes).use { out ->
            out.writeInt(1)
            out.writeUTF(event.source.name)
            out.writeUTF(event.accepted.toString())
            out.writeLong(event.saved.toEpochMilli())
            with(event.change) {
                out.writeUTF(space);out.writeUTF(operation);out.writeInt(expected)
                out.writeUTF(action.name);out.writeUTF(target);out.writeUTF(reason)
                out.writeBoolean(template!=null)
                template?.let {
                    out.writeUTF(it.name);out.writeUTF(it.kind.name);out.writeUTF(it.unit)
                    out.writeBoolean(it.enabled);out.writeBoolean(it.water)
                }
                out.writeBoolean(reading!=null)
                reading?.let {
                    out.writeUTF(it.date);out.writeUTF(it.time)
                    out.writeBoolean(it.value!=null);it.value?.let(out::writeUTF)
                    out.writeUTF(it.note)
                }
            }
        }
        return bytes.toByteArray().also { careRequire(it.size<=MAX_BYTES,"storage.failed") }
    }

    fun replay(book:LifeBook,operation:String,bytes:ByteArray):LifeBook {
        try {
            require(bytes.size in 1..MAX_BYTES)
            return with(DataInputStream(ByteArrayInputStream(bytes))) {
                require(readInt()==1 && readUTF()==book.source.name)
                val accepted=LocalDateTime.parse(readUTF())
                val saved=Instant.ofEpochMilli(readLong())
                val space=readUTF()
                require(readUTF()==operation)
                val expected=readInt()
                val action=LifeAction.valueOf(readUTF());val target=readUTF();val reason=readUTF()
                val t=if(readBoolean()) LifeTemplate(readUTF(),LifeKind.valueOf(readUTF()),readUTF(),readBoolean(),readBoolean()) else null
                val r=if(readBoolean()) LifeReading(readUTF(),readUTF(),if(readBoolean()) readUTF() else null,readUTF()) else null
                val next=book.apply(LifeChange(space,operation,expected,action,target,t,r,reason),accepted,saved)
                require(next.events.size==book.events.size+1 && encode(next.events.last()).contentEquals(bytes))
                next
            }
        } catch(_:Exception) { throw CareRejection("storage.failed") }
    }
}
