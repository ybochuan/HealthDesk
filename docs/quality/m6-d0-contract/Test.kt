package d0
import c2.Subject
import c2.Lease
import java.io.File
import java.security.MessageDigest
import kotlin.system.exitProcess
val member=Subject("fixture-a","member-a")
val other=Subject("fixture-a","member-b")
val otherAccount=Subject("fixture-b","member-a")
val lease=Lease(member,8)
fun id(n:Int)=n.toString(16).padStart(32,'0')
fun txt(s:String)=when{
 s=="-"->"";s=="@line"->"raw\nmark";s.startsWith("@emoji")->"😀".repeat(s.substring(6).toInt());else->s
}
fun row(c:List<String>)=LabRow(c[1].toInt(),c[2].split(',').map{it.toInt()},txt(c[3]),txt(c[4]),txt(c[5]),txt(c[6]),txt(c[7]),txt(c[8]),txt(c[9]),when(c[10]){"~"->null;"inf"->Float.POSITIVE_INFINITY;else->c[10].toFloat()})
fun tbl(d:File,n:String)=File(d,n).readLines().drop(1).map{it.split('\t')}
fun stamp(n:Int)="2026-12-29T00:"+n.toString().padStart(2,'0')+":00.000Z"
fun revision(i:Int,o:Int,e:Long,a:String,r:LabRow?)=Revision(id(o),i,e,a,r,"fixture",stamp(30))
fun Report.add(d:Decision)=copy(decisions=decisions+d,audit=audit+stamp(decisions.size+1))
fun Report.revise(r:Revision)=copy(revisions=revisions+r)
fun markerHash(upper:Boolean)=MessageDigest.getInstance("SHA-256").digest((if(upper)"%PDF-1.0\n% synthetic markers ONLY\n%%EOF\n" else "%PDF-1.0\n% synthetic markers only\n%%EOF\n").toByteArray(Charsets.UTF_8)).joinToString(""){"%02x".format(it)}
fun groupAlias(k:GroupKey)=when(k){GroupKey("fixtureA","uX","fixture-context")->"X";GroupKey("fixtureA","uY","fixture-context")->"Y";GroupKey("fixtureB","uZ","other")->"Z";else->"UNEXPECTED"}
fun main(args:Array<String>){
 val d=File(args[0]);val out=File(args[1]);var total=0;var failed=0
 fun check(key:String,ok:Boolean){total++;if(!ok){failed++;System.err.println("FAIL $key")}}
 val fields=tbl(d,"rows.tsv");val rows=fields.associate{it[0] to row(it)}
 fields.forEach{c->val r=rows.getValue(c[0]);check("fieldPending:"+c[0],validRow(r,3,true)==(c[12]=="1"));check("fieldConfirmed:"+c[0],validRow(r,3,false)==(c[14]=="1"))}
 val base=Report(id(77),"Synthetic metadata only.pdf",3,listOf("base","skipMissing","pendingDate","otherMetric").map{rows.getValue(it)},mapOf(3 to "failed"),emptyList(),emptyList(),listOf(stamp(0)))
 val digest="f27b9e529af766681a4a9b69df9502dcf42f85108dca4d3266512f08cf061ddd"
 val claim=MediaClaim(base.id,digest,"PDF","application/pdf",3,40)
 val evidence=OriginalEvidenceFixture(member,claim,true)
 val transcript=mutableListOf<String>();var report=base
 val timeline=tbl(d,"timeline.tsv")
 timeline.forEach{c->
  if(c[1]=="confirm"||c[1]=="skip")report=report.add(Decision(c[2].toInt(),rows.getValue(c[4]),c[1]=="skip"))
  else if(c[1]!="init")report=report.revise(revision(c[2].toInt(),c[5].toInt(),c[3].toLong(),c[1],rows[c[4]]))
  val view=project(lease,lease,member,evidence,claim,report)
  val wanted=if(c[6]=="-")emptyList()else c[6].split(';').map{it.split(':')}
  val headsOk=view!=null&&view.heads.size==wanted.size&&wanted.all{h->
   val i=h[0].toInt();val decision=report.decisions.first{it.index==i};val initialAt=report.audit[1+report.decisions.indexOf(decision)]
   view.heads.any{p->p.index==i&&p.initial==decision&&p.initialAudit==initialAt&&p.candidate==base.candidates.getOrNull(i)&&p.current==rows[h[1]]&&p.version==(h[2].toLongOrNull())&&p.voided==(h[3]=="v")&&p.revisions==report.revisions.filter{it.index==i}&&p.initial.skip==(h[3]=="s")}
  }
  val group=if(view==null)"NO_VIEW"else series(view).sortedBy{groupAlias(it.key)}.joinToString(";"){groupAlias(it.key)+":"+it.points.joinToString(","){p->p.index.toString()}}.ifEmpty{"-"}
  check("timeline:"+c[0],headsOk&&view?.sourceCandidates==base.candidates&&view?.issues==base.issues&&view?.original==claim&&view?.pending==c[7].toInt()&&group==c[8])
  transcript+=c[0]+":"+(if(headsOk)c[6]else"BAD_HEADS")+":"+(view?.pending?:-1)+":"+group
 }
 val one=base.add(Decision(0,rows.getValue("base"),false))
 val skip=base.add(Decision(1,rows.getValue("skipMissing"),true))
 val voided=one.revise(revision(0,1,1,"voidResult",null))
 val cases=listOf(
 "page-zero" to base.copy(pages=0),"page-41" to base.copy(pages=41),"bad-name" to base.copy(name="bad/name.pdf"),"blank-name" to base.copy(name="   "),
 "candidate-501" to base.copy(candidates=List(501){rows.getValue("base")}),
 "sparse-initial-index" to base.add(Decision(5,rows.getValue("manual"),false)),
 "manual-skip" to base.add(Decision(4,rows.getValue("manual"),true)),
 "duplicate-initial-index" to one.add(Decision(0,rows.getValue("base"),false)),
 "audit-count" to one.copy(audit=one.audit.dropLast(1)),
 "skip-mutated-original" to base.add(Decision(1,rows.getValue("changedSkip"),true)),
 "confirm-undated" to base.add(Decision(2,rows.getValue("pendingDate"),false)),
 "issue-kind" to base.copy(issues=mapOf(3 to "clean")),
 "issue-zero-page" to base.copy(issues=base.issues+(0 to "failed")),
 "issue-with-candidate" to base.copy(issues=base.issues+(1 to "noCandidates")),
 "manual-beyond-500" to base.copy(candidates=List(500){rows.getValue("base")}).add(Decision(500,rows.getValue("manual"),false)),
 "revision-pending" to base.revise(revision(0,7,1,"correct",rows["baseUnitCorrection"])),
 "revision-skipped" to skip.revise(revision(1,7,1,"voidResult",null)),
 "stale-revision" to one.revise(revision(0,7,2,"voidResult",null)),
 "duplicate-operation" to voided.revise(revision(0,1,2,"reinstate",null)),
 "correct-move-page" to one.revise(revision(0,7,1,"correct",rows["movedAnchor"])),
 "correct-move-rect" to one.revise(revision(0,7,1,"correct",rows["movedRect"])),
 "correct-unchanged" to one.revise(revision(0,7,1,"correct",rows["base"])),
 "correct-voided" to voided.revise(revision(0,7,2,"correct",rows["baseUnitCorrection"])),
 "void-with-row" to one.revise(revision(0,7,1,"voidResult",rows["base"])),
 "reinstate-active" to one.revise(revision(0,7,1,"reinstate",null)),
 "revision-empty-reason" to one.revise(revision(0,7,1,"voidResult",null).copy(reason="")),
 "revision-bad-at" to one.revise(revision(0,7,1,"voidResult",null).copy(at="bad")),
 // Candidate intentionally requires stable initial anchor and valid original audit timestamp syntax.
 "initial-anchor-move" to base.add(Decision(0,rows.getValue("movedAnchor"),false)),
 "audit-content" to one.copy(audit=listOf(stamp(0),"not-a-timestamp"))
 )
 cases.forEach{(name,r)->check("metadata:"+name,!validReport(r))}
 check("metadata-base-valid",validReport(base))
 check("synthetic-hash-known",markerHash(false)==digest)
 check("synthetic-hash-changed",markerHash(true)=="4513e8b4e1de8f247e5291da191372cdec2b62a4c0919761067f6b716e8e66b7"&&markerHash(true)!=digest)
 check("scope-own",gate(lease,lease,member,evidence,claim,base)==Gate.READY_SYNTHETIC)
 check("scope-wrong-member",gate(lease,lease,other,evidence,claim,report)==Gate.DENIED_SCOPE)
 check("scope-wrong-account",gate(lease,lease,otherAccount,evidence,claim,report)==Gate.DENIED_SCOPE)
 check("scope-locked",gate(lease,lease.copy(active=false),member,evidence,claim,report)==Gate.DENIED_SCOPE)
 check("scope-stale",gate(lease,lease.copy(epoch=9),member,evidence,claim,report)==Gate.DENIED_SCOPE)
 check("proof-wrong-member",gate(lease,lease,member,evidence.copy(owner=other),claim,report)==Gate.DENIED_SCOPE)
 check("proof-absent",gate(lease,lease,member,null,claim,report)==Gate.NEEDS_ORIGINAL_PROOF)
 check("proof-not-verified",gate(lease,lease,member,evidence.copy(pdfStructureVerified=false),claim,report)==Gate.NEEDS_ORIGINAL_PROOF)
 val photo=claim.copy(kind="PHOTO",mime="image/jpeg")
 check("photo-not-pdf-even-filename",gate(lease,lease,member,OriginalEvidenceFixture(member,photo,false),photo,report)==Gate.MEDIA_NOT_PDF)
 check("photo-mime-not-enough",gate(lease,lease,member,OriginalEvidenceFixture(member,photo.copy(mime="application/pdf"),true),photo.copy(mime="application/pdf"),report)==Gate.MEDIA_NOT_PDF)
 check("photo-claim-original-mismatch",gate(lease,lease,member,OriginalEvidenceFixture(member,photo,true),claim,report)==Gate.MEDIA_NOT_PDF)
 check("digest-mismatch",gate(lease,lease,member,evidence,claim.copy(digest=markerHash(true)),report)==Gate.NEEDS_ORIGINAL_PROOF)
 check("digest-noncanonical",gate(lease,lease,member,evidence,claim.copy(digest=digest.uppercase()),report)==Gate.NEEDS_ORIGINAL_PROOF)
 check("report-id-mismatch",gate(lease,lease,member,evidence,claim,report.copy(id=id(78)))==Gate.NEEDS_ORIGINAL_PROOF)
 check("report-page-mismatch",gate(lease,lease,member,evidence,claim,report.copy(pages=4))==Gate.NEEDS_ORIGINAL_PROOF)
 check("original-length-mismatch",gate(lease,lease,member,evidence,claim.copy(bytes=41),report)==Gate.NEEDS_ORIGINAL_PROOF)
 check("project-stale-no-view",project(lease,lease.copy(epoch=9),member,evidence,claim,report)==null)
 check("project-photo-no-view",project(lease,lease,member,OriginalEvidenceFixture(member,photo,true),photo,report)==null)
 check("project-moved-initial-no-view",project(lease,lease,member,evidence,claim,base.add(Decision(0,rows.getValue("movedAnchor"),false)))==null)
 check("pending-no-trend",project(lease,lease,member,evidence,claim,base)?.let{it.pending==4&&series(it).isEmpty()}==true)
 check("skipped-no-version-or-trend",project(lease,lease,member,evidence,claim,skip)?.let{it.heads.single().version==null&&series(it).isEmpty()&&it.pending==3}==true)
 check("initial-no-op-invented",project(lease,lease,member,evidence,claim,one)?.heads?.singleOrNull()?.let{it.initialAudit==stamp(1)&&it.revisions.isEmpty()&&it.version==1L}==true)
 check("original-reference-raw-fields",project(lease,lease,member,evidence,claim,one)?.heads?.singleOrNull()?.let{it.current.value=="001.2300"&&it.current.unit=="uX"&&it.current.range=="原报告未提供"&&it.current.flag=="↑"}==true)
 check("reference-empty",fieldState("")=="notRecorded")
 check("reference-null",fieldState(null)=="notRecorded")
 check("reference-not-provided",fieldState("原报告未提供")=="notProvided")
 check("reference-recorded",fieldState("source reference C")=="recorded")
 check("flag-recorded-no-classification",fieldState("↑")=="recorded")
 val mutableRect=base.candidates[0].rect.toMutableList()
 val mutableCandidates=base.candidates.toMutableList().also{it[0]=it[0].copy(rect=mutableRect)}
 val snap=project(lease,lease,member,evidence,claim,base.copy(candidates=mutableCandidates))
 mutableRect.clear();mutableCandidates.clear()
 check("immutable-raw-anchors",snap?.sourceCandidates==base.candidates)
 out.writeText(transcript.joinToString("\n",postfix="\n"))
 println("Kotlin D0 assertions=$total failed=$failed (rows=${fields.size*2}, timeline=${timeline.size}, metadata=${cases.size})")
 if(failed!=0)exitProcess(1)
}
