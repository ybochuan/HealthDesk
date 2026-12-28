package healthdesk.b2.x1.synthetic

import com.fasterxml.jackson.core.JsonFactory
import com.fasterxml.jackson.core.JsonParser
import com.fasterxml.jackson.core.JsonProcessingException
import com.fasterxml.jackson.core.JsonToken
import com.fasterxml.jackson.core.StreamReadConstraints
import com.fasterxml.jackson.databind.DeserializationFeature
import com.fasterxml.jackson.databind.JsonNode
import com.fasterxml.jackson.databind.ObjectMapper
import com.fasterxml.jackson.databind.node.ObjectNode
import java.io.File
import java.math.BigDecimal
import java.math.RoundingMode
import java.nio.ByteBuffer
import java.nio.charset.CodingErrorAction
import java.nio.charset.CharacterCodingException
import java.time.LocalDate
import java.time.DateTimeException

/**
 * TEST-ONLY candidate: validates synthetic record shapes against the frozen
 * desktop field table and projects the frozen statistics. No import, auth,
 * persistence, Android APIs, health data access or product registration.
 */
class Candidate(schema: File, private val today: LocalDate) {
    private val mapper=ObjectMapper(JsonFactory.builder()
        .streamReadConstraints(StreamReadConstraints.builder().maxNestingDepth(8).build())
        .build()).enable(JsonParser.Feature.STRICT_DUPLICATE_DETECTION)
        .enable(DeserializationFeature.FAIL_ON_TRAILING_TOKENS)
    private val table=mapper.readTree(schema)
    private data class Rule(val sections: String,val count: Int)
    private val rules=table["fields"].fields().asSequence().associate { (key,v)->
        key to Rule(v[0].textValue(),v[1].intValue())
    }
    private val metrics=table["metrics"].map { it[0].intValue() to it[1].textValue() }
    private val sections=setOf(1,2,3,4,5,6,9)
    private val required=setOf("date","count","protection","consent","discomfort","testState")
    private val optionalText=mapOf("category" to 64,"anonymousTag" to 48,"symptoms" to 500,
        "medicationNote" to 500,"summary" to 1000)
    private val optional=optionalText.keys+setOf("testedOn","followUp","durationMinutes")
    private val allowed=required+optional+setOf("section","details")
    private val answers=setOf("yes","no","unknown","notRecorded")
    private val testStates=setOf("notTested","pending","unknown","negative","positive","inconclusive")
    private val dateShape=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}")
    private val timeShape=Regex("(?:[01][0-9]|2[0-3]):[0-5][0-9]")
    private val decimal=Regex("[0-9]+(?:\\.[0-9]+)?")

    init {
        check(rules.size==29 && metrics.size==29)
    }

    // Rust char::is_whitespace is Unicode White_Space, not JS trim() or a
    // platform locale. UTF-16 surrogate fragments are not Unicode scalar values.
    private fun whitespace(cp: Int)=cp in 0x9..0xd || cp==0x20 || cp==0x85 || cp==0xa0 ||
        cp==0x1680 || cp in 0x2000..0x200a || cp==0x2028 || cp==0x2029 ||
        cp==0x202f || cp==0x205f || cp==0x3000
    private fun textOk(s: String,max: Int): Boolean {
        if(s.isEmpty() || s.contains('\u0000') || s.codePointCount(0,s.length)>max) return false
        var nonblank=false
        var i=0
        while(i<s.length) {
            val c=s[i]
            if(c.isHighSurrogate() && (i+1==s.length || !s[i+1].isLowSurrogate())) return false
            if(c.isLowSurrogate())return false
            val cp=s.codePointAt(i)
            if(!whitespace(cp)) nonblank=true
            i+=Character.charCount(cp)
        }
        return nonblank
    }
    private fun localDate(s: String): LocalDate {
        require(dateShape.matches(s) && !s.startsWith("0000"))
        return LocalDate.parse(s).also { require(it.toString()==s) }
    }
    private fun integer(n:JsonNode?,max:Long,min:Long): Boolean =
        n!=null && n.isIntegralNumber && n.canConvertToLong() && n.longValue() in min..max

    fun validate(raw: ByteArray, mode: String, contract: String): ObjectNode? {
        if(contract!="b2-desktop-event-v15/1" || mode !in setOf("new","legacy-fixture-read") ||
            raw.size>16*1024) return null
        return try {
            val utf8=Charsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
                .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(raw)).toString()
            // Rust serde rejects the lexical integer -0 for the unsigned Event
            // fields; Jackson's tree alone normalizes it to 0. Do not lose the
            // distinction. Check numeric tokens before tree normalization, not
            // text strings such as a user's literal "-0" note.
            mapper.factory.createParser(utf8).use { tokens ->
                while(tokens.nextToken()!=null) {
                    require(tokens.currentToken()!=JsonToken.VALUE_NUMBER_INT || tokens.text!="-0")
                }
            }
            val parsed=mapper.readTree(utf8)
            require(parsed is ObjectNode)
            require(parsed.fieldNames().asSequence().all { it in allowed } &&
                required.all { parsed.has(it) && !parsed[it].isNull })
            val sectionNode=parsed.get("section")
            require(sectionNode!=null || mode=="legacy-fixture-read")
            require(sectionNode==null || integer(sectionNode,255,0))
            val section=sectionNode?.intValue()?:1
            require(section in sections)
            val details=parsed.get("details")?:mapper.createObjectNode()
            require(details.isObject)
            require(detailsValid(section,details))
            require(parsed["date"].isTextual && integer(parsed["count"],65535,1))
            val start=localDate(parsed["date"].textValue())
            require(start<=today)
            for(k in listOf("protection","consent","discomfort")) {
                require(parsed[k].isTextual && parsed[k].textValue() in answers)
            }
            require(parsed["testState"].isTextual && parsed["testState"].textValue() in testStates)
            val tested=parsed["testedOn"]?.takeUnless { it.isNull }
            if(tested!=null) {
                require(tested.isTextual)
                val d=localDate(tested.textValue())
                require(d>=start && d<=today && parsed["testState"].textValue()!="notTested")
            }
            val follow=parsed["followUp"]?.takeUnless { it.isNull }
            if(follow!=null) {
                require(follow.isTextual && localDate(follow.textValue())>=start)
            }
            val duration=parsed["durationMinutes"]
            require(duration==null || duration.isNull || integer(duration,4294967295L,0))
            for((key,max) in optionalText) {
                val value=parsed[key]
                require(value==null || value.isNull || (value.isTextual && textOk(value.textValue(),max)))
            }
            // This is an in-memory test projection of serde defaults, not a
            // persisted migration or a new wire encoding.
            val result=parsed.deepCopy()
            result.put("section",section)
            result.set<JsonNode>("details",details)
            for(key in optional) if(!result.has(key)) result.putNull(key)
            result
        } catch (_: JsonProcessingException) { null }
          catch (_: CharacterCodingException) { null }
          catch (_: DateTimeException) { null }
          catch (_: IllegalArgumentException) { null }
    }

    private fun detailsValid(section: Int,d: JsonNode): Boolean {
        for((key,node) in d.fields().asSequence()) {
            val rule=rules[key]?:return false
            if(!rule.sections.contains(section.toString()) || !node.isTextual) return false
            val v=node.textValue()
            if(!textOk(v,if(key=="links")3000 else 1000)) return false
            if(rule.count>0) {
                val items=v.split(',')
                if(items.any { t -> (1..rule.count).none { it.toString()==t } } ||
                    items.toSet().size!=items.size || (items.size>1 && key !in setOf("ways","signs"))) return false
            }
        }
        fun get(k:String)=d[k]?.textValue()?:""
        if(get("time").isNotEmpty() && !timeShape.matches(get("time")))return false
        if(section!=9)return true
        if(get("profile")!="1")return get("profile").isNotEmpty() &&
            listOf("metric","reading","custom","unit").all { get(it).isEmpty() }
        val reading=get("reading")
        if(reading.length>24 || !decimal.matches(reading) || get("source").isEmpty()) return false
        if(get("anatomy")=="3")return get("custom").isNotEmpty() && get("unit").isNotEmpty() && get("metric").isEmpty()
        return metrics.withIndex().any { (i,m)->
            get("metric")== (i+1).toString() && get("anatomy")==m.first.toString() &&
                (m.second!="mL" || get("source")=="3")
        } && get("custom").isEmpty() && get("unit").isEmpty()
    }

    fun projectValue(record: ObjectNode,key: String): JsonNode? {
        // Derive presentation unit without modifying any original details field.
        if(key=="unit") {
            val d=record["details"]
            val standard=metrics.withIndex().firstOrNull { (i,_) -> d.path("metric").asText()==(i+1).toString() }
            val unit=standard?.value?.second ?: listOf("","mm","cm","mL","°").getOrNull(d.path("unit").asText().toIntOrNull()?:0).orEmpty()
            return mapper.nodeFactory.textNode(unit)
        }
        return record[key]?:record["details"].get(key)
    }

    private fun ObjectNode.putExact(name: String,value: Long) {
        if(value in Int.MIN_VALUE.toLong()..Int.MAX_VALUE.toLong()) put(name,value.toInt()) else put(name,value)
    }
    private fun exactNumber(value:Long): JsonNode=if(value in Int.MIN_VALUE.toLong()..Int.MAX_VALUE.toLong())
        mapper.nodeFactory.numberNode(value.toInt()) else mapper.nodeFactory.numberNode(value)
    private fun fixed1(value: Double) = BigDecimal(value).setScale(1,RoundingMode.HALF_UP).toPlainString()

    /**
     * Synthetic projection only. Input is explicit already-active fixture rows;
     * no book/history, persistence, grant, query or transport is implemented.
     */
    fun statistics(rows: JsonNode, from: String, to: String): ObjectNode {
        require(rows.isArray && rows.size()<=1000)
        require(localDate(from)<=localDate(to))
        val records=rows.map { validate(mapper.writeValueAsBytes(it),"new","b2-desktop-event-v15/1")
            ?:error("invalid synthetic projection fixture") }
        fun day(r:JsonNode)=r["date"].textValue()
        fun section(r:JsonNode)=r["section"].intValue()
        fun count(r:JsonNode)=r["count"].longValue()
        val selected=records.filter { day(it) in from..to }
        val life=selected.filter { section(it)==1 }
        val timed=life.filter { !it["durationMinutes"].isNull }
        val minutes=timed.sumOf { it["durationMinutes"].longValue() }
        val yes=life.filter { it["protection"].asText()=="yes" }.sumOf(::count)
        val no=life.filter { it["protection"].asText()=="no" }.sumOf(::count)
        val byDay=linkedMapOf<String,Long>()
        for(r in life) byDay[day(r)]=(byDay[day(r)]?:0)+count(r)
        val events=mutableListOf<ObjectNode>()
        for(r in records) {
            val state=r["testState"].asText()
            val tested=r["testedOn"].asText("")
            val note=r["medicationNote"].asText("")
            if(section(r)==4 || state!="notTested") events+=mapper.createObjectNode()
                .put("date",tested.ifEmpty { day(r) }).put("kind",4).put("value",state)
            if(section(r)==6 || note.isNotEmpty()) events+=mapper.createObjectNode()
                .put("date",day(r)).put("kind",6).put("value",note)
        }
        val output=mapper.createObjectNode()
        val e=output.putArray("events")
        events.filter { it["date"].asText() in from..to }.sortedByDescending { it["date"].asText() }.forEach { e.add(it) }
        val calendar=output.putArray("calendar")
        for((day,n) in byDay) calendar.addArray().add(day).add(exactNumber(n))
        val values=output.putObject("values")
        values.putExact("count",life.sumOf(::count))
        if(timed.isEmpty()) { values.put("total","—");values.put("mean","—") }
        else {values.putExact("total",minutes);values.put("mean",fixed1(minutes.toDouble()/timed.sumOf(::count)))}
        values.putExact("protected",yes);values.putExact("unprotected",no)
        values.put("coverage",if(yes+no==0L) "—" else fixed1(100.0*yes/(yes+no))+"%")
        val discomfort=life.filter { it["discomfort"].asText()=="yes" }.sumOf(::count)+
            selected.count { r->section(r)==2 && (r["discomfort"].asText()=="yes" ||
                r["details"].path("signs").asText().isNotEmpty() || r["details"].path("comfort").asText()=="3") }
        values.putExact("discomfort",discomfort)
        return output
    }
}
