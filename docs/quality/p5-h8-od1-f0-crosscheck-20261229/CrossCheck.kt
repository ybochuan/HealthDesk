package od1fixture

import java.time.Instant
import org.healthdesk.preview.sdkComparableVersion
import org.healthdesk.source.SourceMomentV1
import org.healthdesk.source.TimeEvidenceKindV1

// Observations of unchanged F0 prototypes, not assertions of final admission.
private val origin=OriginKey("subject",Domain.OBSERVATION,Source.Provider("hc","region-fixture","issuer","store-fixture","id"))
private val first=Revision(origin,"r1",null,Action.ADD,1,RawProof(1,"raw-r1"),FactProof(1,"fact-r1"))
private val second=Revision(origin,"r2","r1",Action.EDIT,2,RawProof(1,"raw-r2"),FactProof(1,"fact-r2"))
private fun group(members:List<Revision>)=Group(OperationKey("subject",Domain.OBSERVATION,"author","op"),GroupProof(1,"group"),members)
private fun batch(name:String, members:List<Revision>)=Batch(BatchIdentity("OD1","upload",Scope("target","subject"),"binding",1,"transport-instance",name),
    1,1,1,1,BatchProof(1,"batch-"+name),group(members))
private fun permit(b:Batch)=Permit(true,b.identity,"permit-"+b.identity.batchId,b)
private fun read(b:Batch)=ReadProof(true,b.identity.scope,b.identity.binding,b.identity.generation)
private fun accepted(b:Batch):String {
    val l=Ledger()
    return listOf(l.stage(b,permit(b)),l.settle(b,permit(b),true,false),l.stats()).joinToString("|")
}

fun main(){
    var count=0
    fun witness(name:String,actual:String,expected:String){
        check(actual==expected){"$name expected=$expected actual=$actual"}
        count++
        println("$name\t$actual")
    }
    val ordered=batch("a",listOf(first,second))
    val reversed=batch("b",listOf(second,first))
    witness("ordered-fresh",accepted(ordered),"STAGED|SIM_COMMITTED|1,2,1,1")
    witness("reversed-fresh",accepted(reversed),"STAGED|MISSING_PARENT|0,0,0,0")
    run {
        val l=Ledger()
        witness("reverse-first-then-ordered",listOf(l.stage(reversed,permit(reversed)),
            l.settle(reversed,permit(reversed),true,false),l.stage(ordered,permit(ordered)),l.stats()).joinToString("|"),
            "STAGED|MISSING_PARENT|RECONCILE_ORIGINAL|0,0,0,0")
    }
    run {
        val l=Ledger()
        witness("ordered-known-then-reverse",listOf(l.stage(ordered,permit(ordered)),
            l.settle(ordered,permit(ordered),true,false),l.lookup(ordered,read(ordered),true),
            l.stage(reversed,permit(reversed)),l.stats()).joinToString("|"),
            "STAGED|SIM_COMMITTED|HISTORICAL_PROOF|OP_REPLAY|1,2,1,1")
    }
    val missing=sdkComparableVersion("client",0)
    val noClient=sdkComparableVersion(null,17)
    val longVersion=sdkComparableVersion("client",9007199254740992L)
    val fitsLongNotInt=sdkComparableVersion("client",2147483648L)
    witness("native-source-version",listOf(missing,noClient,longVersion,fitsLongNotInt).joinToString("|"),
        "null|null|9007199254740992|2147483648")
    witness("old-D-source-version-jvm-type",Revision::class.java.getDeclaredField("sourceVersion").type.name,"int")
    val utc=Instant.parse("2026-11-01T06:00:00Z")
    val t1=checkNotNull(SourceMomentV1.of(utc,null,null))
    val t2=checkNotNull(SourceMomentV1.of(utc,0,null))
    val t3=checkNotNull(SourceMomentV1.of(utc,28800,null))
    val t4=checkNotNull(SourceMomentV1.of(utc,28800,"Asia/Shanghai"))
    witness("same-utc-distinct-original-time",listOf(t1.kind,t2.kind,t3.kind,t4.kind,
        setOf(t1,t2,t3,t4).size).joinToString("|"),"UTC_ONLY|OFFSET_ONLY|OFFSET_ONLY|IANA_AND_OFFSET|4")
    witness("unrepresentable-time-empty",listOf(SourceMomentV1.of(utc.plusNanos(1),28800,null),
        SourceMomentV1.of(utc,54000,null),SourceMomentV1.of(utc,null,"Asia/Shanghai")).joinToString("|"),"null|null|null")
    println("OBSERVED $count/8 (not final acceptance)")
}
