package c2
import java.time.LocalDateTime
import java.time.LocalDate
fun validFields(row:Row, cutoff:LocalDateTime):Boolean=false
fun gate(captured:Lease,current:Lease,subject:Subject,row:Row,cutoff:LocalDateTime):Gate=Gate.DENIED_SCOPE
fun project(captured:Lease,current:Lease,events:List<Event>,cutoff:LocalDateTime):List<Head>?=null
fun stats(heads:List<Head>,end:LocalDate,days:Int):Stats=Stats(0,0,0,0,emptyList())
fun startTimer(captured:Lease,current:Lease,nowMs:Long):TimerDraft?=null
fun stopTimer(draft:TimerDraft,current:Lease,nowMs:Long):TimerDraft?=null
fun prepareTimedDraft(draft:TimerDraft,current:Lease,row:Row,cutoff:LocalDateTime):Row?=null
