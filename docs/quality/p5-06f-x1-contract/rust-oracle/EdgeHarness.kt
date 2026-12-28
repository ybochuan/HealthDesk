package healthdesk.b2.x1.synthetic
import com.fasterxml.jackson.databind.ObjectMapper
import java.io.File
import java.time.LocalDate

// Only the new edge fixture; prior 469 Kotlin assertions are not counted again.
fun main(args: Array<String>){
    check(args.size==2)
    val root=ObjectMapper().readTree(File(args[1]))
    check(root["fixture"].asText()=="synthetic-b2-x1-edge/1")
    val candidate=Candidate(File(args[0]),LocalDate.parse(root["today"].asText()))
    for(row in root["validation"]){
        val id=row["id"].asText()
        val raw=row["rawHex"]?.asText()?.let { hex ->
            check(hex.length%2==0)
            ByteArray(hex.length/2){i->hex.substring(i*2,i*2+2).toInt(16).toByte()}
        }?:row["raw"].asText().toByteArray(Charsets.UTF_8)
        val event=candidate.validate(raw,row["mode"].asText(),row["contract"].asText())
        val project=row["project"]
        val projection=if(event==null) "-" else if(project==null || project.fields().asSequence().all { (key,value)->candidate.projectValue(event,key)==value }) "1" else "0"
        println("$id\t"+(if(event==null)"0" else "1")+"\t"+projection)
    }
}
