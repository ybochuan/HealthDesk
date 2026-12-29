package d1fixture
import java.io.File
import java.time.*
import java.util.UUID
import org.healthdesk.care.*

private fun id(s:String)=s.toLongOrNull()?.let { UUID(0,it).toString() } ?: s
private fun short(s:String)=UUID.fromString(s).leastSignificantBits.toString()
fun text(s:String)=when{
 s=="-"->"";s=="@nbsp"->"\u00a0";s=="@newline"->"fixture\nline";s=="@nul"->"\u0000"
 s.startsWith("@emoji")->"😀".repeat(s.substring(6).toInt())
 else->s
}
fun opt(s:String)=if(s=="~")null else text(s)
fun main(args:Array<String>) {
    fun table(name:String)=File(args[0],name+".tsv").readLines().drop(1).map { it.split('\t') }
    val rows=table("fields").associate { c ->
        val r=if(c[1]=="course") Course(text(c[2]),c[3],c[4],opt(c[5]),text(c[13]))
            else Symptom(id(c[6]),text(c[2]),c[7],c[8],opt(c[9]).orEmpty(),c[10].toInt(),c[11],text(c[12]),text(c[13]))
        check(runCatching { r.validateEpisode() }.isSuccess==(c[15]=="1")) { c[0] }
        c[0] to r
    }
    check(rows.size==56)
    val actions=mapOf("create" to EpisodeAction.CREATE,"correct" to EpisodeAction.EDIT,
        "voidResult" to EpisodeAction.VOID,"reinstate" to EpisodeAction.RESTORE)
    val until=LocalDate.parse("2026-11-10")
    var b=EpisodeBook(id("99"),CareSource.SELF_MANUAL)
    for(c in table("timeline")) {
        val op=id((100+c[0].toInt()).toString())
        val key=id(c[1])
        val e=b.command(key,op,actions.getValue(c[2]),rows[c[4]],if(c[2]=="create") "" else "fixture")
        check(e.expected==c[3].toInt())
        val v=b.apply(e,LocalDateTime.parse("2026-12-29T00:00"),Instant.parse("2026-12-29T00:00:00Z")).history(key).last()
        b=EpisodeCodec.replay(b,op,EpisodeCodec.encode(v))
        check(b.history(key).last()==v)
        val heads=c[5].split(';')
        check(heads.size==b.courses().sumOf { 1+b.points(it.edit.record,true).size })
        for(h in heads) {
            val (k,f,rev,flag)=h.split(':')
            val history=b.history(id(k))
            check(history.size==rev.toInt() && history.last().row==rows.getValue(f) && history.last().voided==(flag=="v"))
        }
        val active=b.courses().filter { !it.voided }.sortedBy { it.edit.record }
        val visible=active.joinToString(";") { h ->
            short(h.edit.record)+":"+b.points(h.edit.record).joinToString(",") { short(it.edit.record) }.ifEmpty { "_" }
        }
        val durations=active.filter { (it.row as Course).start<=until.toString() }.joinToString(";") {
            short(it.edit.record)+":"+((it.row as Course).completedDays(until)?.toString() ?: "_")
        }
        println(c[0]+":"+c[5]+":"+visible+":"+b.summary(until).joinToString(",")+"|"+durations)
    }
}
