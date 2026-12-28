package exchange

import java.math.BigDecimal
import java.time.Instant
import java.time.LocalDate
import java.time.LocalTime
import java.time.ZoneId
import java.time.ZoneOffset
import java.time.Duration

// Candidate decision only: no database, wire encoder, network or real authority.
data class Decision(val local:String,val wire:Boolean,val candidate:Boolean,val normalized:String,val relation:String) {
    fun result() = listOf(local,wire,candidate,false,normalized,relation).joinToString("|")
}

private const val MAX = 9007199254740991L
private val token = Regex("[A-Za-z0-9][A-Za-z0-9:._-]{0,95}")
private val decimal = Regex("(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?")
private val integer = Regex("0|[1-9][0-9]{0,15}")
private val first = Instant.parse("0001-01-01T00:00:00Z")
private val last = Instant.parse("9999-12-31T23:59:59.999Z")
private val zones = ZoneId.getAvailableZoneIds()
private val validKinds = setOf("awake","light","deep","rem","unknown")
private fun Map<String,String>.v(key:String) = getValue(key)
private fun Map<String,String>.nullable(key:String) = v(key).takeUnless { it == "-" }
private fun stamp(raw:String) = runCatching { Instant.parse(raw) }.getOrNull()
private fun version(r:Map<String,String>) = r.nullable("rev")?.toLongOrNull()?.takeIf { it in 1..MAX }
private val keyFields = listOf("source","instance","issuer","id","member","kind")
private val exactFields = keyFields + listOf("client","rev","kind","op","raw","unit","start","offset","zone",
    "end","end_offset","end_zone","day","stages","quality")
private fun relation(r:Map<String,String>, p:Map<String,String>?):String {
    if (p == null) return "NEW"
    if (keyFields.any { r.v(it) != p.v(it) }) return "DISTINCT"
    if (exactFields.all { r.v(it) == p.v(it) }) return "REPLAY"
    val old = version(p)
    val new = version(r)
    if (r.v("client") != p.v("client") || r.nullable("client") == null || old == null || new == null) return "CONFLICT"
    if (new < old) return "STALE"
    if (new == old || p.v("op") == "delete") return "CONFLICT"
    return "ADVANCE"
}

data class Grant(val source:String,val instance:String,val member:String,val epoch:String,val from:Instant,
    val until:Instant,val read:Boolean,val exchange:Boolean,val issuers:Set<String>,val generation:String,val metrics:Set<String>)
/** Fixture token resolves in the test harness, never from a device-supplied grant. */
fun fixtureGrant(name:String):Grant {
    val from=Instant.parse("2026-01-01T00:00:00Z"); val until=Instant.parse("2027-01-01T00:00:00Z")
    require(name in setOf("allow","allow_B","read_only","revoked","wrong_member","wrong_source","wrong_epoch","weight_only"))
    return Grant(if (name=="wrong_source") "candidate.unrelated" else "candidate.hc",
        if (name=="allow_B") "phone-B" else "phone-A",
        if(name=="wrong_member") "member-B" else "member-A",if(name=="wrong_epoch") "2" else "1",
        from,until,name!="revoked",name!="revoked" && name!="read_only",setOf("synthetic.writer","synthetic.other"),"1",
        if(name=="weight_only") setOf("weight") else setOf("weight","sleep_session","daily_steps","pulse"))
}

private data class TimeEvidence(val instant:Instant?,val offset:Int?,val zone:String?,val wire:Boolean) {
    fun local() = if (wire && instant != null && offset != null) instant.atOffset(ZoneOffset.ofTotalSeconds(offset)).toLocalDateTime() else null
}
private fun time(r:Map<String,String>, a:String,o:String,z:String):TimeEvidence {
    val t=stamp(r.v(a)); val rawOffset=r.nullable(o); val off=rawOffset?.toIntOrNull(); val zone=r.nullable(z)
    var good=t!=null && t>=first && t<=last && t.nano%1000000==0 &&
        (rawOffset==null || (off!=null && off in -50400..50400 && off%60==0))
    if (good && zone!=null) good=zone in zones && zone!="localtime" && !zone.startsWith("right/") &&
        !zone.startsWith("posix/") && off!=null && ZoneId.of(zone).rules.getOffset(t).totalSeconds==off
    if (good && off!=null) good=t!!.atOffset(ZoneOffset.ofTotalSeconds(off)).year in 1..9999
    return TimeEvidence(t,off,zone,good)
}
private fun stages(text:String, start:Instant,end:Instant):Boolean {
    if (text=="-") return true
    val items=text.split(';'); if (items.size>256) return false
    var cursor=start
    for(item in items) {
        val p=item.split(','); if(p.size!=3 || p[0] !in validKinds) return false
        val a=stamp(p[1])?:return false; val b=stamp(p[2])?:return false
        if(a<cursor || a>=b || b>end || a.nano%1000000!=0 || b.nano%1000000!=0) return false
        cursor=b
    }
    return true
}
fun evaluate(row:Map<String,String>, previous:Map<String,String>?, grant:Grant):Decision {
    // Reject before accessing any previous record or exposing its relationship.
    fun deny()=Decision("DENIED",false,false,"-","REDACTED")
    if(!grant.read || row.v("source")!="candidate.hc" || row.v("source")!=grant.source ||
        row.v("instance")!=grant.instance || row.v("member")!=grant.member || row.v("epoch")!=grant.epoch ||
        row.v("issuer") !in grant.issuers || row.v("generation")!=grant.generation || row.v("kind") !in grant.metrics) return deny()
    val start=time(row,"start","offset","zone")
    val end=time(row,"end","end_offset","end_zone")
    val a=start.instant
    val b=end.instant
    val needsEnd=row.v("kind") in setOf("sleep_session","daily_steps") || row.nullable("end")!=null
    if(a==null || a<grant.from || a>=grant.until || (needsEnd && b==null) ||
        (b!=null && (b<=a || b>grant.until)) || row.v("op") !in setOf("upsert","delete")) return deny()
    val rel=relation(row,previous)
    val identity= listOf("source","instance","issuer","id").all { token.matches(row.v(it)) }
    val reliable=version(row)!=null && row.nullable("client")?.let(token::matches)==true
    val revShape=row.nullable("rev")==null || version(row)!=null
    if(row.v("op")=="delete") {
        val ok=rel=="ADVANCE" && reliable && identity && row.v("quality")=="verified"
        return Decision(if(ok) "TOMBSTONE" else if(rel=="REPLAY" || rel=="STALE") "SKIP" else "REVIEW",
            false,false,"-",rel)
    }
    if(row.v("kind")=="daily_steps" && row.v("quality")=="no_record")
        return Decision(if(row.nullable("raw")==null) "SKIP" else "REVIEW",false,false,"-",rel)
    if(row.v("kind")=="daily_steps" && row.v("quality")=="gap")
        return Decision("REVIEW",false,false,"-",rel)
    var wire=identity && revShape && start.wire
    var local=identity && reliable && start.local()!=null && row.v("quality")=="verified"
    var normalized="-"
    when(row.v("kind")) {
        "weight" -> {
            val value=row.nullable("raw")
            val validUnit=row.v("unit") in setOf("kg","g")
            val amount=value?.takeIf { decimal.matches(it) && validUnit }?.toBigDecimal()?.let {
                if(row.v("unit")=="g") it.movePointLeft(3) else it
            }
            if(amount!=null) normalized=amount.toPlainString()
            wire=wire && validUnit && (value==null || amount!=null)
            local=local && amount!=null && amount.signum()>0 && amount<=BigDecimal("1000")
        }
        "sleep_session" -> {
            if(b!=null && b>a && a.nano%1000000==0 && b.nano%1000000==0)
                normalized=Duration.between(a,b).toMillis().toString()
            val valid=b!=null && b>a && end.wire && stages(row.v("stages"),a,b)
            wire=wire && valid
            local=local && valid && end.local()!=null
        }
        "daily_steps" -> {
            val raw=row.nullable("raw")
            val count=raw?.takeIf(integer::matches)?.toLongOrNull()?.takeIf{it in 0..MAX}
            if(count!=null) normalized=count.toString()
            val day=runCatching{ LocalDate.parse(row.v("day")) }.getOrNull()
            val x=start.local(); val y=end.local()
            val closed=day!=null && b!=null && b>a && start.zone!=null && start.zone==end.zone &&
                x!=null && y!=null && x.toLocalDate()==day && y.toLocalDate()==day.plusDays(1) &&
                x.toLocalTime()==LocalTime.MIDNIGHT && y.toLocalTime()==LocalTime.MIDNIGHT
            wire=wire && closed && end.wire && row.v("unit")=="count" && (raw==null || count!=null) && row.v("quality")!="gap"
            local=local && closed && count!=null && row.v("unit")=="count"
        }
        else -> { wire=false; local=false }
    }
    val state=when { rel=="REPLAY" || rel=="STALE" -> "SKIP"; rel=="CONFLICT" || !local || !wire -> "REVIEW"; else -> "ACCEPT" }
    return Decision(state,wire,state=="ACCEPT" && grant.exchange,normalized,rel)
}
