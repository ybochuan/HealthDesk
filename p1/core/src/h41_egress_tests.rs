//! H41: witness a real member snapshot before checking an unrelated output.
//! The owned weather fixture and the receiving peers are synthetic; these tests
//! do not grant production weather rights or exercise an Android device.
use crate::{Accounts, Diagnostics, Result, Storage, WeatherHistoryOwner};
use serde_json::json;
use std::fs;

pub(crate) struct W12Sentinel {
    id: String,
    link: String,
}
const PROVIDER: &str = "healthdesk-owned-fixture";
const POLICY: &str = "fixture-current-v1";
const TERMS: &str = "fixture-unrestricted-v1";
const ATTRIBUTION: &str = "HealthDesk synthetic fixture; no real weather";

impl W12Sentinel {
    pub(crate) fn seed(a: &mut Accounts, token: &str) -> Result<Self> {
        crate::network_policy::installation::initialize(a.network_root())?;
        a.p4_device_settings(token, Some(serde_json::from_value(json!({
            "expectedRevision":0,"weatherEnabled":true,"autoLocate":false,
            "notifyAlerts":false,"networkPaused":false,"city":"shenzhen",
            "favorites":["shenzhen"],"refresh":"manual"
        })).unwrap()))?;
        Self::seed_configured(a,token)
    }
    pub(crate) fn seed_configured(a:&mut Accounts,token:&str)->Result<Self>{
        let mut owner = WeatherHistoryOwner::default();
        let view = owner.dispatch_view(a, token, None, json!("Open"))?;
        let mut call = |a: &mut Accounts, request| owner.dispatch_view(a, token, view.as_str(), request);
        let s = call(a, json!({"Set":{"expected":0,"enabled":true}}))?;
        call(a, json!({"Activate":{"expected":s["revision"]}}))?;
        let r = call(a, json!("Receive"))?;
        let measurement = crate::id()?;
        let day = r[1]["cityDay"].as_str().unwrap();
        a.current()?.add(token, serde_json::from_value(json!({
            "id":measurement,"kind":"weight","date":day,"time":"08:00","zone":"Asia/Shanghai",
            "offset":480,"values":["61.20"],"context":"","note":""
        })).unwrap())?;
        let target = json!({"kind":"Measurement","id":measurement,"revision":1,"day":day});
        let p = call(a, json!({"Prepare":{"receipt":r[0],"targets":[target]}}))?;
        let saved = call(a, json!({"Confirm":p[0]}))?;
        assert_eq!(saved[1], true);
        let id = saved[0].as_str().unwrap().to_owned();
        assert!(crate::is_id(&id));
        // Detail reads back the persisted row from the active member's SQLCipher
        // archive by exact ID. An absent row or inert fixture must fail positively.
        let row = call(a, json!({"Detail":id}))?;
        assert_eq!(row[1], false);
        assert_eq!(row[0]["providerId"], PROVIDER);
        assert_eq!(row[0]["policyId"], POLICY);
        assert_eq!(row[0]["termsVersion"], TERMS);
        assert_eq!(row[0]["attributions"][0], ATTRIBUTION);
        assert!(row[0]["temperatureC"].is_number());
        assert_eq!(row[3], 1);
        let links = call(a, json!({"Page":{"query":{"Links":id},"cursor":null,"limit":5}}))?;
        let linked = &links[0][0]["Link"];
        assert_eq!(linked["snapshot"], id);
        assert_eq!(linked["target"], target);
        assert_eq!(linked["stale"], false);
        let link = linked["id"].as_str().unwrap().to_owned();
        assert!(crate::is_id(&link));
        Ok(Self { id, link })
    }

    pub(crate) fn unsupported_batch(&self, request: &serde_json::Value) -> serde_json::Value {
        let mut copy = request.clone();
        copy["weather_context"] = json!({"snapshot":self.id,"link":self.link,"provider":PROVIDER});
        copy
    }

    pub(crate) fn check_mobile_receipt(&self, receipt: &serde_json::Value, request: &serde_json::Value) {
        assert_eq!(receipt["batchId"].as_str().unwrap(), request["batch_id"].as_str().unwrap());
        let digest = receipt["digest"].as_str().unwrap();
        assert_eq!(digest.len(), 64);
        assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()));
        self.absent_from(&serde_json::to_vec(receipt).unwrap());
    }

    pub(crate) fn absent_from(&self, bytes: &[u8]) {
        for marker in [self.id.as_str(), self.link.as_str(), PROVIDER, POLICY, TERMS, ATTRIBUTION,
                       "temperatureC", "humidityPct", "weather_history_v1"] {
            assert!(!bytes.windows(marker.len()).any(|s| s == marker.as_bytes()),
                    "W12-only marker entered an unrelated output: {marker}");
        }
    }
}

#[test]
fn w12_h41_diagnostic_file_excludes_stored_environment() -> Result<()> {
    let root = std::env::temp_dir().join(format!("hd-h41-diagnostic-{}", crate::id()?));
    let result = (|| {
        let mut a = Accounts::new(root.clone())?;
        let m = a.authenticate("H41 synthetic", "Synthetic diagnostic family!", true)?;
        let t = a.enter(&m.token, &m.self_member_id)?.token;
        let sentinel = W12Sentinel::seed(&mut a, &t)?;
        let authority = a.capture_member(&t)?;
        a.settings_database_check(&t)?;
        let report = Diagnostics::new(false, Some("145.0.1.2".into()));
        a.revalidate_member(&authority)?;
        crate::export_diagnostics(&root, &report, || authority.check())?;
        let paths = fs::read_dir(root.join("support-diagnostics")).storage()?
            .collect::<std::io::Result<Vec<_>>>().storage()?;
        assert_eq!(paths.len(), 1);
        let file = paths[0].path();
        assert_eq!(file.extension().and_then(|e| e.to_str()), Some("json"));
        let bytes = fs::read(file).storage()?;
        assert_eq!(serde_json::from_slice::<Diagnostics>(&bytes).storage()?, report);
        sentinel.absent_from(&bytes);
        Ok(())
    })();
    let _ = fs::remove_dir_all(root);
    result
}
