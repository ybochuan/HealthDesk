package exchange.bridge

import exchange.*
import org.healthdesk.contract.*
import org.healthdesk.preview.sdkComparableVersion
import org.healthdesk.preview.sdkStepIndex
import java.io.File
import java.time.Instant
import java.time.LocalDate

/** Fixture-only orchestration. Actual MemberGate and verified adapter must own
 * real reads; this function does not issue authority or access a database. */
internal fun <T> sourceAfterScope(expected:ReadScope,live:ReadScope?,permission:Boolean,owner:String?,read:()->T):T? {
    if (expected.capture != Capture.SYSTEM || expected.lease.mode != Mode.SELF ||
        !expected.accepts(live,permission,owner)) return null
    return read()
}

private fun ts(s:String)=Instant.parse(s)
private val from=ts("2026-12-26T00:00:00Z")
private val until=ts("2026-12-28T12:00:00Z")
private fun fixtureRows(root:File):Map<String,Map<String,String>> =
    listOf("golden.tsv","negative.tsv").flatMap { name ->
        val lines=File(root,name).readLines(); val h=lines.first().split('\t')
        lines.drop(1).map { line -> line.split('\t').let { h.zip(it).toMap() } }
    }.associateBy { it.getValue("case") }

fun main(args:Array<String>) {
    require(args.size==2)
    val rows=fixtureRows(File(args[0]))
    val fixtures=File(args[1])
    fun row(name:String)=rows.getValue(name)
    fun decision(r:Map<String,String>)=evaluate(r,null,fixtureGrant(r.getValue("grant")))
    val lease=SpaceLease("member-A","A",1,Mode.SELF)
    val own=ReadScope(lease,Capture.SYSTEM,"phone-A")
    var count=0
    var passed=0; var failed=0
    fun test(name:String, f:()->Unit) {
        try { f(); println("PASS "+name); passed++ } catch (e:Exception) { println("FAIL "+name+" "+e.javaClass.simpleName); failed++ }
    }
    test("scope gate permits only one synthetic SELF read") {
        check(sourceAfterScope(own,own,true,"member-A") { ++count }==1)
        check(count==1)
    }
    test("scope gate refuses stale/foreign/withdrawn/delegate/manual before callback") {
        count=0
        val alt=own.copy(lease=lease.copy(epoch=2))
        val delegate=own.copy(lease=lease.copy(mode=Mode.DELEGATE))
        val manual=own.copy(capture=Capture.MANUAL)
        val rejected=listOf(
            sourceAfterScope(own,null,true,"member-A"){ ++count },
            sourceAfterScope(own,alt,true,"member-A"){ ++count },
            sourceAfterScope(own,own.copy(sourceInstance="phone-B"),true,"member-A"){ ++count },
            sourceAfterScope(own,own,false,"member-A"){ ++count },
            sourceAfterScope(own,own,true,"other"){ ++count },
            sourceAfterScope(delegate,delegate,true,"member-A"){ ++count },
            sourceAfterScope(manual,manual,true,"member-A"){ ++count })
        check(rejected.all { it==null } && count==0)
    }
    test("frozen SDK version missing client remains unproven, no replacement") {
        check(sdkComparableVersion(null,4)==null&&sdkComparableVersion("",4)==null&&sdkComparableVersion("c1",0)==null)
        check(sdkComparableVersion("c1",1)==1L)
        val missing=row("weight-offset-only")+("rev" to "-")+("client" to "-")
        check(decision(missing).local=="REVIEW" && !decision(missing).candidate)
    }
    test("frozen SDK reliable version outside wire precision not rounded") {
        val v=sdkComparableVersion("c1",Long.MAX_VALUE)
        check(v==Long.MAX_VALUE)
        val raw=row("weight-offset-only")+("rev" to v.toString())
        val d=decision(raw)
        check(d.local=="REVIEW"&&!d.wire&&!d.candidate&&raw["rev"]==Long.MAX_VALUE.toString())
    }
    test("weight synthetic evidence keeps original offset and unknown zone") {
        val r=row("weight-offset-only"); val d=decision(r)
        check(r["raw"]=="62001.0"&&r["unit"]=="g"&&r["offset"]=="28800"&&r["zone"]=="-")
        check(d.normalized=="62.0010"&&d.candidate&&d.result().split('|')[3]=="false")
    }
    test("frozen SDK clipped segment only time evidence, never count or day") {
        val t=ts("2026-12-28T00:00:00Z")
        val i=sdkStepIndex(from.minusSeconds(60),from.plusSeconds(1),from,until,t)
        check(i!=null && !i.keepRaw && i.start==from.toEpochMilli())
        check(sdkStepIndex(t,t.plusSeconds(1),from,until,t)==null)
        check(sdkStepIndex(from.plusNanos(1),from.plusNanos(500000),from,until,t)==null)
        check(sdkStepIndex(from.plusSeconds(1),from.plusSeconds(2),from,until,t)?.keepRaw==true)
        val gap=decision(row("steps-aggregate-gap"))
        check(gap.local=="REVIEW"&&!gap.wire&&!gap.candidate&&gap.normalized=="-")
    }
    val a=SleepMoment(ts("2026-12-26T22:00:00Z"),480,null)
    val b=SleepMoment(ts("2026-12-27T06:00:00Z"),480,null)
    test("frozen SleepRules offset-only valid without invented zone") {
        val v=SleepRules.evaluate(a,b,null) as SleepAssessment.Valid
        check(v.wakeDate==LocalDate.parse("2026-12-27")&&v.elapsedMillis==28800000L)
        check(v.stagedMillis==null&&v.netAsleepMillis==null)
        val r=row("sleep-offset-only");check(r["zone"]=="-"&&r["end_zone"]=="-")
        check(decision(r).normalized==v.elapsedMillis.toString())
    }
    test("frozen SleepRules missing wake date remains local review") {
        val v=SleepRules.evaluate(a,b.copy(offsetMinutes=null),null) as SleepAssessment.Valid
        // HcSleep.prepare marks Valid(wakeDate=null) for review.
        check(v.wakeDate==null&&decision(row("sleep-end-offset-missing")).local=="REVIEW")
    }
    test("frozen SleepRules rejects unmapped/overlapping/empty stages") {
        val deep=SleepStage("deep",a.instant,a.instant.plusSeconds(100))
        check(SleepRules.evaluate(a,b,listOf(deep.copy(kind="unmapped"))) is SleepAssessment.Review)
        check(SleepRules.evaluate(a,b,listOf(deep,deep.copy(kind="rem"))) is SleepAssessment.Review)
        check(SleepRules.evaluate(a,b,emptyList()) is SleepAssessment.Review)
        check(decision(row("sleep-unmapped-stage")).local=="REVIEW"&&decision(row("sleep-overlap-stage")).local=="REVIEW")
    }
    val day=DailyStepRules.window(LocalDate.parse("2026-12-27"),"Asia/Shanghai")!!
    val origin=StepOrigin("synthetic.writer",null,StepOriginKind.VENDOR_APP,1,day.zone)
    fun sample(value:Long?,presence:StepPresence,sources:List<StepOrigin>,complete:Boolean,rule:String=DailyStepRules.RULE)=
        StepSample(day.date,day.start,day.end,value,presence,"count",rule,complete,sources)
    test("frozen DailyStepRules platform origin priority unproved remains review") {
        val raw=sample(1234,StepPresence.VALUE,listOf(origin.copy(priority=0,zone=null)),false,DailyStepRules.PLATFORM_RULE)
        check(DailyStepRules.evaluate(raw,until)==DailyStepAssessment.Review("source-incomplete"))
        val d=decision(row("steps-sources-unverified"))
        check(d.local=="REVIEW"&&d.wire&&!d.candidate)
    }
    test("frozen DailyStepRules complete source proves literal zero only") {
        val v=DailyStepRules.evaluate(sample(0,StepPresence.VALUE,listOf(origin),true),until)
        check(v is DailyStepAssessment.Fact&&v.count==0L)
        check(decision(row("steps-zero")).normalized=="0")
    }
    test("frozen DailyStepRules explicit missing differs from no record") {
        val missing=DailyStepRules.evaluate(sample(null,StepPresence.EXPLICIT_MISSING,listOf(origin),true),until)
        val none=DailyStepRules.evaluate(sample(null,StepPresence.NO_RECORD,emptyList(),true),until)
        check(missing is DailyStepAssessment.Fact&&missing.count==null)
        check(none is DailyStepAssessment.NoRecord)
        check(decision(row("steps-null")).local=="REVIEW"&&!decision(row("steps-null")).candidate)
        check(decision(row("steps-no-record")).local=="SKIP")
    }
    test("frozen DailyStepRules rejects conflicting absence and provisional as daily fact") {
        check(DailyStepRules.evaluate(sample(9,StepPresence.NO_RECORD,emptyList(),true),until) is DailyStepAssessment.Review)
        val prefix=day.start.copy(instant=day.start.instant.plusSeconds(60))
        val provisional=sample(9,StepPresence.PROVISIONAL,listOf(origin),true).copy(end=prefix)
        check(DailyStepRules.evaluate(provisional,prefix.instant) is DailyStepAssessment.Provisional)
        check(decision(row("steps-contradictory-no-record")).local=="REVIEW")
    }
    test("guarded fixture source assessment controls read-only candidate eligibility") {
        // This is an explicit fixture composition, not a real verified Row/MemberGate adapter.
        // The actual frozen assessment controls the synthetic P1 input quality, never vice versa.
        var reads=0
        fun inspect(live:ReadScope?, permission:Boolean, raw:StepSample):Decision? =
            sourceAfterScope(own,live,permission,"member-A") {
                reads++
                val assessed=DailyStepRules.evaluate(raw,until)
                val quality=when(assessed) {
                    is DailyStepAssessment.Fact -> if(assessed.count==null) "missing" else "verified"
                    is DailyStepAssessment.NoRecord -> "no_record"
                    is DailyStepAssessment.Review -> "unverified"
                    is DailyStepAssessment.Provisional -> return@sourceAfterScope null
                }
                // Fixed synthetic fixture identity and time are verified against the sample.
                val r=row("steps-zero")
                check(raw.date.toString()==r.getValue("day") && raw.start.instant==ts(r.getValue("start")) &&
                    raw.end.instant==ts(r.getValue("end")) && raw.start.zoneId==r.getValue("zone") &&
                    raw.end.zoneId==r.getValue("end_zone") && raw.start.offsetMinutes!!*60==r.getValue("offset").toInt() &&
                    raw.end.offsetMinutes!!*60==r.getValue("end_offset").toInt())
                decision(r+("raw" to (raw.value?.toString() ?: "-"))+("quality" to quality))
            }
        val verified=sample(0,StepPresence.VALUE,listOf(origin),true)
        check(inspect(null,true,verified)==null&&reads==0)
        check(inspect(own,false,verified)==null&&reads==0)
        val review=inspect(own,true,sample(1234,StepPresence.VALUE,listOf(origin.copy(priority=0,zone=null)),false,DailyStepRules.PLATFORM_RULE))
        check(review!=null&&review.local=="REVIEW"&&!review.candidate&&reads==1)
        val allowed=inspect(own,true,verified)
        check(allowed!=null&&allowed.candidate&&allowed.result().split('|')[3]=="false"&&reads==2)
    }
    test("frozen DailyStepRules actual 23/25 hour windows equal candidate") {
        val spring=DailyStepRules.window(LocalDate.parse("2026-03-08"),"America/New_York")!!
        val fall=DailyStepRules.window(LocalDate.parse("2026-11-01"),"America/New_York")!!
        check(spring.elapsedMillis==23*3600000L&&fall.elapsedMillis==25*3600000L)
        check(decision(row("steps-dst-23h")).candidate&&decision(row("steps-dst-25h")).candidate)
    }
    test("frozen ManualBatch emits exact shared synthetic manual wire only") {
        val m=ManualWeight("manual-1",1,"2026-12-27T12:00:00.000Z",480,"Asia/Shanghai","62001.0","g")
        val batch=ManualBatch.create("bridge-batch","phone-A",listOf(m))
        val bytes=File(fixtures,"manual-weight.json").readBytes()
        check(batch.bytes().contentEquals(bytes))
        val parsed=ManualBatch.parse(bytes);check(parsed.digest==batch.digest&&parsed.bytes().contentEquals(bytes))
    }
    test("frozen ManualBatch rejects relabelled SDK namespace / sleep / unknown zone") {
        val text=File(fixtures,"manual-weight.json").readText()
        for(bad in listOf(text.replace("android.manual.weight","candidate.hc"),
            text.replace("\"kind\":\"weight\"","\"kind\":\"sleep_session\""),text.replace("\"zone\":\"Asia/Shanghai\"","\"zone\":null"))) {
            check(runCatching{ManualBatch.parse(bad.toByteArray())}.isFailure)
        }
        check(decision(row("manual-source-injection")).local=="DENIED")
    }
    println("Frozen Kotlin bridge $passed/"+(passed+failed))
    check(failed==0)
}
