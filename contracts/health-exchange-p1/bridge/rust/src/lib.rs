// Test-only: include byte-verified frozen desktop source, not a replacement.
#[cfg(test)]
mod tests {
    mod r0 { include!(concat!(env!("FROZEN_BRIDGE_ROOT"),"/p1/core/src/ingest_contract/r0_shared.rs")); }
    use serde_json::Value;
    const MANUAL: &[u8] = include_bytes!("../../fixtures/manual-weight.json");
    const SOURCE: &[u8] = include_bytes!("../../fixtures/source-r0-fixture.json");
    fn change(bytes:&[u8],from:&str,to:&str)->Vec<u8> {
        std::str::from_utf8(bytes).unwrap().replace(from,to).into_bytes()
    }
    #[test] fn actual_r0_manual_is_device_only() {
        assert!(r0::read_batch(MANUAL).is_err());
        let batch=r0::read_with_policy(MANUAL,true).unwrap();
        assert_eq!(batch["source"]["namespace"],r0::MANUAL_WEIGHT);
        let p=r0::project_batch(&batch).unwrap();
        assert_eq!(p.len(),1); assert_eq!(p[0].view["date"],"2026-12-27");
    }
    #[test] fn actual_r0_candidate_namespace_never_accepted() {
        assert!(r0::read_with_policy(&change(MANUAL,"android.manual.weight","candidate.hc"),true).is_err());
        assert!(r0::read_batch(&change(SOURCE,"fixture.scale","candidate.hc")).is_err());
        assert!(r0::read_with_policy(&change(SOURCE,"fixture.scale","candidate.hc"),true).is_err());
    }
    #[test] fn actual_r0_manual_requires_weight_and_zone() {
        assert!(r0::read_with_policy(&change(MANUAL,"Asia/Shanghai","Not/AZone"),true).and_then(|b|r0::project_batch(&b)).is_err());
        assert!(r0::read_with_policy(&change(SOURCE,"fixture.scale","android.manual.weight"),true).is_err());
        let mut b:Value=serde_json::from_slice(MANUAL).unwrap();
        b["events"][0]["payload"]["at"]["zone"]=Value::Null;
        assert!(r0::read_with_policy(&serde_json::to_vec(&b).unwrap(),true).is_err());
    }
    #[test] fn actual_r0_offset_only_and_closed_dst_day_shapes() {
        let (batch,views)=r0::decode(SOURCE).unwrap();
        assert_eq!(views.len(),3);
        assert_eq!(batch["events"][0]["payload"]["at"]["zone"],Value::Null);
        assert_eq!(batch["events"][0]["payload"]["value"],"62001.0");
        assert_eq!(views[0]["date"],"2026-12-27");
        assert_eq!(batch["events"][1]["payload"]["end"]["zone"],Value::Null);
        assert_eq!(batch["events"][2]["payload"]["value"],0);
    }
    #[test] fn actual_r0_delete_and_unknown_type_never_transferred() {
        assert!(r0::read_batch(&change(SOURCE,"\"op\":\"upsert\"","\"op\":\"delete\"")).is_err());
        assert!(r0::read_batch(&change(SOURCE,"\"kind\":\"weight\"","\"kind\":\"pulse\"")).is_err());
    }
}
