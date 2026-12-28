package p2

import java.math.BigDecimal
import java.time.Instant
import java.time.ZoneId
import java.time.ZoneOffset

/** Raw typed facts. Values are input text, never rewritten into a converted reading. */
data class Quantity(val raw:String?,val unit:String?)
data class Stamp(val utc:String?,val offsetSeconds:String?,val zone:String?)
data class Sample(val id:String,val time:Stamp,val quantity:Quantity,val quality:String)
sealed interface Body {
    data class Pressure(val systolic:Quantity,val diastolic:Quantity,val mean:Quantity,val auxiliaryPulse:Quantity):Body
    data class PercentPoint(val value:Quantity):Body
    data object UninspectableSeries:Body
    @ConsistentCopyVisibility
    data class OximetrySeries private constructor(val samples:List<Sample>?,val unexpectedSummary:Quantity):Body {
        companion object {
            fun of(samples:List<Sample>?,summary:Quantity):Body {
                if(samples!=null&&samples.size>MAX_SAMPLES)return UninspectableSeries
                return OximetrySeries(samples?.let{java.util.Collections.unmodifiableList(ArrayList(it))},summary)
            }
        }
    }
}
data class Event(val kind:String,val mode:String,val source:String,val instance:String,val issuer:String,val id:String,
    val client:String?,val revision:String?,val member:String,val epoch:String,val generation:String,
    val start:Stamp,val end:Stamp?,val group:String?,val groupProof:Boolean,val method:String,val methodProof:Boolean,
    val site:String?,val rawStatus:String?,val quality:String,val sourceProof:Boolean,val body:Body,
    val extraFields:Boolean)
data class Grant(val source:String,val instance:String,val member:String,val epoch:String,val generation:String,
    val issuer:String,val kinds:Set<String>,val from:Instant,val until:Instant,val read:Boolean,
    val selfSystem:Boolean,val foreground:Boolean)
data class Decision(val code:String,val unit:String,val hint:String,val presence:String,val retain:Boolean) {
    fun result()=listOf(code,unit,hint,presence,retain,false,false).joinToString("|")
}
private fun Map<String,String>.v(k:String)=getValue(k)
private fun Map<String,String>.opt(k:String)=v(k).takeUnless { it=="-" }
private fun Map<String,String>.q(v:String,u:String)=Quantity(opt(v),opt(u))
private fun Quantity.empty()=raw==null&&unit==null

private const val MAX_SAMPLES=4096
private const val SAMPLE_BYTES=512
private const val SERIES_BYTES=2*1024*1024
private fun readSeries(raw:String?,summary:Quantity):Body {
    if(raw==null)return Body.OximetrySeries.of(null,summary)
    if(raw.length>SERIES_BYTES)return Body.UninspectableSeries
    val samples=ArrayList<Sample>()
    var total=0
    for(part in raw.splitToSequence(';')) {
        if(samples.size==MAX_SAMPLES||part.length>SAMPLE_BYTES)return Body.UninspectableSeries
        val bytes=part.toByteArray(Charsets.UTF_8).size
        total+=bytes+(if(samples.isEmpty())0 else 1)
        if(bytes>SAMPLE_BYTES||total>SERIES_BYTES)return Body.UninspectableSeries
        val f=part.split(',',limit=8)
        if(f.size!=7)return Body.UninspectableSeries
        fun v(i:Int)=f[i].takeUnless{it=="-"}
        samples.add(Sample(f[0],Stamp(v(1),v(2),v(3)),Quantity(v(4),v(5)),f[6]))
    }
    return Body.OximetrySeries.of(samples,summary)
}

/** Test fixture adapter; it conveys already-verifiable synthetic facts, not actual source authority. */
fun parseFixture(r:Map<String,String>):Event {
    val a=r.q("first","first_unit");val b=r.q("second","second_unit");val mean=r.q("mean","mean_unit");val aux=r.q("aux","aux_unit")
    val raw=r.opt("samples")
    val series=r.v("kind")=="spo2"&&r.v("mode")=="continuous"
    val body=when {
        r.v("kind")=="bp" -> Body.Pressure(a,b,mean,aux)
        series -> readSeries(raw,a)
        else -> Body.PercentPoint(a)
    }
    // No metric receives an unrelated auxiliary field or an implicit series summary.
    val extras=when {
        r.v("kind")=="bp" -> raw!=null
        series -> !b.empty()||!mean.empty()||!aux.empty()
        else -> raw!=null||!b.empty()||!mean.empty()||!aux.empty()
    }
    val end=if(r.opt("end")==null&&r.opt("end_offset")==null&&r.opt("end_zone")==null) null
        else Stamp(r.opt("end"),r.opt("end_offset"),r.opt("end_zone"))
    return Event(r.v("kind"),r.v("mode"),r.v("source"),r.v("instance"),r.v("issuer"),r.v("id"),r.opt("client"),
        r.opt("rev"),r.v("member"),r.v("epoch"),r.v("generation"),Stamp(r.opt("start"),r.opt("offset"),r.opt("zone")),
        end,r.opt("group"),r.v("group_proof")=="true",r.v("method"),r.v("method_proof")=="true",r.opt("site"),
        r.opt("status"),r.v("quality"),r.v("source_proof")=="true",body,extras)
}
/** Construct trusted synthetic context in the test harness only. */
fun fixtureGrant(name:String):Grant {
    require(name in setOf("allow","revoked","wrong_member","bp_only","delegate","background"))
    return Grant("candidate.p2","phone-A",if(name=="wrong_member")"member-B" else "member-A","1","1","synthetic.writer",
        if(name=="bp_only")setOf("bp") else setOf("bp","spo2","bodyfat"),
        Instant.parse("2026-01-01T00:00:00Z"),Instant.parse("2027-01-01T00:00:00Z"),name!="revoked",name!="delegate",name!="background")
}
private val token=Regex("[A-Za-z0-9][A-Za-z0-9:._-]{0,95}")
private val decimal=Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")
private val integer=Regex("0|[1-9][0-9]{0,8}")
private val zones=ZoneId.getAvailableZoneIds()
private val min=Instant.parse("0001-01-01T00:00:00Z")
private val max=Instant.parse("9999-12-31T23:59:59.999Z")
// R0's archival spelling has exactly three decimal places; up to nanoseconds can
// still prove an authorization window without qualifying as a local typed fact.
private val inspectableUtc=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}T([01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9][.][0-9]{3,9}Z")
private val revisionDigits=Regex("[1-9][0-9]{0,15}")
private val offsetDigits=Regex("0|-?[1-9][0-9]{0,4}")
private fun Stamp.time()=utc?.takeIf { it.length in 24..30&&!it.startsWith("0000")&&inspectableUtc.matches(it) }
    ?.let{runCatching{Instant.parse(it)}.getOrNull()}
private fun Stamp.proven():Boolean {
    val t=time()?:return false
    if(utc?.length!=24)return false
    val off=offsetSeconds?.takeIf(offsetDigits::matches)?.toIntOrNull()?:return false
    if(t<min||t>max||t.nano%1000000!=0||off !in -50400..50400||off%60!=0)return false
    val z=zone
    if(z!=null&&(z !in zones||z=="localtime"||z.startsWith("right/")||z.startsWith("posix/")||ZoneId.of(z).rules.getOffset(t).totalSeconds!=off))return false
    return t.atOffset(ZoneOffset.ofTotalSeconds(off)).year in 1..9999
}
private fun Quantity.amount():BigDecimal? = raw?.takeIf(decimal::matches)?.toBigDecimal()
private fun Quantity.presence():String = if(raw==null)"MISSING" else amount()?.let{if(it.signum()==0)"ZERO" else "VALUE"}?: "INVALID"
private fun pressureUnit(u:String?)=when(u){"mmHg","mm[Hg]"->"mm[Hg]";"kPa"->"kPa";else->null}
private fun pct(q:Quantity)=q.amount()?.let{it>=BigDecimal.ZERO&&it<=BigDecimal("100")}==true
private fun pctPresence(q:Quantity)=if(q.raw!=null&&!pct(q))"INVALID"else q.presence()
private fun combined(xs:List<String>):String=when {
    "INVALID" in xs -> "INVALID"
    xs.distinct().size>1 -> "MIXED"
    else -> xs.firstOrNull()?:"MISSING"
}
fun evaluate(e:Event,g:Grant):Decision {
    val denied=Decision("DENIED","-","-","REDACTED",false)
    if(!g.read||!g.selfSystem||!g.foreground||e.source!=g.source||e.instance!=g.instance||e.member!=g.member||e.epoch!=g.epoch||
        e.generation!=g.generation||e.issuer!=g.issuer||e.kind !in g.kinds) return denied
    val a=e.start.time()?:return denied
    val b=e.end?.time()
    if(a<g.from||a>=g.until||(e.mode=="continuous"||e.end!=null)&&b==null||
        (b!=null&&(b<=a||b>g.until)))return denied
    // The interval and every sample must be inside the authorization before any projection.
    if(e.body===Body.UninspectableSeries)return denied
    val series=e.body as? Body.OximetrySeries
    if(series!=null&&series.samples?.any{val t=it.time.time();t==null||t<a||b==null||t>=b}==true)return denied
    val identity=listOf(e.source,e.instance,e.issuer,e.id).all(token::matches)&&
        e.client?.let(token::matches)==true&&e.revision?.takeIf(revisionDigits::matches)?.toLongOrNull()?.let{it in 1..9007199254740991L}==true
    val groupOK=e.group?.let{token.matches(it)&&e.groupProof}==true
    val optGroup=e.group?.let{groupOK}?:!e.groupProof
    var good=identity&&e.start.proven()&&(e.end==null||e.end.proven())&&e.sourceProof&&e.methodProof&&
        e.quality=="valid"&&!e.extraFields
    var unit="-";var hint="-";var presence="UNKNOWN"
    when(val body=e.body){
        Body.UninspectableSeries -> return denied
        is Body.Pressure -> {
            val qs=listOf(body.systolic,body.diastolic)
            val slots=qs.map{it.presence()}
            presence=when{ e.quality=="missing"&&qs.any { it.raw!=null } ->"INVALID"; "INVALID" in slots ->"INVALID";"MISSING" in slots->"MISSING";"ZERO" in slots->"ZERO";else->"VALUE"}
            val u=pressureUnit(body.systolic.unit)
            val units=u!=null&&pressureUnit(body.diastolic.unit)==u&&
                (body.mean.empty()||pressureUnit(body.mean.unit)==u)
            if(units)unit=u!!
            val meanValid=body.mean.empty()||body.mean.amount()?.signum()==1
            val auxValid=body.auxiliaryPulse.empty()||(body.auxiliaryPulse.unit=="bpm"&&
                body.auxiliaryPulse.raw?.let(integer::matches)==true&&body.auxiliaryPulse.amount()?.signum()==1)
            good=good&&e.kind=="bp"&&e.mode=="point"&&e.end==null&&groupOK&&e.method=="cuff"&&
                e.site in setOf("left","right","unknown")&&(e.rawStatus==null||Regex("0x[0-9A-Fa-f]{4}").matches(e.rawStatus))&&
                units&&presence=="VALUE"&&meanValid&&auxValid
            hint="8480-6+8462-4"+if(body.mean.raw!=null)"+8478-0"else""
        }
        is Body.PercentPoint -> {
            val q=body.value
            if(q.unit=="%")unit="%"
            presence=pctPresence(q)
            // Extra body data or incompatible presence flags are not silently ignored.
            if(e.extraFields||(e.quality=="missing"&&q.raw!=null)||(e.quality=="valid"&&q.raw==null))presence="INVALID"
            val methodOk=when(e.kind){"spo2"->e.method=="pulse_oximetry";"bodyfat"->e.method in setOf("bia","dxa","caliper","other_measured");else->false}
            val siteOk=if(e.kind=="spo2")e.site in setOf("finger","ear","wrist","unknown") else e.site==null
            good=good&&e.mode=="point"&&e.end==null&&optGroup&&methodOk&&siteOk&&e.rawStatus==null&&unit=="%"&&
                pct(q)&&presence!="INVALID"
            hint=if(e.kind=="spo2")"59408-5"else"41982-0"
        }
        is Body.OximetrySeries -> {
            unit="%"
            val samples=body.samples.orEmpty()
            val times=samples.map { it.time.time() }
            val shape=samples.isNotEmpty()&&samples.map{it.id}.all(token::matches)&&samples.map{it.id}.toSet().size==samples.size&&
                times.zipWithNext().all{(x,y)->x!=null&&y!=null&&x<y}&&samples.all{it.quantity.unit=="%"&&
                    (it.quantity.raw==null||pct(it.quantity))&&(it.quality!="missing"||it.quantity.raw==null)&&
                    (it.quality!="valid"||it.quantity.raw!=null)}
            presence=if(body.samples==null&&e.quality=="missing"&&body.unexpectedSummary.empty()&&!e.extraFields)"MISSING"
                else if(!shape||!body.unexpectedSummary.empty()||e.extraFields)"INVALID"else combined(samples.map{pctPresence(it.quantity)})
            good=good&&e.kind=="spo2"&&e.mode=="continuous"&&b!=null&&groupOK&&e.method=="pulse_oximetry"&&
                e.rawStatus==null&&e.site in setOf("finger","ear","wrist","unknown")&&shape&&presence!="INVALID"&&
                samples.all{it.quality=="valid"&&pct(it.quantity)&&it.time.proven()}
            hint="sample:59408-5"
        }
    }
    // Even the accepted synthetic local fact cannot become an R0 v1 record or production send.
    return Decision(if(good)"ACCEPT"else"REVIEW",unit,if(good)hint else "-",presence,true)
}
