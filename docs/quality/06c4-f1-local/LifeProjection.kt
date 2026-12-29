import org.healthdesk.care.*
import java.io.File
import java.time.*
import java.util.UUID

fun main(args:Array<String>) {
    val cutoff=LocalDateTime.parse("2024-03-01T01:00")
    val lines=File(args.single()).readLines().map { it.split('\t') }
    fun id()=UUID.randomUUID().toString()
    for(kind in LifeKind.entries) {
        val key=kind.name.lowercase()
        val water=kind==LifeKind.QUANTITY
        val metric=id()
        var book=LifeBook(id(),CareSource.SELF_MANUAL)
        fun commit(c:LifeChange) { book=book.apply(c,cutoff,Instant.EPOCH) }
        val template=LifeTemplate(key,kind,if(water) "mL" else "",true,water)
        commit(book.command(metric,LifeAction.DEFINE,"",template))
        val ids=mutableMapOf<String,String>()
        lines.filter { it[0]==key }.forEachIndexed { i,(_,day,time,v) ->
            val op=id()
            ids[op+"-0"]="e"+i
            commit(book.command(op,LifeAction.ADD,metric,reading=LifeReading(day,time,v.takeUnless { it=="?" },"")))
        }
        for((entry,r) in book.visibleRows()) println(listOf(key,ids.getValue(entry),r.date,r.time,r.value ?: "?").joinToString("|"))
        commit(book.command(id(),LifeAction.CONFIGURE,metric,template.copy(enabled=false),reason="fixture"))
        check(book.visibleRows().isEmpty())
        for(d in book.trend(metric,cutoff.toLocalDate(),4)) println(listOf(key,d.date,d.value ?: "?",d.unknown,d.values.joinToString(",")).joinToString("|"))
    }
}
