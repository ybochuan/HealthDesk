package org.healthdesk.source

import com.fasterxml.jackson.core.JsonFactoryBuilder
import com.fasterxml.jackson.core.JsonParser
import com.fasterxml.jackson.core.JsonToken.*
import com.fasterxml.jackson.core.StreamReadConstraints
import com.fasterxml.jackson.core.StreamReadFeature
import java.time.Instant

internal data class CloudEvidence(val digest: String, val uuid: String?, val durationSeconds: Long?) {
    override fun toString() = "CloudEvidence"
}

private class JsonProof(override val ticket: ReadTicket, override val page: VerifiedPage) : SportProof
internal fun SportProof.isJsonProof() = this is JsonProof

private val factory = JsonFactoryBuilder()
    .enable(StreamReadFeature.STRICT_DUPLICATE_DETECTION)
    .disable(StreamReadFeature.INCLUDE_SOURCE_IN_LOCATION)
    .streamReadConstraints(StreamReadConstraints.builder().maxNestingDepth(4).maxStringLength(512)
        .maxNumberLength(32).maxNameLength(32).build()).build()
private val uuidPattern = Regex("[a-f0-9]{8}(-[a-f0-9]{4}){3}-[a-f0-9]{12}")
private val unsigned = Regex("(0|[1-9][0-9]{0,15})([.][0-9]{1,16})?")
private val signed = Regex("-?(0|[1-9][0-9]{0,15})([.][0-9]{1,16})?")

private fun JsonParser.string(): String {
    require(currentToken()==VALUE_STRING)
    return text.also { s -> require(s.length <= 512 && s.none { it.isISOControl() || it.isSurrogate() }) }
}
private fun JsonParser.integer(): Long {
    require(currentToken()==VALUE_NUMBER_INT && text.length<=16 && text.first()!='-')
    return text.toLong()
}
private fun JsonParser.decimal(): String {
    require(currentToken()==VALUE_NUMBER_INT || currentToken()==VALUE_NUMBER_FLOAT)
    return text.also { require(unsigned.matches(it)) }
}
private fun JsonParser.fields(consume: (String)->Unit) {
    require(currentToken()==START_OBJECT)
    while (nextToken()!=END_OBJECT) {
        require(currentToken()==FIELD_NAME)
        val name = currentName()
        require(nextToken()!=null)
        consume(name)
    }
}

private fun JsonParser.activity(p: Permit, issuer: String, digest: String, detail: Long?): VerifiedRow {
    var id: Long? = null
    var uuid: String? = null
    var start: Instant? = null
    var end: Instant? = null
    var sport: Sport? = null
    var metres: String? = null
    var seconds: Long? = null
    var avg: String? = null
    var max: String? = null
    var calories: String? = null
    fields { name ->
        when (name) {
            "id" -> id = integer().also { require(it>0) }
            "uuid" -> uuid = string().also { require(uuidPattern.matches(it)) }
            "start_time" -> start = Instant.ofEpochMilli(integer())
            "end_time" -> end = Instant.ofEpochMilli(integer())
            "distance" -> metres = decimal()
            "sport" -> sport = when (integer()) {
                1L -> Sport.HIKE
                2L -> Sport.RUN
                3L -> Sport.CYCLING
                else -> throw IllegalArgumentException()
            }
            "title","detail" -> if (currentToken()!=VALUE_NULL) string()
            // Public detail envelope fields: validate type/size, then discard. A body
            // user_id is never a proof of account binding; thumbnail is never followed.
            "user_id" -> { require(detail!=null); require(integer()>0) }
            "device_name","upload_time","thumbnail" -> {
                require(detail!=null)
                if (currentToken()!=VALUE_NULL) string()
            }
            "elevation_gain","elevation_loss","max_cadence","avg_cadence","max_grade","min_grade",
            "max_heart_rate","avg_heart_rate","max_power","avg_power","power_ftp","power_np",
            "power_if","power_tss","power_vi","min_alt","max_alt" -> {
                require(detail!=null)
                if (currentToken()!=VALUE_NULL) {
                    require(currentToken()==VALUE_NUMBER_INT || currentToken()==VALUE_NUMBER_FLOAT)
                    require(signed.matches(text)) // discard; no unverified unit inference
                }
            }
            // Public example shows empty weather; no reviewed nonempty weather schema.
            "weather" -> { require(detail!=null && currentToken()==START_ARRAY && nextToken()==END_ARRAY) }
            "duration" -> { require(detail!=null); seconds=integer() }
            "avg_speed","max_speed","calories" -> {
                require(detail!=null)
                val value = if (currentToken()==VALUE_NULL) null else decimal()
                when (name) {
                    "avg_speed" -> avg=value
                    "max_speed" -> max=value
                    else -> calories=value
                }
            }
            else -> throw IllegalArgumentException()
        }
    }
    val key = requireNotNull(id)
    require(if (detail==null) uuid!=null else detail==key)
    val span = Interval(requireNotNull(start),requireNotNull(end))
    require(span.start > p.from && span.end <= p.until && span.start < span.end)
    require(seconds?.let { it <= span.duration.seconds } != false)
    val raw = requireNotNull(metres)
    val zero = raw.toBigDecimal().signum()==0
    val distance = if (zero) null else Reading(Field.DISTANCE,raw,"m",Statistic.CUMULATIVE)
    val session = ExerciseSession(requireNotNull(sport),span,"UTC","Z","Z",distance,
        unverified=UnverifiedFields(avg,calories,max,raw.takeIf { zero }),cloud=CloudEvidence(digest,uuid,seconds))
    return VerifiedRow(p,issuer,Change(issuer,key.toString(),"xingzhe",null,session))
}

private fun JsonParser.readPage(p: Permit, issuer: String, digest: String, offset: Int,
    continuation: String?, detail: Long?): VerifiedPage {
    val rows = mutableListOf<VerifiedRow>()
    nextToken()
    if (detail!=null) {
        require(offset==0 && continuation==null)
        var success = false
        fields {
            when (it) {
                "code" -> success = integer()==0L
                "msg" -> string() // bounded, ignored; only code determines success
                "data" -> rows.add(activity(p,issuer,digest,detail))
                else -> throw IllegalArgumentException()
            }
        }
        require(success && rows.size==1 && nextToken()==null)
        return VerifiedPage(rows.frozen())
    }
    var count = -1L
    var next: Boolean? = null
    var previous: Boolean? = null
    var found = false
    fields { name ->
        when (name) {
            "count" -> count=integer()
            "previous","next" -> {
                // Presence only. Never interpret or follow a server-supplied URL.
                val present = currentToken()!=VALUE_NULL
                if (present) require(string().isNotBlank())
                if (name=="next") next=present else previous=present
            }
            "results" -> {
                require(currentToken()==START_ARRAY)
                found=true
                while (nextToken()!=END_ARRAY) {
                    require(rows.size<100)
                    rows.add(activity(p,issuer,digest,null))
                }
            }
            else -> throw IllegalArgumentException()
        }
    }
    require(nextToken()==null && found && count in 0..6400 && offset in 0..6300)
    require(continuation == (if (offset==0) null else "$offset:$count"))
    val position = offset + rows.size
    require(position<=count && (rows.isNotEmpty() || count==0L))
    require(previous==(offset>0) && next==(position<count))
    require(rows.distinctBy { it.change.id }.size==rows.size &&
        rows.distinctBy { (it.change.body as ExerciseSession).cloud!!.uuid }.size==rows.size)
    val cursor = if (position<count) {
        require(position<=6300)
        "$position:$count"
    } else null
    return VerifiedPage(rows.frozen(),continuation=cursor)
}

/** Observations come from the synthetic owner, never from JSON. */
internal fun xingzheJson(ticket: ReadTicket, original: ReadTicket, observed: ReadContext, issuer: String,
    offset: Int, detailId: Long?, digest: String, input: ByteArray): VerifiedReply {
    fun invalid() = VerifiedReply(ticket,observed,VerifiedFailure(Fault.INVALID_SOURCE))
    val p = observed.permit
    val version = if (detailId==null) "xingzhe-list-v1" else "xingzhe-detail-v1"
    if (ticket !== original || ticket.context != observed || observed.version!=version ||
        observed.operation!=ReadOperation.BASELINE || observed.checkpoint!=null || p.source.provider!="xingzhe" ||
        p.source.transport!=Transport.API || p.rights!=Capability(Metric.EXERCISE) || input.size !in 1..65536)
        return invalid()
    val bytes = input.copyOf()
    if (fileDigest(bytes)!=digest) return invalid()
    return try {
        val page = factory.createParser(bytes.decodeToString(throwOnInvalidSequence=true)).use {
            it.readPage(p,issuer,digest,offset,observed.continuation,detailId)
        }
        VerifiedReply(ticket,observed,page,JsonProof(ticket,page))
    } catch (_: java.io.IOException) {
        invalid()
    } catch (_: IllegalArgumentException) {
        invalid()
    }
}
