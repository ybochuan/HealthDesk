// RED bridge exercises actual unchanged D2 implementation, not simulated success.
fn d3_legacy(q:D3Request)->D3Fact{
    let n=q.native;let p=q.proof;
    let c=Context{native:Native{space:q.session.space,kind:n.kind,issuer:n.issuer,record:n.record,client:n.client,version:n.native_version,raw_value:n.raw_value,unit:n.raw_unit,utc:n.observed_utc,offset:n.offset_seconds,zone:n.original_zone},
        proof:Proof{current:p.current,subject:p.subject,original_instance:p.instance,verified:p.instance_proven,expected_kind:p.kind,expected_issuer:p.issuer,expected_record:p.record},transport_hint:q.transport_hint,region_hint:q.region_hint};
    // D2 fixture fields use static strings; leak only bounded synthetic test inputs in this short-lived process.
    let rev=Box::leak(format!("native-rev:{}",n.native_version.map(|v|v.to_string()).unwrap_or("null".into())).into_boxed_str());
    let raw=q.raw.map(|b|&*Box::leak(string(&b).into_boxed_str()));
    let result=fact(&Revision{context:c.clone(),revision:rev,parent:None,original_raw:raw});
    let key=if result.bytes.is_some(){origin(&c).bytes}else{None};
    D3Fact{result,origin_key:key}
}
fn d3_legacy_projection(p:D3Projection,proof:D3ProjectionPermit)->Canon{projection(ApprovedProjection{current:proof.current,value:p.value})}
fn evaluate_d3(c:&str)->String{d3_evaluate(c,d3_legacy,d3_legacy_projection)}
