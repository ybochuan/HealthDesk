package org.healthdesk.care

import java.time.*
import java.math.BigDecimal
import java.util.Collections

enum class LifeKind { QUANTITY, DURATION, STATE, EVENT }
enum class LifeAction { DEFINE, CONFIGURE, ADD, EDIT, VOID, RESTORE }
data class LifeTemplate(val name:String,val kind:LifeKind,val unit:String,val enabled:Boolean,val water:Boolean=false)
data class LifeReading(val date:String,val time:String,val value:String?,val note:String)
data class LifeChange(val space:String,val operation:String,val expected:Int,val action:LifeAction,val target:String,
    val template:LifeTemplate?,val reading:LifeReading?,val reason:String)
data class LifeEvent(val change:LifeChange,val source:CareSource,val accepted:LocalDateTime,val saved:Instant)
data class LifeEntry(val metric:String,val reading:LifeReading,val voided:Boolean,val revisions:List<Int>)
data class LifeDay(val date:LocalDate,val value:String?,val unknown:Int,val values:List<String>)

class LifeBook private constructor(val space:String,val source:CareSource,val templates:Map<String,LifeTemplate>,
    val entries:Map<String,LifeEntry>,val events:List<LifeEvent>) {
    constructor(space:String,source:CareSource):this(space,source,emptyMap(),emptyMap(),emptyList())
    init { careRequire(careId.matches(space)) }
    fun command(operation:String,action:LifeAction,target:String,template:LifeTemplate?=null,
        reading:LifeReading?=null,reason:String="")=LifeChange(space,operation,events.size,action,target,template,reading,reason)
    fun apply(c:LifeChange,now:LocalDateTime,saved:Instant):LifeBook {
        careRequire(c.space==space,"session.locked")
        events.firstOrNull { it.change.operation==c.operation }?.let {
            careRequire(it.change==c,"operation.conflict")
            return this
        }
        // Desktop expected is the next zero-based domain event index, including configurations.
        careRequire(c.expected==events.size,"record.revisionConflict")
        careRequire(careId.matches(c.operation) && careDay(now.toLocalDate()) && careInstant(saved))
        val defining=c.action==LifeAction.DEFINE
        val adding=c.action==LifeAction.ADD
        careRequire(lifeText(c.reason,200) && c.reason.isBlank()==(defining || adding))
        careRequire((c.template!=null)==(defining || c.action==LifeAction.CONFIGURE))
        careRequire((c.reading!=null)==(adding || c.action==LifeAction.EDIT))
        careRequire(events.size<1024,"storage.failed")
        var defs=templates
        var rows=entries
        when(c.action) {
            LifeAction.DEFINE,LifeAction.CONFIGURE -> {
                val t=checkNotNull(c.template)
                careRequire(lifeText(t.name,48) && t.name.isNotEmpty() && t.name.trim()==t.name)
                careRequire(lifeText(t.unit,16) && t.unit.trim()==t.unit && (t.kind==LifeKind.QUANTITY)==t.unit.isNotEmpty())
                careRequire(!t.water || (t.kind==LifeKind.QUANTITY && t.unit=="mL"))
                val id=if(defining) {
                    careRequire(c.target.isEmpty() && t.enabled)
                    c.operation
                } else {
                    val old=templates[c.target] ?: throw CareRejection("record.stateConflict")
                    careRequire(old!=t && old.kind==t.kind && old.unit==t.unit && old.water==t.water)
                    c.target
                }
                // A local preset marker survives renaming; never infer water from unit or display name.
                careRequire(templates.none { (k,v) -> k!=id &&
                    (v.name.lowercase()==t.name.lowercase() || (t.water && v.water)) },"record.stateConflict")
                defs=Collections.unmodifiableMap(templates+(id to t))
            }
            LifeAction.ADD -> {
                val t=enabled(c.target)
                val r=checkNotNull(c.reading)
                r.validate(t.kind,now)
                rows=Collections.unmodifiableMap(entries+((c.operation+"-0") to LifeEntry(c.target,r,false,listOf(c.expected))))
            }
            LifeAction.EDIT,LifeAction.VOID,LifeAction.RESTORE -> {
                val old=entries[c.target] ?: throw CareRejection("record.stateConflict")
                careRequire(old.voided==(c.action==LifeAction.RESTORE),"record.stateConflict")
                c.reading?.let {
                    it.validate(enabled(old.metric).kind,now)
                    careRequire(it!=old.reading)
                }
                val next=old.copy(reading=c.reading ?: old.reading,voided=c.action==LifeAction.VOID,
                    revisions=Collections.unmodifiableList(old.revisions+c.expected))
                rows=Collections.unmodifiableMap(entries+(c.target to next))
            }
        }
        return LifeBook(space,source,defs,rows,Collections.unmodifiableList(events+LifeEvent(c,source,now,saved)))
    }

    private fun enabled(metric:String)=templates[metric]?.takeIf { it.enabled }
        ?: throw CareRejection("record.stateConflict")

    /** Local display only. The two fragments retain the same entry ID and never enter the ledger. */
    fun visibleRows()=entries.flatMap { (id,entry) ->
        val t=templates.getValue(entry.metric)
        if(entry.voided || !t.enabled) emptyList() else entry.reading.split(t.kind).map { id to it }
    }

    fun items(metric:String)=entries.toList().filter { it.second.metric==metric }.asReversed()
        .sortedByDescending { it.second.reading.date+it.second.reading.time }

    /** History remains available on disabled templates, as in LifePage. */
    fun trend(metric:String,end:LocalDate,days:Int):List<LifeDay> {
        careRequire(days in 1..90 && careDay(end) && careDay(end.minusDays(days-1L)))
        val kind=templates[metric]?.kind ?: throw CareRejection("record.stateConflict")
        val groups=items(metric).filterNot { it.second.voided }.flatMap { it.second.reading.split(kind) }.groupBy { it.date }
        return List(days) { i ->
            val date=end.minusDays(days-1L-i)
            val all=groups[date.toString()].orEmpty()
            val known=all.mapNotNull { it.value }
            val total=when {
                known.isEmpty() -> null
                kind==LifeKind.QUANTITY || kind==LifeKind.DURATION ->
                    known.fold(BigDecimal.ZERO) { sum,v -> sum+BigDecimal(v) }.stripTrailingZeros().toPlainString()
                else -> known.size.toString()
            }
            LifeDay(date,total,all.size-known.size,known)
        }
    }
}

private fun lifeText(s:String,n:Int)=s.codePointCount(0,s.length)<=n && s.none(Char::isISOControl) &&
    s.toByteArray().toString(Charsets.UTF_8)==s
private val quantity=Regex("[0-9]{1,12}([.][0-9]{1,6})?")
private val duration=Regex("[0-9]{1,4}")

private fun LifeReading.validate(kind:LifeKind,now:LocalDateTime) {
    careRequire(date.length==10 && time.length==5 && lifeText(note,500))
    val start=try { LocalDateTime.parse(date+"T"+time) } catch(_:DateTimeException) { throw CareRejection("input.invalid") }
    careRequire(careDay(start.toLocalDate()) && start.toString()==date+"T"+time && start<=now)
    if(value==null) return
    careRequire(lifeText(value,100) && value.isNotBlank())
    when(kind) {
        LifeKind.QUANTITY -> careRequire(quantity.matches(value))
        LifeKind.DURATION -> careRequire(duration.matches(value) && value.toInt()<=1440 && start.plusMinutes(value.toLong())<=now)
        LifeKind.STATE,LifeKind.EVENT -> Unit
    }
}
private fun LifeReading.split(kind:LifeKind):List<LifeReading> {
    if(kind!=LifeKind.DURATION || value==null) return listOf(this)
    val left=1440-LocalTime.parse(time).toSecondOfDay()/60
    if(value.toInt()<=left) return listOf(this)
    return listOf(copy(value=left.toString()),copy(date=LocalDate.parse(date).plusDays(1).toString(),
        time="00:00",value=(value.toInt()-left).toString()))
}
