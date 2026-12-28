package od1canonical
import java.io.File
fun main(args:Array<String>){
    var passed=0;var total=0
    for(line in File(args.single()).readLines().drop(1)){
        val (id,expected)=line.split('\t')
        val got=evaluate(id)
        total++
        if(got==expected)passed++ else System.err.println("FAIL $id expected-class=${expected.substringBefore('|')} actual-class=${got.substringBefore('|')}")
        println("$id\t$got")
    }
    println("RESULT $passed/$total")
    check(passed==total)
}
