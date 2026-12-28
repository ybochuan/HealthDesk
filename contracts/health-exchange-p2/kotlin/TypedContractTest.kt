package p2
import java.io.File
fun main(args:Array<String>) {
    val baseRows=listOf("golden.tsv","negative.tsv").flatMap { name ->
        val all=File(args.single(),name).readLines(); val h=all.first().split('\t')
        require(h.toSet().size==h.size)
        all.drop(1).map { it.split('\t').let { require(it.size==h.size); h.zip(it).toMap() } }
    }
    val spec=File(args.single(),"series-bounds.tsv").readLines().drop(1)
    val template=baseRows.single{it["case"]=="spo2-series-valid"}
    val baseline=java.time.Instant.parse(template.getValue("start"))
    val formatter=java.time.format.DateTimeFormatterBuilder().appendInstant(3).toFormatter()
    val bounds=spec.map { line ->
        val (id,count,tail,expected)=line.split('\t'); val n=count.toInt()
        val samples=(0 until n).joinToString(";") { i ->
            val last=i+1==n
            val utc=if(last&&tail=="end") template.getValue("end") else formatter.format(baseline.plusMillis(i.toLong()))
            val sid=when { !last->"s$i";tail=="oversize"->"x".repeat(513);tail=="unicode"->"界".repeat(175);else->"s$i" }
            if(last&&tail=="malformed") "s$i,$utc" else "$sid,$utc,28800,-,98,%,valid"
        }
        template+mapOf("case" to id,"samples" to (if(tail=="missing") "-" else samples),"quality" to (if(tail=="missing")"missing" else "valid"),"expected" to expected)
    }
    val rows=baseRows+bounds
    require(rows.map { it.getValue("case") }.toSet().size==rows.size)
    var fail=0
    for(r in rows) {
        val input=parseFixture(r)
        val actual=evaluate(input,fixtureGrant(r.getValue("grant"))).result()
        check(input==parseFixture(r)) // evaluator must not rewrite or reorder raw source evidence
        if(actual!=r.getValue("expected")) { println("FAIL "+r.getValue("case")+" expected="+r.getValue("expected")+" actual="+actual); fail++ }
    }
    println("Kotlin P2 "+(rows.size-fail)+"/"+rows.size)
    val input=parseFixture(rows.single{it.getValue("case")=="spo2-series-valid"})
    val s=(input.body as Body.OximetrySeries).samples!!
    val original=s.toList()
    val alias=original.toMutableList()
    val snapshot=Body.OximetrySeries.of(alias,Quantity(null,null)) as Body.OximetrySeries
    alias.clear()
    check(snapshot.samples==original)
    check(Body.OximetrySeries.of(List(4097){original.first()},Quantity(null,null))===Body.UninspectableSeries)
    val resisted=runCatching{(s as MutableList<Sample>).clear()}.isFailure
    println("Kotlin P2 detached series "+if(resisted&&s==original) "PASS" else "FAIL")
    val pressure=parseFixture(rows.single{it.getValue("case")=="bp-kpa-no-conversion"}).body as Body.Pressure
    val fat=parseFixture(rows.single{it.getValue("case")=="fat-valid"}).body as Body.PercentPoint
    check(pressure.systolic==Quantity("16.00","kPa")&&pressure.diastolic==Quantity("10.67","kPa"))
    check(fat.value==Quantity("18.250","%")&&original[1].quantity==Quantity("98.00","%"))
    println("Kotlin P2 exact raw retention PASS")
    check(fail==0&&resisted&&s==original)
}
