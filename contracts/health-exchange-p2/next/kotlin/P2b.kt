package p2b

import p2.*
import java.time.ZoneId
import java.time.Instant
import java.time.LocalDateTime
import java.time.ZoneOffset
import java.time.format.DateTimeFormatter
import java.util.Collections

// Pure synthetic staging facts. No database, SDK, operations, or serializer.
private typealias Row = Map<String,String>
private fun Row.getOpt(k:String)=getValue(k).takeUnless { it=="-" }
private val token=Regex("[A-Za-z0-9][A-Za-z0-9:._-]{0,95}")
private val count=Regex("0|[1-9][0-9]{0,8}")
private val decimal=Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")
private fun uint(s:String?,max:Int,min:Int=0)=s!=null&&count.matches(s)&&s.toLong() in min.toLong()..max.toLong()
private fun value(s:String?,signed:Boolean=false):Boolean{
    if(s==null)return false
    val digits=if(signed)s.removePrefix("-")else s
    return digits.matches(decimal)&&digits.any{it in '1'..'9'}
}
private fun stamp(r:Row,t:String,o:String,z:String)=Stamp(r.getOpt(t),r.getOpt(o),r.getOpt(z))
// UTC is an explicit source field; never normalize a source's local-only clock or leap second.
private val utcPattern=Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}T(?:[01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9][.][0-9]{3}Z")
private fun Stamp.time()=utc?.let { runCatching { Instant.parse(it) }.getOrNull() }
private val zones=ZoneId.getAvailableZoneIds()
private fun Stamp.proven():Boolean {
    val t=moment()?:return false; val rawOffset=offsetSeconds?:return false
    if (!Regex("0|-?[1-9][0-9]{0,4}").matches(rawOffset))return false
    val off=rawOffset.toInt()
    if(off !in -50400..50400 || off%60!=0)return false
    val z=zone
    return (z==null || z in zones && z!="localtime" && !z.startsWith("right/") && !z.startsWith("posix/") && ZoneId.of(z).rules.getOffset(t).totalSeconds==off) &&
        t.atOffset(ZoneOffset.ofTotalSeconds(off)).year in 1..9999
}
private fun Stamp.moment()=if(utcPattern.matches(this.utc?:""))time()else null
private data class Meta(val kind:String,val mode:String,val source:String,val instance:String,val issuer:String,
    val id:String,val client:String?,val rev:String?,val member:String,val epoch:String,val generation:String,
    val start:Stamp,val end:Stamp?,val basis:String,val group:String?,val groupProof:Boolean,
    val method:String,val methodProof:Boolean,val quality:String,val sourceProof:Boolean)
private sealed interface Payload {
    data class Temperature(val site:String?,val deviceLocal:String?):Payload
    data class Heart(val contact:String?,val energy:String?,val rr:List<String>?):Payload
    data class Glucose(val specimen:String?,val context:String?):Payload
    data object Unsupported:Payload
}
private data class Facts(val meta:Meta,val body:Payload,val quantity:Quantity,val samples:List<Sample>?,val extra:Boolean)
private fun <T> frozen(xs:List<T>)=Collections.unmodifiableList(ArrayList(xs))
private const val MAX_SAMPLES=4096
private const val SAMPLE_BYTES=512
private const val SERIES_BYTES=2*1024*1024
/** null = no supplied series; empty = supplied but uninspectable. The latter
 * must be denied by authorized(), never fall back to a retainable fact. */
private fun readSamples(raw:String?):List<Sample>? {
    if(raw==null)return null
    if(raw.length>SERIES_BYTES)return emptyList()
    var bytes=0
    val xs=ArrayList<Sample>()
    for(part in raw.splitToSequence(';')){
        if(xs.size==MAX_SAMPLES||part.length>SAMPLE_BYTES)return emptyList()
        val count=part.toByteArray(Charsets.UTF_8).size
        bytes+=count+if(xs.isEmpty())0 else 1
        if(count>SAMPLE_BYTES||bytes>SERIES_BYTES)return emptyList()
        val f=part.split(',',limit=8);if(f.size!=7)return emptyList()
        fun v(i:Int)=f[i].takeUnless{it=="-"}
        xs.add(Sample(f[0],Stamp(v(1),v(2),v(3)),Quantity(v(4),v(5)),f[6]))
    }
    return frozen(xs)
}
private fun facts(r:Row):Facts {
    val kind=r.getValue("kind")
    val meta=Meta(kind,r.getValue("mode"),r.getValue("source"),r.getValue("instance"),r.getValue("issuer"),r.getValue("id"),
        r.getOpt("client"),r.getOpt("rev"),r.getValue("member"),r.getValue("epoch"),r.getValue("generation"),stamp(r,"start","offset","zone"),
        stamp(r,"end","end_offset","end_zone").takeUnless { it==Stamp(null,null,null) },r.getValue("basis"),r.getOpt("group"),
        r.getValue("group_proof")=="true",r.getValue("method"),r.getValue("method_proof")=="true",r.getValue("quality"),r.getValue("source_proof")=="true")
    fun extras(vararg keys:String)=keys.any { r.getOpt(it)!=null }
    val (body,extra)=when(kind){
        "temp"->Payload.Temperature(r.getOpt("site"),r.getOpt("device_local")) to extras("contact","energy","rr","specimen","context")
        "pulse"->Payload.Heart(r.getOpt("contact"),r.getOpt("energy"),r.getOpt("rr")?.splitToSequence(',')?.take(256)?.toList()?.let(::frozen)) to extras("site","device_local","specimen","context")
        "glucose"->Payload.Glucose(r.getOpt("specimen"),r.getOpt("context")) to extras("contact","energy","rr","site","device_local")
        else->Payload.Unsupported to true
    }
    val xs=readSamples(r.getOpt("samples"))
    return Facts(meta,body,Quantity(r.getOpt("raw"),r.getOpt("unit")),xs,extra||r.getValue("group_proof") !in setOf("true","false"))
}
// Resolver lives in the harness, never selected by an event/transport.
private fun grant(name:String):Grant {
    val recognized=name in setOf("allow","temp_only","revoked","wrong_member","delegate","background")
    val parent=fixtureGrant(if(!recognized)"revoked" else if(name=="temp_only")"allow" else name)
    return parent.copy(kinds=if(name=="temp_only")setOf("temp")else setOf("temp","pulse","glucose"))
}
private fun authorized(f:Facts,g:Grant):Boolean {
    val m=f.meta
    if(!g.read||!g.selfSystem||!g.foreground||m.source!=g.source||m.instance!=g.instance||m.issuer!=g.issuer||
        m.member!=g.member||m.epoch!=g.epoch||m.generation!=g.generation||m.kind !in g.kinds)return false
    val a=m.start.moment()?:return false
    val e=m.end?.moment()
    if(a<g.from||a>=g.until||(m.end!=null||m.mode in setOf("continuous","sport"))&&e==null||e!=null&&(e<=a||e>g.until))return false
    return f.samples?.let{ xs->xs.isNotEmpty()&&xs.all{val t=it.time.moment(); t!=null&&e!=null&&t>=a&&t<e}}?:true
}
private fun bodyShape(f:Facts):String? {
    val m=f.meta;val q=f.quantity;val point=m.mode=="point"
    val i=m.rev
    if(!token.matches(m.id)||m.client?.matches(token)!=true||i?.matches(Regex("[1-9][0-9]{0,15}"))!=true||
        i.toLong() !in 1..9007199254740991L||!m.start.proven()||m.end?.proven()==false||f.extra||
        !m.methodProof||!m.sourceProof||m.quality!="valid"||m.basis !in setOf("source_clock","receipt_clock"))return null
    if(point){if(m.end!=null||f.samples!=null||m.group!=null||m.groupProof)return null}
    else{
        val xs=f.samples?:return null
        if(m.mode !in setOf("continuous","sport")||m.basis!="source_clock"||m.group?.matches(token)!=true||!m.groupProof||
            q!=Quantity(null,null)||xs.isEmpty()||xs.any{!it.id.matches(token)||it.quality!="valid"||!it.time.proven()}||
            xs.map{it.id}.toSet().size!=xs.size||xs.map{it.quantity.unit}.toSet().size!=1||
            !xs.zipWithNext().all{(x,y)->x.time.moment()!!<y.time.moment()!!})return null
    }
    return when(val p=f.body) {
        is Payload.Temperature -> {
            if(!point||q.unit !in setOf("°C","°F")||!value(q.raw,true))return null
            when(m.method){
                "hts" -> {
                    if(p.site!=null&&!uint(p.site,9,1))return null
                    val local=p.deviceLocal?.let { runCatching{LocalDateTime.parse(it,DateTimeFormatter.ISO_LOCAL_DATE_TIME)}.getOrNull() ?:return null }
                    if(local!=null && (p.deviceLocal.length!=19||local.year !in 1582..9999))return null
                    if(m.basis=="source_clock"&&(local==null||m.start.moment()!!.atOffset(ZoneOffset.ofTotalSeconds(m.start.offsetSeconds!!.toInt())).toLocalDateTime()!=local))return null
                }
                "manual_temp" -> if(p.site!=null||p.deviceLocal!=null||m.basis!="source_clock")return null
                else->return null
            }
            "TEMP_POINT"
        }
        is Payload.Heart -> {
            val extras=p.contact!=null||p.energy!=null||p.rr!=null
            val shape=when {
                point&&m.method=="hrs"&&m.basis=="receipt_clock"&&p.contact in setOf(null,"true")&&
                    (p.energy==null||uint(p.energy,65535))&&(p.rr==null||p.rr.size in 1..255&&p.rr.all{uint(it,65535,1)}) -> "PULSE_POINT"
                point&&m.method=="manual_pulse"&&!extras&&m.basis=="source_clock" -> "PULSE_POINT"
                !point&&!extras&&m.mode=="sport"&&m.method=="sport_sensor"->"SPORT_PULSE_SERIES"
                !point&&!extras&&m.mode=="continuous"&&m.method=="pulse_monitor"->"PULSE_SERIES"
                else->return null
            }
            if((if(point)listOf(q)else f.samples!!.map{it.quantity}).all{it.unit=="bpm"&&uint(it.raw,65535,1)})shape else null
        }
        is Payload.Glucose -> {
            val shape=when {
                point&&m.method=="fingerstick"&&p.specimen=="capillary_blood" ->"BLOOD_POINT"
                point&&m.method=="manual_glucose"&&p.specimen in setOf("capillary_blood","unknown") ->"BLOOD_POINT"
                !point&&m.mode=="continuous"&&m.method=="cgm"&&p.specimen=="interstitial_fluid"&&p.context==null ->"CGM_SERIES"
                else->return null
            }
            if(m.basis!="source_clock"||point&&p.context !in setOf("fasting","after","unknown"))return null
            if((if(point)listOf(q)else f.samples!!.map{it.quantity}).all{it.unit in setOf("mg/dL","mmol/L")&&value(it.raw)})shape else null
        }
        Payload.Unsupported -> null
    }
}
private fun decide(f:Facts,g:Grant):String{
    if(!authorized(f,g))return "DENIED|REDACTED|false|false|false"
    val shape=bodyShape(f)?:return "REVIEW|-|true|false|false"
    return "ACCEPT|$shape|true|false|false"
}
internal fun checkRow(r:Row):String=decide(facts(r),grant(r.getValue("grant")))
internal fun rawRetentionTests(rows:List<Row>){
    fun row(name:String)=rows.single{it.getValue("case")==name}
    val f=facts(row("temp-f"));check(f.quantity==Quantity("98.060","°F")&&(f.body as Payload.Temperature).site=="2")
    val h=facts(row("hrs-point"));val extras=h.body as Payload.Heart
    check(h.meta.basis=="receipt_clock"&&extras.energy=="0"&&extras.contact=="true"&&extras.rr==listOf("800","830"))
    check(runCatching{(extras.rr as MutableList).clear()}.isFailure)
    val s=facts(row("cgm-series"));val before=s.copy()
    check(decide(s,grant("allow")).startsWith("ACCEPT|CGM_SERIES|"))
    check(s.samples!![0].quantity==Quantity("99.00","mg/dL")&&s.samples[1].time.zone==null)
    check(runCatching{(s.samples as MutableList).clear()}.isFailure&&s==before)
    check(facts(row("blood-zero-not-missing")).quantity.raw=="0.00"&&facts(row("blood-no-sample")).quantity.raw==null)
    println("Kotlin P2b raw unit, null/zero, HRS clock and detached typed sample evidence PASS")
}
