package org.healthdesk.source

internal object Xingzhe : OfficialApi {
    override fun read(checkpoint: String?, continuation: String?) = Fault.UNAVAILABLE
}
internal object IGPSport : OfficialApi {
    override fun read(checkpoint: String?, continuation: String?) = Fault.UNAVAILABLE
}

/** Keep ambiguous values out of typed streams, including lexical zero. */
internal data class UnverifiedFields(val speed: String?, val calories: String?,
    val maxSpeed: String? = null, val distance: String? = null) {
    fun valid() = listOfNotNull(speed,calories,maxSpeed,distance).all { it.matches(Regex("-?[0-9]{1,12}([.][0-9]{1,16})?")) }
    override fun toString() = "UnverifiedFields"
}

// A trusted synthetic observation. No URL, vendor JSON, token or claimed real API schema.
internal data class ActivityFixture(val observed: Permit, val issuer: String, val id: String,
    val version: Long?, val sport: Sport, val window: Interval, val zone: String,
    val startOffset: String, val endOffset: String, val metres: String?, val unverified: UnverifiedFields?) {
    override fun toString() = "ActivityFixture"
}

internal sealed interface SportProof {
    val ticket: ReadTicket
    val page: VerifiedPage
}
private class ActivityProof(override val ticket: ReadTicket, override val page: VerifiedPage) : SportProof

internal fun activityPage(ticket: ReadTicket, observed: ReadContext, offset: Int, items: List<ActivityFixture>,
    nextOffset: Int?): VerifiedReply {
    val p = observed.permit
    if (observed != ticket.context || p.source.provider != "xingzhe" || p.source.transport != Transport.API ||
        observed.operation != ReadOperation.BASELINE || observed.checkpoint != null || p.rights != Capability(Metric.EXERCISE) ||
        items.size > 100 || offset !in 0..6300 || observed.continuation != offset.takeIf { it > 0 }?.toString() ||
        (nextOffset != null && (items.isEmpty() || nextOffset != offset + items.size || nextOffset > 6300)))
        return VerifiedReply(ticket,observed,VerifiedFailure(Fault.INVALID_SOURCE))

    val rows = items.map { item ->
        val distance = item.metres?.let { Reading(Field.DISTANCE,it,"m",Statistic.CUMULATIVE) }
        val session = ExerciseSession(item.sport,item.window,item.zone,item.startOffset,item.endOffset,
            distance=distance,unverified=item.unverified)
        VerifiedRow(item.observed,item.issuer,Change(item.issuer,item.id,"xingzhe",item.version,session))
    }
    val page = VerifiedPage(rows.frozen(),continuation=nextOffset?.toString())
    return VerifiedReply(ticket,observed,page,ActivityProof(ticket,page))
}
