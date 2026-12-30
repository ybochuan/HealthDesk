package d0fixture

import java.io.File
import java.time.Instant
import java.util.UUID
import org.healthdesk.care.*

private fun id(n:Int)=UUID(0,n.toLong()).toString()
fun txt(s:String)=when{
 s=="-"->"";s=="@line"->"raw\nmark";s.startsWith("@emoji")->"😀".repeat(s.substring(6).toInt());else->s
}
fun row(c:List<String>)=ReportRow(c[1].toInt(),c[2].split(',').map{it.toInt()},txt(c[3]),txt(c[4]),txt(c[5]),txt(c[6]),txt(c[7]),txt(c[8]),txt(c[9]),when(c[10]){"~"->null;"inf"->Float.POSITIVE_INFINITY;else->c[10].toFloat()})
fun tbl(d:File,n:String)=File(d,n).readLines().drop(1).map{it.split('\t')}
fun main(args:Array<String>) {
    val dir=File(args[0])
    val rows=tbl(dir,"rows.tsv").associate { c ->
        val r=row(c)
        check(r.validReportRow(3,true)==(c[12]=="1") && r.validReportRow(3,false)==(c[14]=="1")) { c[0] }
        c[0] to r
    }
    check(rows.size==61)
    val at=Instant.parse("2026-12-29T00:00:00Z")
    var b=ReportBook.sample(id(1),id(77),CareSource.SELF_MANUAL,at)
    val aliases=mapOf(Triple("fixtureA","uX","fixture-context") to "X",
        Triple("fixtureA","uY","fixture-context") to "Y",Triple("fixtureB","uZ","other") to "Z")
    val actions=mapOf("confirm" to ReviewAction.CONFIRM,"skip" to ReviewAction.SKIP,"correct" to ReviewAction.CORRECT,
        "voidResult" to ReviewAction.VOID,"reinstate" to ReviewAction.RESTORE)
    for(c in tbl(dir,"timeline.tsv")) {
        if(c[1]!="init") {
            val op=c[5].toIntOrNull()?.let(::id)
            val e=b.command(c[2].toInt(),actions.getValue(c[1]),rows[c[4]],op,if(op==null) "" else "fixture")
            check(e.expected==c[3].toIntOrNull())
            b=b.apply(e,at.plusSeconds(c[0].toLong()))
        }
        check(b.candidates==listOf("base","skipMissing","pendingDate","otherMetric").map(rows::getValue))
        check(b.manual==rows["manual"] && b.issues==mapOf(3 to "failed"))
        val want=c[6].split(';').filter { it!="-" }
        check(want.size==(0..4).count { b.head(it)!=null })
        for(w in want) {
            val (i,name,v,state)=w.split(':')
            val h=checkNotNull(b.head(i.toInt()))
            check(h.row==rows.getValue(name) && h.version==v.toIntOrNull() && h.voided==(state=="v"))
            check((h.edit.action==ReviewAction.SKIP)==(state=="s"))
        }
        // Test-only grouping. Never publishes a trend or calendar entry.
        val signature=b.active().groupBy { with(it.row) { Triple(metric,unit,context) } }.map { (key,list) ->
            aliases.getValue(key)+":"+list.sortedBy { it.row.date }.joinToString(",") { it.edit.index.toString() }
        }.sorted().joinToString(";").ifEmpty { "-" }
        println(c[0]+":"+c[6]+":"+b.pending+":"+signature)
    }
}
