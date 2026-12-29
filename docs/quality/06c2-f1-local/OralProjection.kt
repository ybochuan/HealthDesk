import org.healthdesk.care.*
import java.io.File
import java.time.*
import java.util.UUID

private fun decode(s:String)=when {
    s=="-" -> "";s=="@nbsp" -> "\u00A0";s=="@nel" -> "\u0085";s=="@tab" -> "\t";s=="@nul" -> "\u0000"
    s.startsWith("@emoji")->"😀".repeat(s.substring(6).toInt())
    else->s
}
fun main(args:Array<String>) {
    val now=LocalDateTime.parse("2026-12-28T21:00")
    fun table(name:String)=File(args[0],name).readLines().drop(1).map { it.split('\t') }
    fun id(key:String)=UUID.nameUUIDFromBytes(key.toByteArray()).toString()
    var book=OralBook(id("member"),CareSource.SELF_MANUAL)
    val fields=table("fields.tsv")
    val rows=mutableMapOf<String,OralRow>()
    var tested=0
    for(c in fields) {
        val kind=OralKind.entries.find { it.key==c[1] } ?: continue
        if(c.slice(9..11).any { it!="~" }) continue // external authority is not available
        val accepted=try {
            val row=OralRow(kind,c[2],c[3],c[5].takeUnless { it=="~" }?.toInt(),
                if(c[4]=="-") emptyList() else c[4].split(',').map(String::toInt),decode(c[6]),decode(c[7]),decode(c[8]))
            book.apply(book.command(id("r"),id("op"),OralAction.CREATE,row,""),now,Instant.EPOCH)
            rows[c[0]]=row
            true
        } catch(_:NumberFormatException) { false } catch(e:CareRejection) { check(e.code=="input.invalid");false }
        check(accepted==(c[13]=="1")) { c[0] }
        tested++
    }
    val ts=File(args[1]).readLines()
    val timeline=table("timeline.tsv")
    check(timeline.size==15 && ts.size==15)
    timeline.forEachIndexed { index,c ->
        val action=OralAction.valueOf(c[2].uppercase())
        if(c[4]!="review") {
            val row=if(c[4]=="-") null else rows.getValue(c[4])
            val request=book.command(id(c[1]),id("op"+c[0]),action,row,if(action==OralAction.CREATE) "" else "fixture")
            check(request.expected==c[3].toInt())
            val accepted=book.apply(request,now,Instant.EPOCH)
            val bytes=OralEvent.encode(accepted.history(request.record).last())
            book=OralEvent.replay(book,request.operation,bytes)
        }
        val expected=c[5].split(';').map { it.split(':') }.filterNot { it[1]=="review" }
        check(book.heads.size==expected.size)
        for(h in expected) {
            val history=book.history(id(h[0]))
            check(history.size==h[2].toInt() && history.last().row==rows.getValue(h[1]) && history.last().voided==(h[3]=="v"))
        }
        val s=book.stats(now.toLocalDate(),3)
        val sig=(listOf(s.brushes,s.floss,s.timed,s.seconds)+s.days).joinToString(",") { it?.toString() ?: "_" }
        check(ts[index].substringAfterLast(':')==sig) { c[0] }
    }
    println("Applicable fields $tested/77; 14 local events replayed, clinical review omitted; 15 TS stats snapshots match")
}
