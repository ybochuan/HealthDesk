import org.healthdesk.care.*
import java.io.File
import java.time.LocalDate
import java.util.UUID

fun main(args:Array<String>) {
    fun id()=UUID.randomUUID().toString()
    File(args.single()).forEachLine { line ->
        val (label,day,cutoff,encoded,expected)=line.split('\t')
        val today=LocalDate.parse(cutoff)
        var book=CycleBook(id())
        val periods=encoded.split(';').map { cell ->
            val (start,end,confirmed,gap,voided)=cell.split(',')
            val p=CyclePeriod(start,end.takeUnless { it=="_" },confirmed.toBooleanStrict(),CycleGap.valueOf(gap.uppercase()),"","")
            val record=id()
            book=book.apply(book.command(record,id(),CycleAction.CREATE,p,""),today)
            if(voided.toBooleanStrict()) book=book.apply(book.command(record,id(),CycleAction.VOID,null,"fixture"),today)
            p
        }
        val stats=book.stats()
        val first=periods.first()
        val actual=listOf(first.duration(today),if(first.covers(LocalDate.parse(day),today)) 1 else 0,stats.count,
            stats.average?.toString()?.removeSuffix(".0") ?: "_",
            stats.intervals.joinToString(",") { it.excluded ?: it.days.toString() }).joinToString("|")
        check(actual==expected) { label }
        println("$label\t$actual")
    }
}
