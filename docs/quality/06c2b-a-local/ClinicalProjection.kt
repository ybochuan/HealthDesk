package clinicalfixture

import java.io.File
import java.time.*
import java.util.UUID
import org.healthdesk.care.*

private fun id(n:Int)=UUID(0,n.toLong()).toString()
private fun short(s:String)=UUID.fromString(s).leastSignificantBits
private fun field(s:String)=if(s=="-") "" else s

fun main(args:Array<String>) {
    val rows=File(args[0],"fields.tsv").readLines().drop(1).map { it.split('\t') }.associateBy { it[0] }
    var book=OralBook(id(99),CareSource.CAREGIVER_MANUAL)
    val now=LocalDateTime.parse("2026-12-28T21:00")
    println(OralKind.entries.joinToString(";") { listOf(it.key,it.care,it.supply,it.clinical).joinToString(":") })
    File(args[1]).readLines().forEachIndexed { i,line ->
        val (key,action,name)=line.split(' ')
        val row=if(name=="-") null else rows.getValue(name).let { c ->
            check(c.slice(9..11).all { it=="~" })
            OralRow(OralKind.entries.single { it.key==c[1] },c[2],c[3],c[5].takeUnless { it=="~" }?.toInt(),
                if(c[4]=="-") emptyList() else c[4].split(',').map(String::toInt),field(c[6]),field(c[7]),field(c[8]))
        }
        val e=book.command(id(key.toInt()),id(i+1),OralAction.valueOf(action.uppercase()),row,
            if(action=="create") "" else "fixture")
        val v=book.apply(e,now,Instant.parse("2026-12-29T00:00:00Z")).history(e.record).last()
        book=OralEvent.replay(book,e.operation,OralEvent.encode(v))
        check(book.history(e.record).last()==v)
        val heads=book.heads.joinToString(";") { h ->
            val r=h.row
            val history=book.history(h.edit.record).joinToString(",") {
                listOf(short(it.edit.operation),it.edit.expected,it.edit.action.name.lowercase()).joinToString(":")
            }
            listOf(short(h.edit.record),r.kind.key,r.date,r.time,r.teeth.joinToString(","),r.seconds ?: "_",
                r.product,r.detail,r.note,h.voided,history).joinToString("|")
        }
        val s=book.stats(now.toLocalDate(),3)
        println(heads+"#"+(listOf(s.brushes,s.floss,s.timed,s.seconds)+s.days).joinToString(",") { it?.toString() ?: "_" })
    }
}
