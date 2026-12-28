package od1fixture
import java.io.File
private val domain = Domain.OBSERVATION
private val subject = "subject-a"
private val scope = Scope("target-a",subject)
private val manual = OriginKey(subject,domain,Source.Manual("replica-a","native-1"))
private val provider = OriginKey(subject,domain,Source.Provider("provider","cn","issuer","instance","native-1"))
private val file = OriginKey(subject,domain,Source.File("synthetic-byte-proof-a","locator-a"))
private fun origin(s:String):OriginKey = when(s) {
    "manual","manualCopy" -> manual.copy()
    "provider","providerBridge" -> provider.copy() // transport/view label absent from stable origin
    "providerOther" -> provider.copy(source=(provider.source as Source.Provider).copy(issuer="other"))
    "file" -> file
    "fileOther" -> file.copy(source=(file.source as Source.File).copy(locator="locator-b"))
    "fileNewHash" -> file.copy(source=(file.source as Source.File).copy(rawByteId="synthetic-byte-proof-b"))
    "foreign" -> manual.copy(subject="subject-b")
    "otherDomain" -> manual.copy(domain=Domain.SESSION)
    else -> error("unknown origin fixture")
}
private fun rev(o:OriginKey,r:String,p:String?,v:Int) = Revision(o,r,p,if(p==null) Action.ADD else Action.EDIT,v,RawProof(1,"raw-$r"),FactProof(1,"fact-$r"))
private val first=rev(manual,"r1",null,1)
private val second=rev(manual,"r2","r1",2)
private val other=rev(provider,"p1",null,1)
private val a=Batch(BatchIdentity("OD1","upload",scope,"bind",1,"source","a"),1,1,1,1,BatchProof(1,"batch-a"),
    Group(OperationKey(subject,domain,"replica-a","op-a"),GroupProof(1,"group-a"),listOf(first,second,other)))
private val b= a.copy(identity=a.identity.copy(batchId="b"), sequence=2, proof=BatchProof(1,"batch-b"),
    group=Group(a.group.key.copy(operationId="op-b"),GroupProof(1,"group-b"),listOf(rev(file,"file-1",null,1))))
private fun fixture(name:String): Batch = when (name) {
    "A" -> a; "B" -> b
    "AChanged" -> a.copy(proof=BatchProof(1,"changed-digest"))
    "AGroup" -> a.copy(group=a.group.copy(proof=GroupProof(1,"changed-group")))
    "ASeq" -> a.copy(sequence=3)
    "AOtherBatch" -> a.copy(identity=a.identity.copy(batchId="new-batch"),sequence=3,proof=BatchProof(1,"new-batch"))
    "AOtherBatchGroup" -> fixture("AOtherBatch").copy(group=fixture("AGroup").group)
    "AOtherBatchTrim" -> fixture("AOtherBatch").copy(group=a.group.copy(members=listOf(first,second)))
    "ARenew" -> a.copy(identity=a.identity.copy(binding="bind-new",generation=2,batchId="renewed"),proof=BatchProof(1,"renewed"))
    "BReused","BFresh" -> b.copy(identity=b.identity.copy(binding="bind-new",generation=2),sequence=1)
    "BSlot1" -> b.copy(sequence=1)
    "Clash" -> b.copy(group=b.group.copy(members=listOf(first.copy(fact=FactProof(1,"tampered-fact")))))
    "MissingParent" -> a.copy(group=a.group.copy(members=listOf(second,other)))
    "Duplicate" -> a.copy(group=a.group.copy(members=listOf(first,first)))
    "OldProtocol" -> a.copy(identity=a.identity.copy(protocol="R0"))
    "MapV2" -> a.copy(mappingVersion=2)
    "RawV2" -> a.copy(group=a.group.copy(members=listOf(first.copy(raw=RawProof(2,"raw-r1")))))
    "FactV2" -> a.copy(group=a.group.copy(members=listOf(first.copy(fact=FactProof(2,"fact-r1")))))
    "GroupV2" -> a.copy(group=a.group.copy(proof=GroupProof(2,"group-a")))
    "WireV2" -> a.copy(proof=BatchProof(2,"batch-a"))
    "ForeignFact" -> a.copy(group=a.group.copy(members=listOf(first.copy(origin=origin("foreign")))))
    "DomainFact" -> a.copy(group=a.group.copy(members=listOf(first.copy(origin=origin("otherDomain")))))
    "RawChangedOther" -> fixture("AOtherBatch").copy(group=a.group.copy(members=listOf(first.copy(raw=RawProof(1,"different")),second,other)))
    "RebindClash" -> fixture("Clash").copy(identity=fixture("ARenew").identity,sequence=1)
    "Fork","Next","Stale" -> b.copy(group=b.group.copy(members=listOf(rev(manual,"r3",if(name=="Fork") "r1" else "r2",if(name=="Stale") 2 else 3))))
    "ExactFact" -> b.copy(group=b.group.copy(members=listOf(first)))
    "Limit100","Limit101" -> a.copy(group=a.group.copy(members=(1..if(name=="Limit100") 100 else 101).map { rev(manual.copy(source=Source.Manual("replica-a","native-$it")),"initial",null,1) }))
    "Reordered" -> a.copy(group=a.group.copy(members=a.group.members.reversed()))
    "ReorderedOther" -> fixture("AOtherBatch").copy(group=fixture("Reordered").group)
    "OtherTarget" -> a.copy(identity=a.identity.copy(scope=scope.copy(target="target-b")))
    else -> error("unknown batch")
}
// TEST fixtures stand in for a trusted caller; no caller-supplied grant is a product authorization.
private fun permit(name:String,batch:Batch,mode:String) = Permit(mode!="revoked",if(mode=="wrongTarget") batch.identity.copy(scope=scope.copy(target="wrong")) else batch.identity,
    if(name in setOf("A","AChanged","AGroup","ASeq","ARenew","BReused","OtherTarget")) "permit-a" else "permit-$name", if(mode=="wrongBody") batch.copy(proof=BatchProof(1,"unapproved")) else batch)
private fun readProof(batch:Batch,mode:String)=ReadProof(mode !in setOf("denied","revoked"),
    if(mode=="wrongScope") batch.identity.scope.copy(target="wrong") else batch.identity.scope,
    batch.identity.binding,if(mode=="wrongGeneration") batch.identity.generation+1 else batch.identity.generation)
fun main(args:Array<String>) {
    var pass=0; var total=0
    for(line in File(args.single()).readLines().filter{it.isNotBlank()&&!it.startsWith("#")}.drop(1)) {
        val (id,commands,expected)=line.split('\t')
        val ledger=Ledger()
        val actual=commands.split(';').joinToString("|") { command ->
            val p=command.trim().split(' '); val name=p.getOrNull(1).orEmpty(); val mode=p.getOrNull(2).orEmpty()
            when(p[0]) {
                "origin" -> if(origin(name)==origin(mode)) "SAME" else "DISTINCT"
                "identity" -> if(fixture(name).identity==fixture(mode).identity) "SAME" else "DISTINCT"
                "operation" -> if(fixture(name).group.key==fixture(mode).group.key) "SAME" else "DISTINCT"
                "stats" -> ledger.stats()
                else -> {
                    val batch=fixture(name); val grant=permit(name,batch,mode); val proof=readProof(batch,mode)
                    when(p[0]){
                        "stage" -> ledger.stage(batch,grant)
                        "commit" -> ledger.settle(batch,grant,true,mode=="failSecond")
                        "reject" -> ledger.settle(batch,grant,false,false)
                        "lookup" -> ledger.lookup(batch,proof,false)
                        "reconcile" -> ledger.lookup(batch,proof,true)
                        "history" -> ledger.history(batch,proof)
                        "water" -> ledger.water(batch,proof)
                        else -> error("unknown command")
                    }
                }
            }
        }
        total++; if(actual==expected) pass++ else System.err.println("FAIL $id expected=$expected actual=$actual")
        println("$id\t$actual")
    }
    println("RESULT $pass/$total")
    check(pass==total)
}
