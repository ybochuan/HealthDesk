package p2b
import java.io.File
internal fun rows(root:String):List<Map<String,String>> = listOf("golden","negative").flatMap { name ->
    val lines=File(root,"$name.tsv").readLines()
    val header=lines.first().split('\t')
    check(header.size==header.toSet().size)
    lines.drop(1).map { val values=it.split('\t'); check(values.size==header.size); header.zip(values).toMap() }
}
fun main(args:Array<String>){
    val rows=rows(args.single()); check(rows.isNotEmpty()&&rows.map{it.getValue("case")}.distinct().size==rows.size)
    var passed=0
    for(r in rows){ val actual=checkRow(r); if(actual==r.getValue("expected"))passed++ else println("FAIL ${r.getValue("case")} expected=${r.getValue("expected")} actual=$actual") }
    println("Kotlin P2b $passed/${rows.size} shared vectors"); check(passed==rows.size)
    rawRetentionTests(rows)
}
