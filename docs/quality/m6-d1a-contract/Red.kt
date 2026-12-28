package d1a
import c2.Subject
import c2.Lease
import java.time.LocalDate
fun validFields(r:Row)=false
fun gate(a:Lease,b:Lease,owner:Subject,r:Row,claims:List<String>)=Gate.DENIED_SCOPE
fun project(a:Lease,b:Lease,e:List<Event>):List<Head>?=null
fun ordinaryCases(h:List<Head>):List<Case> = emptyList()
fun completedDays(r:Course,until:LocalDate):Long?=null
fun summary(c:List<Case>,until:LocalDate)=EpisodeSummary(0,0,0,emptyMap())
