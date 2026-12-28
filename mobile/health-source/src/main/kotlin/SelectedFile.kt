package org.healthdesk.source

/** Only the parser can pair the exact frozen page with its ticket and selected byte digest. */
internal class ParsedFile private constructor(override val ticket: ReadTicket, override val page: VerifiedPage,
    override val digest: String) : SelectedBytesProof {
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

/** A trusted, bounded decoder maps one selected file to immutable local facts.
 * No generic file format is implemented here; native adapters must verify their own grammar
 * and stable locators. Origin is constructed from the actual bytes, never supplied by decoder.
 */
internal class FileRecord(val locator: String, val body: Body)
internal class ParsedRecordFile private constructor(
    override val ticket: ReadTicket, override val page: VerifiedPage, override val digest: String
) : SelectedBytesProof {
    companion object {
        fun parse(ticket: ReadTicket, input: ByteArray, decode: (ByteArray) -> List<FileRecord>): ParsedRecordFile {
            val ctx = ticket.context
            val p = ctx.permit
            val selected = requireNotNull(ctx.selectedDigest)
            require(ctx.operation == ReadOperation.FILE && p.source.transport == Transport.FILE &&
                p.rights.metric != Metric.EXERCISE && p.rights == Capability(p.rights.metric) &&
                ctx.checkpoint == null && ctx.continuation == null && input.size in 1..4_194_304)
            val bytes = input.copyOf()
            require(fileDigest(bytes) == selected)
            val records = decode(bytes)
            require(fileDigest(bytes) == selected && records.size <= 100)
            val locators = mutableSetOf<String>()
            val rows = records.map { r ->
                require(validId(r.locator) && locators.add(r.locator) && r.body != Delete && r.body !is ExerciseSession)
                val row = requireNotNull(Change(selected,r.locator,null,null,r.body).freeze())
                VerifiedRow(p,selected,row)
            }
            return ParsedRecordFile(ticket,VerifiedPage(rows.frozen()),selected)
        }
    }
}
internal fun selectedRecordFile(ticket: ReadTicket, bytes: ByteArray, decode: (ByteArray) -> List<FileRecord>): VerifiedReply = try {
    val proof = ParsedRecordFile.parse(ticket,bytes,decode)
    VerifiedReply(ticket,ticket.context,proof.page,proof)
} catch (_: IllegalArgumentException) {
    VerifiedReply(ticket,ticket.context,VerifiedFailure(Fault.INVALID_SOURCE))
}
