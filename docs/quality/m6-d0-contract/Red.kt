package d0
import c2.Subject
import c2.Lease
fun validRow(r:LabRow,pages:Int,pending:Boolean)=false
fun validReport(r:Report)=false
fun gate(a:Lease,b:Lease,owner:Subject,e:OriginalEvidenceFixture?,c:MediaClaim,r:Report)=Gate.DENIED_SCOPE
fun project(a:Lease,b:Lease,owner:Subject,e:OriginalEvidenceFixture?,c:MediaClaim,r:Report):View?=null
fun series(v:View):List<Group> = emptyList()
fun fieldState(s:String?):String="notRecorded"
