package org.healthdesk.source

/** Only the parser can pair the exact frozen page with its ticket and selected byte digest. */
internal class ParsedFile private constructor(override val ticket: ReadTicket, override val page: VerifiedPage,
    val digest: String) : SportProof {
    companion object {
        fun parse(ticket: ReadTicket, selected: String?, input: ByteArray): ParsedFile {
            val ctx = ticket.context
            val p = ctx.permit
            require(ctx.operation == ReadOperation.FILE && p.source.transport == Transport.FILE &&
                p.rights == Capability(Metric.EXERCISE) && ctx.checkpoint == null && ctx.continuation == null)
            require(input.size in 1..4_194_304 && selected != null && selected == ctx.selectedDigest)
            val bytes = input.copyOf()
            require(fileDigest(bytes) == selected)
            val format = SportFormat.valueOf(p.source.provider)
            val session = when (format) {
                SportFormat.FIT -> decodeFit(bytes)
                SportFormat.TCX, SportFormat.GPX -> decodeSportXml(bytes,format)
            }
            val change = Change(selected,"session-0",format.name,null,requireNotNull(session.snapshot()))
            return ParsedFile(ticket,VerifiedPage(listOf(VerifiedRow(p,selected,change))),selected)
        }
    }
}

internal fun selectedFile(ticket: ReadTicket, selected: String?, bytes: ByteArray): VerifiedReply = try {
    val proof = ParsedFile.parse(ticket,selected,bytes)
    VerifiedReply(ticket,ticket.context,proof.page,proof)
} catch (_: IllegalArgumentException) {
    VerifiedReply(ticket,ticket.context,VerifiedFailure(Fault.INVALID_SOURCE))
}
