package org.healthdesk.source

// Synthetic verifier evidence only. No parser, paths, URIs or actual CRC implementation.
internal class DecodedFixtureData private constructor(override val ticket: ReadTicket,
    override val page: VerifiedPage, override val digest: String) : SelectedBytesProof {
    companion object {
        fun verify(ticket: ReadTicket, selected: String?, bytes: ByteArray, decoded: DecodedFixture): DecodedFixtureData? {
            val p = ticket.context.permit
            if (ticket.context.operation != ReadOperation.FILE || p.source.provider != "FIT-fixture" ||
                selected == null || selected != ticket.context.selectedDigest || bytes.size !in 1..4_194_304 || decoded.consumed != bytes.size ||
                decoded.rows.size !in 1..100 || !decoded.crcValid || selected != decoded.digest ||
                fileDigest(bytes) != selected) return null
            val rows = decoded.rows.map {
                if (it.origin != selected || it.body !is ExerciseSession) return null
                VerifiedRow(p,selected,it)
            }
            return DecodedFixtureData(ticket,VerifiedPage(rows.frozen()),selected)
        }
    }
}

internal data class DecodedFixture(val digest: String, val consumed: Int, val crcValid: Boolean,
    val rows: List<Change>) {
    override fun toString() = "DecodedFixture"
}

internal fun fileFixture(ticket: ReadTicket, selected: String?, bytes: ByteArray, decoded: DecodedFixture): VerifiedReply {
    val verified = DecodedFixtureData.verify(ticket,selected,bytes,decoded)
    return VerifiedReply(ticket,ticket.context,verified?.page ?: VerifiedFailure(Fault.INVALID_SOURCE),verified)
}
