package org.healthdesk.source

import java.io.File
import java.time.Instant
import java.time.ZoneOffset

/** Frozen input comparison only: no new parser, filing, authority, exchange or persistence. */
private fun sameExactUtc(at: Instant, offset: Int?, type: TimeEvidenceKindV1): SourceMomentV1 =
    requireNotNull(SourceMomentV1.of(at, offset, null)).also {
        check(it.kind == type && it.utc == at && it.originalOffsetSeconds == offset && it.originalZoneId == null)
    }

private data class Loaded(val reader: Reader, val port: BoundPort, val sample: ExerciseSummary, val change: Change)
private fun readOne(bytes: ByteArray, permit: Permit, owner: Owner, commits: MutableList<Commit>, expect: Status): Loaded? {
    val digest = fileDigest(bytes)
    val reader = testReader(permit, owner)
    val first = commits.size
    val port = BoundPort.synthetic(owner, permit, "sd01-witness-v1", setOf(digest),
        setOf(ReadOperation.FILE), bindIssued, bindExpiry, {bindIssued}) { t -> selectedFile(t,digest,bytes) }
    check(reader.bound(port)==expect)
    if (expect!=Status.STAGED) {
        check(commits.size==first && reader.view()==null && reader.snapshot().phase==Phase.REVIEW_REQUIRED)
        return null
    }
    val sample=reader.view()!!.single()
    check(sample.original.origin==digest && sample.original.id=="session-0" && commits.size==first+1)
    check(commits.last().rows.single()==sample.original)
    check(reader.bound(port)==Status.UNCHANGED && commits.size==first+1)
    return Loaded(reader,port,sample.value as ExerciseSummary,sample.original)
}

fun main(args: Array<String>) {
    val generated = File(args[0])
    val facts = File(args[1])
    val base = generated.resolve("base.fit").readBytes()
    val legacy = generated.resolve("legacy.fit").readBytes()
    val terminal = generated.resolve("terminal.fit").readBytes()
    val b=decodeFit(base);val l=decodeFit(legacy);val t=decodeFit(terminal)

    // SD01's canonical Z/Z is the parser's UTC representation, not original local offset/IANA.
    for (s in listOf(b,t)) {
        check(s.zone=="UTC" && s.startOffset=="Z" && s.endOffset=="Z")
        check(s.window.start==bindFrom && s.window.end==bindFrom.plusSeconds(59))
        for (at in listOf(s.window.start,s.window.end)+s.samples.map { it.at }) {
            val e=sameExactUtc(at,null,TimeEvidenceKindV1.UTC_ONLY)
            check(SourceMomentV1.of(at,null,"UTC")==null)
            // Supplying UTC/0 yields a different evidence shape. It is not provenance inferred from FIT.
            check(SourceMomentV1.of(at,0,"UTC")?.kind==TimeEvidenceKindV1.IANA_AND_OFFSET)
            check(e!=SourceMomentV1.of(at,0,"UTC"))
        }
    }
    check(facts.resolve("base.facts").readLines().first()=="v1 CYCLING 1796083200000 1796083259000 Z Z 56500")
    println("PASS new FIT UTC_ONLY source clock; desktop canonical UTC representation not original zone/offset")

    // Actual XML source contains explicit +08:00. Never substitute an IANA zone.
    val run=decodeSportXml(generated.resolve("run.tcx").readBytes(),SportFormat.TCX)
    val walk=decodeSportXml(generated.resolve("walk.gpx").readBytes(),SportFormat.GPX)
    for (s in listOf(run,walk)) {
        check(s.startOffset=="+08:00" && s.endOffset=="+08:00" && s.zone=="+08:00")
        check(s.window.start==bindFrom && s.window.end==bindFrom.plusSeconds(59))
        for (at in listOf(s.window.start,s.window.end)+s.samples.map{it.at})
            sameExactUtc(at,ZoneOffset.of(s.startOffset).totalSeconds,TimeEvidenceKindV1.OFFSET_ONLY)
    }
    check(facts.resolve("run.facts").readLines().first()=="v1 RUN 1796083200000 1796083259000 +08:00 +08:00 52000")
    check(facts.resolve("walk.facts").readLines().first()=="v1 WALK 1796083200000 1796083259000 +08:00 +08:00 -")
    println("PASS new TCX/GPX OFFSET_ONLY source clock; desktop XML expected only, Rust XML parser not implemented")

    // Closing observation is retained but not counted in half-open window/lap membership.
    val p0=b.samples.single { it.reading.field==Field.POWER }
    val p1=t.samples.single { it.reading.field==Field.POWER }
    check(p0.reading.raw=="0" && p0.at in b.window && p0.at in b.laps.last())
    check(p1.reading.raw=="0" && p1.at==t.window.end && p1.at !in t.window && t.laps.none { p1.at in it })
    check(b.samples.filter { it.at in b.window && it.reading.field==Field.POWER }.size==1)
    check(t.samples.filter { it.at in t.window && it.reading.field==Field.POWER }.isEmpty())
    check(b.samples.first().reading.raw==null && b.samples[1].reading.raw=="120")
    check(facts.resolve("terminal.facts").readLines().last()=="point 59000 POWER 0 W 0 W INSTANT SOURCE")
    // XML segment endpoints/gaps remain retained but lie outside half-open segments.
    check(run.segments.size==3 && run.samples.size==6)
    check(run.samples.count { o -> run.segments.any { o.at in it } }==3)
    check(walk.segments.size==2 && walk.samples.size==3)
    check(walk.samples.count { o -> walk.segments.any { o.at in it } }==2)
    println("PASS new half-open membership: terminal power not a zero aggregate; XML closing observations not segment interior")

    // Same bytes-derived facts are not the same selected source identity; replay is unchanged only
    // within its bound single-file reader. A UI cannot collapse two same-provider readers by guessing.
    check(b==l && fileDigest(base)!=fileDigest(legacy))
    val p=sportPermit("FIT",Transport.FILE)
    val commits=mutableListOf<Commit>()
    val owner=Owner.synthetic { commits.add(it);CommitOutcome.COMMITTED }
    val a=readOne(base,p,owner,commits,Status.STAGED)!!
    val other=readOne(legacy,p,owner,commits,Status.STAGED)!!
    check(a.change.origin!=other.change.origin && a.change.id==other.change.id && a.change.body==other.change.body)
    check(commits.size==2 && select(listOf(a.reader,other.reader),p.source)==null)
    check(a.sample.active==null && other.sample.active==null && a.sample.session.timer?.toMillis()==56500L)
    check(a.sample.session.distance!!.raw=="123456" && a.sample.session.distance.unit=="cm" &&
        a.sample.session.distance.exactAmount==("123456".toBigDecimal() to 100) &&
        a.sample.session.distance.amount!!.toPlainString()=="1234.56")
    println("PASS new distinct-byte same-fact selected sources remain distinct; explicit selection ambiguous, no active time inferred")

    // Original U07 endpoint REVIEW guard with the exact FIT terminal fixture (not altered XML).
    val exactEnd=p.copy(until=bindFrom.plusSeconds(59))
    readOne(base,exactEnd,owner,commits,Status.STAGED)
    val before=commits.size
    check(readOne(terminal,exactEnd,owner,commits,Status.REVIEW_REQUIRED)==null)
    check(commits.size==before)
    println("PASS new FIT exact grant boundary: base admitted but terminal endpoint returns REVIEW_REQUIRED, no commit")
    println("PASS 5 independent synthetic source/time/identity/boundary witness groups")
}
