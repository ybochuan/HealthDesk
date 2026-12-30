package org.healthdesk.care

import java.time.Instant
import java.security.MessageDigest
import java.util.Collections

data class ReportRow(val page:Int,val rect:List<Int>,val metric:String,val date:String,val value:String,
    val unit:String,val context:String,val range:String,val flag:String,val confidence:Float?)
enum class ReviewAction { CONFIRM, SKIP, CORRECT, VOID, RESTORE }
data class ReportEdit(val space:String,val document:String,val digest:String,val index:Int,val action:ReviewAction,
    val row:ReportRow?,val operation:String?,val expected:Int?,val parent:String?,val reason:String)
data class ReportStep(val edit:ReportEdit,val row:ReportRow,val at:Instant,val version:Int?) {
    val voided get()=edit.action==ReviewAction.VOID
}

// Fixed synthetic text, never a PDF, camera image or actual OCR output. The fifth line is a manual mark.
private val sampleText=listOf(
    "1|100,200,80,40|fixtureA|2026-12-25|001.2300|uX|fixture-context|原报告未提供|↑|~",
    "1|100,300,80,30|fixtureA|-|2.00|uX|fixture-context|-|-|0.5",
    "2|120,220,90,40|fixtureA|-|0.00|uX|fixture-context|0–9|原报告未提供|0",
    "2|300,350,70,20|fixtureB|2026-12-27|9.9900|uZ|other|-|原报告未提供|~",
    "3|10,10,100,100|fixtureA|2026-12-28|3.10|uY|fixture-context|reference text|-|~",
).joinToString("\n")
private fun ReportRow.freeze()=copy(rect=Collections.unmodifiableList(ArrayList(rect)))
private val sampleRows=sampleText.lines().map { line ->
    val c=line.split('|')
    fun field(i:Int)=c[i].takeUnless { it=="-" }.orEmpty()
    ReportRow(c[0].toInt(),c[1].split(',').map { it.toInt() },c[2],field(3),c[4],c[5],field(6),
        field(7),field(8),c[9].toFloatOrNull()).freeze()
}
private val sampleDigest=MessageDigest.getInstance("SHA-256").digest(sampleText.toByteArray()).joinToString("") {
    (it.toInt() and 255).toString(16).padStart(2,'0')
}
class ReportBook private constructor(val space:String,val document:String,val source:CareSource,
    val opened:Instant,private val steps:List<ReportStep>) {
    companion object {
        fun sample(space:String,document:String,source:CareSource,at:Instant):ReportBook {
            careRequire(careId.matches(space) && careId.matches(document) && careInstant(at))
            return ReportBook(space,document,source,at,emptyList())
        }
    }
    val digest get()=sampleDigest
    val candidates get()=sampleRows.take(4)
    val manual get()=sampleRows.last()
    val pending get()=candidates.indices.count { head(it)==null }
    fun history(index:Int)=steps.filter { it.edit.index==index }
    fun head(index:Int)=steps.lastOrNull { it.edit.index==index }
    fun active()=steps.associateBy { it.edit.index }.values.filter { it.version!=null && !it.voided }
    fun command(index:Int,action:ReviewAction,row:ReportRow?,operation:String?=null,reason:String=""):ReportEdit {
        val old=head(index)
        return ReportEdit(space,document,digest,index,action,row,operation,old?.version,old?.edit?.operation,reason)
    }
    val name get()="D0-synthetic.txt"
    val pages get()=3
    val issues get()=mapOf(3 to "failed")
    val byteCount get()=sampleText.toByteArray().size
    fun originalText()=sampleText

    fun apply(edit:ReportEdit,at:Instant):ReportBook {
        careRequire(edit.space==space,"session.locked")
        careRequire(edit.document==document && edit.digest==digest,"record.stateConflict")
        input(careInstant(at) && edit.index in sampleRows.indices)
        input(edit.row==null || edit.row.rect.size==4)
        val e=edit.copy(row=edit.row?.freeze())
        val old=head(e.index)
        val anchor=sampleRows[e.index]
        val decision=e.action==ReviewAction.CONFIRM || e.action==ReviewAction.SKIP
        if(decision) {
            careRequire(old==null,"record.stateConflict")
            input(e.operation==null && e.expected==null && e.parent==null && e.reason.isEmpty() && e.row!=null)
            if(e.action==ReviewAction.SKIP) input(e.index in candidates.indices && e.row==anchor)
        } else {
            input(e.operation!=null && careId.matches(e.operation))
            steps.firstOrNull { it.edit.operation==e.operation }?.let {
                careRequire(it.edit==e,"operation.conflict")
                return this
            }
            if(old?.version==null) throw CareRejection("record.stateConflict")
            careRequire(e.expected==old.version && e.parent==old.edit.operation,"record.revisionConflict")
            careRequire(old.voided==(e.action==ReviewAction.RESTORE),"record.stateConflict")
            input(cleanReport(e.reason,200) && e.reason.isNotBlank())
            input((e.action==ReviewAction.CORRECT)==(e.row!=null) && e.row!=old.row)
        }
        val row=e.row ?: old?.row ?: throw CareRejection("report.pdfInputInvalid")
        input(row.page==anchor.page && row.rect==anchor.rect && row.confidence==anchor.confidence)
        input(row.validReportRow(pages,e.action==ReviewAction.SKIP))
        careRequire(steps.size<1024,"storage.failed")
        val version=if(e.action==ReviewAction.SKIP) null else (old?.version ?: 0)+1
        return ReportBook(space,document,source,opened,steps+ReportStep(e,row,at,version))
    }
}

enum class ReportField { RECORDED, MISSING, NOT_PROVIDED }
const val REPORT_NOT_PROVIDED="原报告未提供"
fun reportField(text:String?)=when(text?.trim()) {
    null,"" -> ReportField.MISSING
    REPORT_NOT_PROVIDED -> ReportField.NOT_PROVIDED
    else -> ReportField.RECORDED
}
private fun input(ok:Boolean)=careRequire(ok,"report.pdfInputInvalid")
private fun cleanReport(s:String,n:Int)=s.codePointCount(0,s.length)<=n && s.none(Char::isISOControl) &&
    s.toByteArray().toString(Charsets.UTF_8)==s
private val reportNumber=Regex("""[0-9]{1,6}(\.[0-9]{1,4})?""")
internal fun ReportRow.validReportRow(pages:Int,pending:Boolean):Boolean {
    if(pages !in 1..40 || page !in 1..pages || rect.size!=4 || rect.any { it !in 0..1000 }) return false
    val (x,y,w,h)=rect
    if(w==0 || h==0 || x+w>1000 || y+h>1000) return false
    if(listOf(metric,unit,context,range,flag).any { it.trim()!=it || !cleanReport(it,96) }) return false
    if(metric.isEmpty() || unit.isEmpty() || !reportNumber.matches(value)) return false
    if(confidence!=null && (!confidence.isFinite() || confidence !in 0f..1f)) return false
    if(date.isEmpty()) return pending && confidence!=null
    return date.length==10 && runCatching {
        val day=java.time.LocalDate.parse(date)
        careDay(day) && day.toString()==date
    }.getOrDefault(false)
}
