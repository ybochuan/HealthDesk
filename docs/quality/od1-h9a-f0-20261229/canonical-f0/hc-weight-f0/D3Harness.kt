package od1canonical
import java.io.File
fun main(args:Array<String>){
    var ok=0;var n=0
    for(line in File(args.single()).readLines().drop(1)){
        val (id,expected)=line.split('\t');val got=evaluateD3(id);n++
        if(got==expected)ok++ else System.err.println("FAIL $id expected=${expected.substringBefore('|')} actual=${got.substringBefore('|')}")
        println("$id\t$got")
    }
    println("RESULT $ok/$n");check(ok==n)
}
