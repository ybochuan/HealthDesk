package visitfixture

import java.io.File
import java.time.*
import java.util.UUID
import org.healthdesk.care.*

private fun id(n:Int)=UUID(0,n.toLong()).toString()
private fun short(key:String)=UUID.fromString(key).leastSignificantBits
private fun text(value:String)=value.toByteArray().joinToString("") { (it.toInt() and 255).toString(16).padStart(2,'0') }
private val actions=mapOf("create" to EncounterAction.CREATE,"correct" to EncounterAction.EDIT,
    "voidResult" to EncounterAction.VOID,"reinstate" to EncounterAction.RESTORE)
private val follow=mapOf("create" to CareAction.ADD,"postpone" to CareAction.POSTPONE,
    "dismiss" to CareAction.DISMISS,"restore" to CareAction.RESTORE)
fun main(args:Array<String>) {
    val source=CareSource.SELF_MANUAL
    val now=LocalDateTime.parse("2026-12-29T12:00")
    val at=now.toInstant(ZoneOffset.UTC)
    var visits=EncounterBook(id(99),source)
    var care=CareBook(visits.space)
    File(args[0]).readLines().forEachIndexed { n,line ->
        val c=line.split('|').map { it.replace("\\n","\n") }
        val record=id(c[1].toInt());val op=id(101+n)
        if(c[0]=="visit") {
            val row=if(c.size==5) null else EncounterRow(c[5],c[6],c[7],c[8],c[9],c[10],c[11],c[12],c[13])
            val e=visits.command(record,op,actions.getValue(c[2]),row,c[4])
            check(e.expected==c[3].toInt())
            val v=visits.apply(e,now,at).history(record).last()
            visits=EncounterCodec.replay(visits,op,EncounterCodec.encode(v))
            check(visits.history(record).last()==v)
        } else {
            val workspace=FollowWorkspace.from(care)
            check(workspace.history(record).size==c[3].toInt())
            val action=follow.getValue(c[2])
            val e=if(action==CareAction.ADD) workspace.create(record,op,c[5],c[4])
                else workspace.revise(record,op,action,c[5],c[4].ifEmpty { "local audit" })
            check(e.expected==care.revisions.size)
            care=care.apply(e,source,at)
        }
        val dates=mutableListOf<String>()
        val v=visits.heads.joinToString(";") { head ->
            val key=short(head.edit.record)
            val r=head.row
            if(!head.voided) dates+="encounter:$key:${r.date}:manual"
            val fields=listOf(r.date,r.hospital,r.department,r.doctor,r.reason,r.diagnosis,r.advice,r.revisit,r.note)
            val log=visits.history(head.edit.record).map {
                val e=it.edit
                listOf(short(e.operation),e.expected,actions.entries.single { it.value==e.action }.key,text(e.reason)).joinToString(":")
            }
            (listOf(key,head.voided)+fields.map(::text)+log).joinToString(",")
        }
        // Desktop sorts by status and due. Mobile FollowPanel retains its original journal order.
        val w=FollowWorkspace.from(care)
        val f=w.plans.sortedWith(compareBy({ (it.value as FollowPlan).status.ordinal },{ (it.value as FollowPlan).due }))
            .joinToString(";") { h ->
                val p=h.value as FollowPlan
                check(p.link==null && p.completion==null)
                val key=short(h.edit.record)
                dates+="plan:$key:${p.due}:plan"
                val log=w.history(h.edit.record).asReversed().mapIndexed { rev,a ->
                    val e=a.edit
                    val reason=when(e.action) {
                        CareAction.ADD -> (a.value as FollowPlan).reason
                        CareAction.POSTPONE -> e.reason
                        else -> ""
                    }
                    listOf(short(e.operation),rev,follow.entries.single { it.value==e.action }.key,text(reason)).joinToString(":")
                }
                (listOf(key,if(p.status==FollowStatus.OPEN) "open" else "dismiss",p.due,text(p.reason))+log).joinToString(",")
            }
        println(listOf(n+1,v,f,dates.sorted().joinToString(";")).joinToString("|"))
    }
}
