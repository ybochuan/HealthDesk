// W-S2 closed native mode contract, checked on actual production source.
// Runtime tests live in the independent Rust harness; these checks catch
// missing call-site fences even when the cloud cannot compile Tauri.
const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const src=path.resolve(__dirname,'../../src');
const read=p=>fs.readFileSync(path.join(src,p),'utf8');
function afterFn(p,n,occ=0){
 const s=read(p), hits=[...s.matchAll(new RegExp('\\bfn\\s+'+n+'\\b','g'))];assert(hits[occ],p+' '+n);
 const at=hits[occ].index, brace=s.indexOf('{',at);assert(brace>=0);
 return s.slice(brace+1,brace+900);
}
const requires=(p,n,token='require_legacy_weather_access',occ=0)=>assert(afterFn(p,n,occ).includes(token),p+' '+n+' must check '+token);
test('immutable shared-service production mode with explicit test-only compatibility',()=>{
 const mode=read('weather_access.rs');
 assert.match(mode,/enum WeatherAccessMode\s*\{\s*SharedService,\s*#\[cfg\(test\)\]\s*Compatibility/);
 assert.match(mode,/fn mode\(\) -> WeatherAccessMode\s*\{\s*#\[cfg\(test\)\]/);
 assert.match(mode,/WeatherAccessMode::SharedService\s*\}/);
 assert.match(mode,/#\[cfg\(test\)\]\s*pub\(crate\) fn legacy_fixture_scope/);
 assert.doesNotMatch(mode,/std::env|feature\s*=|debug_assertions|serde|tauri::command/);
 assert.doesNotMatch(read('main.rs'),/legacy_fixture_scope|WeatherAccessMode::Compatibility/);
});
test('legacy main window discovery and every positive old route stop before account or transport',()=>{
 for(const n of ['p4_weather_credentials_available','p4_commercial_weather_available','p4_commercial_weather_products','p4_weather_live_available','p4_air_live_available'])requires('main.rs',n,'legacy_weather_access_available');
 for(const n of ['p4_weather_credential','p4_save_weather_credential_host','p4_save_weather_credential_key','p4_revoke_weather_credential_key','p4_commercial_weather_quota_status','activate_p4_commercial_weather_quota','prepare_p4_commercial_weather','start_p4_commercial_weather','prepare_p4_weather_live','start_p4_weather_live','prepare_p4_air_live','start_p4_air_live'])requires('main.rs',n);
});
test('actual legacy owner, account credentials and local OS-key read are gated too',()=>{
 for(const p of ['p4_weather_live.rs','p4_air_live.rs','p4_weather_commercial.rs'])for(const n of ['prepare','start','run','validate_delivery'])requires(p,n);
 for(const n of ['saved_weather_credential','weather_credential_current','resolve_weather_with','resolve_weather_credential','p4_weather_credential','p4_save_weather_credential_host','p4_save_weather_credential_key','save_weather_key_with','p4_revoke_weather_credential_key','revoke_weather_key_with'])requires('p4_weather_credentials.rs',n);
 requires('network_policy/credentials.rs','read_weather_secret');
});
test('policy grants, single-use dispatch and key permit refuse old purpose independent of UI',()=>{
 requires('network_policy/grants.rs','valid_request','legacy_weather');
 requires('network_policy/grants.rs','verify_request','legacy_weather');
 requires('network_policy/jobs.rs','consume_for','legacy_weather',0);
 requires('network_policy/jobs.rs','consume_weather_for');
 requires('network_policy/jobs.rs','after_connect');
 requires('network_policy/jobs.rs','consume_for','require_legacy_weather_access',1);
});
test('old endpoints and actual send fence are blocked without weakening AI',()=>{
 for(const [p,n] of [['network_policy/endpoint.rs','weather'],['network_policy/endpoint/qweather.rs','prepare'],['network_policy/endpoint/qweather.rs','prepare_extended'],['network_policy/endpoint/weatherapi.rs','prepare']])requires(p,n);
 requires('network_policy/transport.rs','actual_gate','legacy_weather');
 requires('network_policy/transport.rs','execute_with_auth','legacy_weather');
 requires('network_policy/transport.rs','execute_qweather_with');
 requires('network_policy/transport.rs','execute_weatherapi_with');
});
test('old preference and new metadata/history routes remain local; negative revoke/cleanup unchanged',()=>{
 for(const n of ['p4_weather_providers','p4_location_available','prepare_p4_location','p4_weather_history','p4_weather_legacy_status','p4_weather_service_capabilities','cancel_p4_commercial_weather','cancel_p4_weather_live','cancel_p4_air_live'])assert.doesNotMatch(afterFn('main.rs',n).split('\n#[cfg')[0],/require_legacy_weather_access/);
 assert.doesNotMatch(afterFn('p4_weather_credentials.rs','weather_legacy_metadata'),/require_legacy_weather_access|WindowsCredentials|read_weather_secret/);
 assert.match(read('p4_weather/service_legacy.rs'),/cleanup_available:\s*false/);
 assert.match(read('p4_weather/service_owner.rs'),/runtime_available:\s*false/);
});
