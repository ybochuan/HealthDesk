// RED adapter: actual unchanged D2 fact/projection with old evidence coverage.
private fun d3Legacy(q:D3Request):D3Fact{
    val n=q.native;val p=q.proof
    val c=Context(Native(space=q.session.space,kind=n.kind,issuer=n.issuer,record=n.record,client=n.client,version=n.nativeVersion,
        rawValue=n.rawValue,unit=n.rawUnit,utc=n.observedUtc,offset=n.offsetSeconds,zone=n.originalZone),
        Proof(current=p.current,subject=p.subject,originalInstance=p.instance,verified=p.instanceProven,
        expectedKind=p.kind,expectedIssuer=p.issuer,expectedRecord=p.record),q.transportHint,q.regionHint)
    val r=fact(Revision(c,"native-rev:${n.nativeVersion}",null,q.raw?.toString(Charsets.UTF_8)))
    return D3Fact(r,if(r.bytes==null)null else origin(c).bytes)
}
private fun d3LegacyProjection(p:D3Projection,proof:D3ProjectionPermit)=projection(ApprovedProjection(proof.current,p.value))
fun evaluateD3(c:String)=d3Evaluate(c,::d3Legacy,::d3LegacyProjection)
