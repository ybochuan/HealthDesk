package healthdesk.b2.x1.synthetic
import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.databind.ObjectMapper
import java.io.File
import java.time.LocalDate

fun main(args: Array<String>) {
    check(args.size==3) {"explicit schema/fixtures/TS-oracle paths required"}
    val mapper=ObjectMapper()
    val vectors=mapper.readTree(File(args[1]))
    check(vectors["fixture"].asText()=="synthetic-b2-x1/1")
    val today=LocalDate.parse(vectors["today"].asText())
    val model=Candidate(File(args[0]),today)
    var failures=0
    val groups=sortedMapOf<String,Int>()
    val gated=sortedSetOf<String>()
    for (v in vectors["validation"]) {
        val id=v["id"].asText()
        val result=model.validate(v["raw"].asText().toByteArray(Charsets.UTF_8),v["mode"].asText(),v["contract"].asText())
        val actual=result!=null
        val expected=v["expected"].booleanValue()
        val projected=v["project"]
        var projectionOk=true
        if(projected!=null&&result!=null){
            for ((key,value) in projected.fields().asSequence()) {
                val projectedValue=model.projectValue(result,key)
                if(projectedValue!=value) projectionOk=false
            }
        }
        if(actual!=expected||!projectionOk) {
            // Synthetic test name only. Never print payload.
            println("FAIL validation $id expected=$expected actual=$actual projection=$projectionOk")
            failures++
        } else {
            val group=v["category"].asText()
            groups[group]=(groups[group]?:0)+1
            if(group=="field-gate")gated+=v["field"].asText()
        }
    }
    val gold=mapper.readTree(File(args[2]))
    var statsPass=0
    check(gold.size()==vectors["stats"].size())
    for((i,v) in vectors["stats"].withIndex()) {
        val actual=model.statistics(v["rows"],v["from"].asText(),v["to"].asText())
        val expected=gold[i]
        check(expected["id"]==v["id"])
        val payload=expected.deepCopy<com.fasterxml.jackson.databind.node.ObjectNode>().apply{remove("id")}
        if(actual==payload) statsPass++ else {
            println("FAIL stats ${v["id"].asText()}");failures++
        }
    }
    println("validation ${groups.values.sum()}/${vectors["validation"].size()} groups=$groups coveredFieldKeys=${gated.size}")
    println("stats $statsPass/${gold.size()}")
    check(failures==0) {"synthetic assertion failures=$failures"}
}
