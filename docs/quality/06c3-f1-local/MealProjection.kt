import org.healthdesk.care.*
import java.io.File
import java.time.*
import java.util.UUID

private fun decode(s:String)=when {
    s=="-" -> ""
    s=="@nbsp" -> "\u00A0"
    s=="@nel" -> "\u0085"
    s.startsWith("@emoji") -> "😀".repeat(s.substring(6).toInt())
    else -> s
}
private fun opt(s:String)=if(s=="~") null else decode(s)
private fun key(s:String)=if(s.toIntOrNull()==null) s else UUID.nameUUIDFromBytes(s.toByteArray()).toString()
private fun row(c:List<String>):MealRow {
    check(c[8]=="-")
    val foods=when {
        c[9]=="-" -> emptyList()
        c[9].startsWith("@repeat") -> List(c[9].substring(7).toInt()) { MealFood("Food",false,null,"") }
        else -> c[9].split(';').map {
            val (name,drink,amount,unit)=it.split('|')
            MealFood(decode(name),drink=="1",opt(amount),decode(unit))
        }
    }
    val tags=when {
        c[10]=="-" -> emptyList()
        c[10].startsWith("@tags") -> List(c[10].substring(5).toInt()) { "tag$it" }
        else -> c[10].split(';').map(::decode)
    }
    val m=if(c[3]=="~") null else MealTiming(c[3],opt(c[4]),c[5],
        if(c[6]=="~") null else MealOrigin(key(c[6]),c[7].toInt()))
    return MealRow(MealKind.entries.singleOrNull { it.name.lowercase()==c[1] } ?: throw CareRejection("input.invalid"),foods,tags,decode(c[11]),decode(c[12]),opt(c[2]),m)
}

fun main(args:Array<String>) {
    val cutoff=LocalDateTime.parse("2026-12-28T21:00")
    fun table(name:String)=File(args.single(),name).readLines().drop(1).map { it.split('\t') }
    val rows=mutableMapOf<String,MealRow>()
    val fields=table("fields.tsv").filter { it[8]=="-" }
    for(f in fields) {
        val ok=try {
            val r=row(f)
            r.validate(cutoff)
            rows[f[0]]=r
            true
        } catch(e:CareRejection) { check(e.code=="input.invalid");false }
        check(ok==(f[14]=="1")) { f[0] }
    }
    var book=MealBook(key("0"),CareSource.SELF_MANUAL)
    for(c in table("timeline.tsv")) {
        val action=MealAction.valueOf(c[2].uppercase())
        val input=if(c[4]=="-") null else rows.getValue(c[4])
        val request=book.command(key(c[1]),key((100+c[0].toInt()).toString()),action,input,if(action==MealAction.CREATE) "" else "fixture")
        check(request.expected==c[3].toInt())
        val next=book.apply(request,cutoff,Instant.EPOCH)
        val bytes=MealCodec.encode(next.history(request.record).last())
        book=MealCodec.replay(book,request.operation,bytes)
        val expected=c[5].split(';')
        check(book.heads.size==expected.size)
        for(h in expected) {
            val (id,field,revision,voided)=h.split(':')
            val history=book.history(key(id))
            check(history.size==revision.toInt() && history.last().row==rows.getValue(field) && history.last().voided==(voided=="v"))
        }
        val s=book.stats(cutoff.toLocalDate(),3)
        val sig=listOf(s.count,s.drinks,s.days.count { it.isNotEmpty() }).joinToString(",")+"|"+
            s.days.joinToString("|") { it.joinToString(",").ifEmpty { "_" } }+"|"+
            listOf(MealKind.DRINK,MealKind.DINNER).joinToString(",") { s.byKind.getValue(it).size.toString() }
        println(c[0]+":"+c[5]+":"+sig)
    }
    System.err.println("C3a unlinked fields="+fields.size+", timeline="+book.size)
}
