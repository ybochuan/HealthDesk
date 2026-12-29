package org.healthdesk.care

import java.io.*
import java.time.*

/** Version one accepts only local, unlinked meals and templates. */
object MealCodec {
    const val MAX_BYTES=48*1024
    private fun DataOutputStream.nullable(text:String?) {
        writeBoolean(text!=null)
        if(text!=null) writeUTF(text)
    }
    private fun DataInputStream.nullable()=if(readBoolean()) readUTF() else null
    fun encode(version:MealVersion):ByteArray {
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
                    out.writeUTF(r.kind.name)
                    out.writeByte(r.foods.size)
                    r.foods.forEach { f ->
                        out.writeUTF(f.name);out.writeBoolean(f.drink);out.nullable(f.amount);out.writeUTF(f.unit)
                    }
                    out.writeByte(r.tags.size);r.tags.forEach(out::writeUTF)
                    out.writeUTF(r.source);out.writeUTF(r.note);out.nullable(r.name)
                    r.meal?.let { m ->
                        out.writeUTF(m.start);out.nullable(m.end);out.writeUTF(m.day)
                        out.writeBoolean(m.origin!=null)
                        m.origin?.let { out.writeUTF(it.id);out.writeInt(it.revision) }
                    }
                }
            }
        }
        return bytes.toByteArray().also { careRequire(it.size<=MAX_BYTES,"storage.failed") }
    }
    private fun DataInputStream.row():MealRow {
        val kind=MealKind.valueOf(readUTF())
        val foods=List(readUnsignedByte().also { require(it in 1..40) }) {
            MealFood(readUTF(),readBoolean(),nullable(),readUTF())
        }
        val tags=List(readUnsignedByte().also { require(it<=20) }) { readUTF() }
        val source=readUTF();val note=readUTF();val name=nullable()
        val timing=if(name!=null) null else MealTiming(readUTF(),nullable(),readUTF(),
            if(readBoolean()) MealOrigin(readUTF(),readInt()) else null)
        return MealRow(kind,foods,tags,source,note,name,timing)
    }
    fun replay(book:MealBook,operation:String,bytes:ByteArray):MealBook {
        try {
            require(bytes.size in 1..MAX_BYTES)
            return with(DataInputStream(ByteArrayInputStream(bytes))) {
                require(readInt()==1 && readUTF()==book.source.name)
                val accepted=LocalDateTime.parse(readUTF())
                val saved=Instant.ofEpochMilli(readLong())
                val space=readUTF();val record=readUTF()
                require(readUTF()==operation)
                val edit=MealEdit(space,record,operation,readInt(),nullable(),MealAction.valueOf(readUTF()),
                    row=null,reason=readUTF())
                val next=book.apply(if(readBoolean()) edit.copy(row=row()) else edit,accepted,saved)
                require(next.size==book.size+1 && encode(next.history(record).last()).contentEquals(bytes))
                next
            }
        } catch(_:Exception) { throw CareRejection("storage.failed") }
    }
}
