package exchange
import java.io.File

fun main(args:Array<String>) {
    val rows = listOf("golden.tsv","negative.tsv").flatMap { name ->
        val lines = File(args.single(),name).readLines()
        val header = lines.first().split('\t')
        require(header.toSet().size == header.size)
        lines.drop(1).map { line -> line.split('\t').let { require(it.size == header.size); header.zip(it).toMap() } }
    }
    val indexed = rows.associateBy { it.getValue("case") }
    require(indexed.size == rows.size && rows.isNotEmpty())
    var failed = 0
    for (row in rows) {
        val previous = when (val ref=row.getValue("previous")) {
            "-" -> null
            "unavailable_history" -> emptyMap()
            else -> indexed.getValue(ref)
        }
        val actual = runCatching { evaluate(row,previous,fixtureGrant(row.getValue("grant"))).result() }
            .getOrElse { "ERROR: prior history inspected or evaluator exception" }
        if (actual != row.getValue("expected")) {
            println("FAIL " + row.getValue("case") + " expected=" + row.getValue("expected") + " actual=" + actual)
            failed++
        }
    }
    println("Kotlin " + (rows.size-failed) + "/" + rows.size)
    check(failed == 0)
}
