package d0
import c2.Subject
data class LabRow(val page:Int,val rect:List<Int>,val metric:String,val date:String,val value:String,val unit:String,val context:String,val range:String,val flag:String,val confidence:Float?)
data class Decision(val index:Int,val row:LabRow,val skip:Boolean)
data class Revision(val operation:String,val index:Int,val expected:Long,val action:String,val row:LabRow?,val reason:String,val at:String)
data class Report(val id:String,val name:String,val pages:Int,val candidates:List<LabRow>,val issues:Map<Int,String>,val decisions:List<Decision>,val revisions:List<Revision>,val audit:List<String>)
// Fixture-only descriptor of externally verified, current local source metadata.
// This is NOT a media permission, cryptographic proof, wire schema or new original store.
data class MediaClaim(val id:String,val digest:String,val kind:String,val mime:String,val pages:Int,val bytes:Long)
data class OriginalEvidenceFixture(val owner:Subject,val media:MediaClaim,val pdfStructureVerified:Boolean)
enum class Gate{READY_SYNTHETIC,DENIED_SCOPE,MEDIA_NOT_PDF,NEEDS_ORIGINAL_PROOF,INVALID_METADATA}
data class ResultHead(val index:Int,val initial:Decision,val initialAudit:String,val candidate:LabRow?,val current:LabRow,val version:Long?,val voided:Boolean,val revisions:List<Revision>)
data class View(val original:MediaClaim,val sourceCandidates:List<LabRow>,val issues:Map<Int,String>,val pending:Int,val heads:List<ResultHead>)
data class GroupKey(val metric:String,val unit:String,val context:String)
data class Point(val index:Int,val row:LabRow)
data class Group(val key:GroupKey,val points:List<Point>)
