import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const read = path => readFileSync(new URL(path,import.meta.url),'utf8')
const main=read('../../core/src/main.rs'),owner=read('../../core/src/p4_weather_live.rs'),cargo=read('../../core/Cargo.toml')
test('historical manual forecast remains separately compiled but shared mode keeps it closed',()=>{
 assert.match(cargo,/^p4-weather-providers-candidate=\["p4-settings-candidate"\]/m)
 assert.match(cargo,/^p4-forecast-live-candidate=\["p4-weather-providers-candidate"\]/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-weather-providers-candidate/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-forecast-live-candidate/m)
 assert.match(main,/fn p4_weather_live_available\(.*\)[^{]*\{\s*healthdesk::legacy_weather_access_available\(\) && window\.label\(\) == MAIN_WINDOW && cfg!\(all\(debug_assertions, feature = "p4-forecast-live-candidate"\)\)/)
 for(const name of ['prepare_p4_weather_live','start_p4_weather_live','cancel_p4_weather_live']){
  assert.match(main,new RegExp('#\\[cfg\\(all\\(debug_assertions, feature = "p4-forecast-live-candidate"\\)\\)\\]\\s*#\\[tauri::command\\]\\s*(?:async )?fn '+name+'\\('))
  assert.match(main,new RegExp('#\\[cfg\\(all\\(debug_assertions, feature = "p4-forecast-live-candidate"\\)\\)\\]\\s*'+name+','))
 }
 assert.match(main,/compile_error!\("Build live weather and synthetic weather smoke separately"\)/)
})
test('native traffic uses only scoped frozen plans, one confirmation and revalidated delivery',()=>{
 assert.match(owner,/if !confirmed/)
 assert.match(owner,/job\.disable_retries\(\)/)
 assert.match(owner,/slots\.clear\(\); \/\/ single definitive IPC publication/)
 assert.match(main,/P4_FORECAST_LIVE\.validate_delivery\(state\.inner\(\),&token,&ticket,&\|\|check_stamp\(stamp\)\)\?/)
 assert.match(main,/P4_FORECAST_LIVE\.start\(accounts\.inner\(\),&run_token,&run_ticket,confirmed,&\|\|check_stamp\(stamp\)\)/)
 assert.doesNotMatch(owner,/ureq::|reqwest::|Command::new\(/)
})
test('historical air candidate remains separately compiled and shared mode keeps it closed',()=>{
 const air=read('../../core/src/p4_air_live.rs')
 assert.match(cargo,/^p4-air-live-candidate=\["p4-forecast-live-candidate"\]/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-air-live-candidate/m)
 assert.match(main,/fn p4_air_live_available\(.*\)[^{]*\{\s*healthdesk::legacy_weather_access_available\(\) && window\.label\(\) == MAIN_WINDOW && cfg!\(all\(debug_assertions, feature = "p4-air-live-candidate"\)\)/)
 for(const name of ['prepare_p4_air_live','start_p4_air_live','cancel_p4_air_live']){
  assert.match(main,new RegExp('#\\[cfg\\(all\\(debug_assertions, feature = "p4-air-live-candidate"\\)\\)\\]\\s*#\\[tauri::command\\]\\s*(?:async )?fn '+name+'\\('))
  assert.match(main,new RegExp('#\\[cfg\\(all\\(debug_assertions, feature = "p4-air-live-candidate"\\)\\)\\]\\s*'+name+','))
 }
 assert.match(main,/P4_AIR_LIVE\.validate_delivery\(state\.inner\(\),&token,&ticket,&\|\|check_stamp\(stamp\)\)\?/)
 assert.match(air,/job\.disable_retries\(\)/)
 assert.doesNotMatch(air,/ureq::|reqwest::|Command::new\(/)
})

test('directory selection is local and native live owners recheck its revision',()=>{
 const registry=read('../../core/src/p4_weather_providers.rs'),air=read('../../core/src/p4_air_live.rs')
 assert.match(main,/fn p4_weather_providers_available[\s\S]*?cfg!\(all\(debug_assertions, feature = "p4-weather-providers-candidate"\)\)/)
 assert.doesNotMatch(registry,/ureq::|reqwest::|Command::new\(/)
 assert.match(owner,/open_meteo_provider_revision/)
 assert.match(air,/open_meteo_provider_revision/)
})

test('commercial weather credential IPC is separate Windows debug-only local configuration',()=>{
 assert.match(cargo,/^p4-weather-credentials-candidate=\["p4-weather-providers-candidate"\]/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-weather-credentials-candidate/m)
 assert.match(main,/fn p4_weather_credentials_available[\s\S]*?legacy_weather_access_available\(\)[\s\S]*?cfg!\(all\(windows,debug_assertions,feature="p4-weather-credentials-candidate"\)\)/)
 for(const name of ['p4_weather_credential','p4_save_weather_credential_host','p4_save_weather_credential_key','p4_revoke_weather_credential_key']){
   assert.match(main,new RegExp('#\\[cfg\\(all\\(windows,debug_assertions,feature="p4-weather-credentials-candidate"\\)\\)\\]\\s*#\\[tauri::command\\]\\s*fn '+name+'\\('))
   assert.match(main,new RegExp('#\\[cfg\\(all\\(windows,debug_assertions,feature="p4-weather-credentials-candidate"\\)\\)\\]\\s*'+name+','))
 }
 assert.match(main,/fn p4_save_weather_credential_key[\s\S]*?let secret=zeroize::Zeroizing::new\(key.into_bytes\(\)\)/)
})

test('commercial real-request candidate never opens the daily root or generic provider transport',()=>{
 const commercial=read('../../core/src/p4_weather_commercial.rs'),dial=read('../../core/src/network_policy/dial.rs'),q=read('../../core/src/network_policy/transport.rs'),w=read('../../core/src/network_policy/endpoint/weatherapi.rs')
 const gatePattern='all\\(windows,debug_assertions,any\\(feature="p4-weather-commercial-live-candidate",feature="p4-weatherapi-live-candidate"\\)\\)'
 assert.match(cargo,/^p4-weather-commercial-live-candidate=\["p4-weather-credentials-candidate","windows-sys\/Win32_System_Com"\]/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-weather-commercial-live-candidate/m)
 const gate=main.indexOf('session_runtime::commercial_candidate_gate(test_id.as_deref()')
 const root=main.indexOf('session_runtime::commercial_candidate_root(&root')
 const lease=main.indexOf('session_runtime::RootLease::acquire(&root)')
 assert(gate>=0&&root>gate&&lease>root)
 for(const name of ['p4_commercial_weather_quota_status','activate_p4_commercial_weather_quota','prepare_p4_commercial_weather','start_p4_commercial_weather','cancel_p4_commercial_weather']){
  assert.match(main,new RegExp('\\[cfg\\('+gatePattern+'\\)\\]\\s*#\\[tauri::command\\]\\s*(?:async )?fn '+name+'\\('))
  assert.match(main,new RegExp('\\[cfg\\('+gatePattern+'\\)\\]\\s*'+name+','))
 }
 assert.match(main,/P4_COMMERCIAL_WEATHER\.validate_delivery/)
 assert.match(commercial,/job\.disable_retries\(\)/)
 assert.match(commercial,/quota::prepare_reservation/)
 assert.match(q,/write_until\.set\(Some\(receipt\.write_deadline\(\)\)\)/)
 assert.match(dial,/exact_tls_origin/)
 assert.match(q,/start_one_bound\(Provider::Qweather, actual.binding.installation/)
 assert.match(q,/start_one_bound\(\s*Provider::Weatherapi,\s*actual.binding.installation/)
 assert.match(q,/final_check\(&value\)\?/)
 assert.match(cargo,/^p4-weatherapi-live-candidate=\["p4-weather-credentials-candidate","windows-sys\/Win32_System_Com"\]/m)
 assert.match(cargo,/^p4-weather-qweather-extended-candidate=\["p4-weather-commercial-live-candidate"\]/m)
 assert.doesNotMatch(cargo,/^default\s*=.*(?:p4-weatherapi-live-candidate|p4-weather-qweather-extended-candidate)/m)
 assert.match(w,/fn prepare\(city: PublicCity\)[\s\S]*?cfg!\(all\(\s*windows,\s*debug_assertions,\s*feature = "p4-weatherapi-live-candidate"/)
 assert.doesNotMatch(main,/#\[tauri::command\]\s*(?:async )?fn (?:prepare|start)_p4_weatherapi_live/)
 assert.match(read('../../core/src/network_policy/endpoint/met_norway.rs'),/fn prepare\(_city: PublicCity\) -> Result<Self>\s*\{\s*crate::require_legacy_weather_access\(\)\?;\s*Err\(ec::AI_PERMISSION_DENIED\)/)
 assert.doesNotMatch(commercial,/ureq::|reqwest::|Command::new\(/)
})

test('credentialed capability and multiple products reuse exactly one native owner',()=>{
  assert.match(main,/fn p4_commercial_weather_products\(/)
  assert.match(main,/\bp4_commercial_weather_products,\s*/)
  assert.equal((main.match(/static P4_COMMERCIAL_WEATHER:/g)||[]).length,1)
  assert.doesNotMatch(main,/static P4_(?:QWEATHER|WEATHERAPI)_LIVE:/)
  assert.doesNotMatch(main,/#\[tauri::command\]\s*(?:async )?fn (?:prepare|start)_p4_(?:weatherapi|qweather|met|visual_crossing)_live/)
  assert.match(main,/fn prepare_p4_commercial_weather\([^\n]*product\s*:\s*Option</)
  assert.match(main,/fn p4_commercial_weather_products[\s\S]{0,1600}MAIN_WINDOW/)
  assert.match(main,/fn p4_commercial_weather_products[\s\S]{0,1600}qweather/)
  assert.match(main,/fn p4_commercial_weather_products[\s\S]{0,1600}weatherapi/)
})

test('native weather and location debug candidates fence browser profile before any Tauri window construction',()=>{
 // Scope the fence search to the candidate block: the GAP-01 isolated-root
 // block earlier in main() also acquires a RootLease and pins the WebView2
 // profile, and must not satisfy or break this candidate fence assertion.
 const fenceStart=main.indexOf('let (candidate_paths,candidate_lease)')
 assert(fenceStart>=0)
 const fence=main.slice(fenceStart)
 const b=fence.indexOf('let builder = tauri::Builder::default()')
 const c=fence.indexOf('session_runtime::commercial_candidate_gate(id.as_deref()')
 const l=fence.indexOf('session_runtime::location_candidate_gate(id.as_deref()')
 const p=fence.indexOf('session_runtime::weather_candidate_paths(')
 const claim=fence.indexOf('RootLease::acquire(&paths.root)')
 const env=fence.indexOf('std::env::set_var("WEBVIEW2_USER_DATA_FOLDER"')
 assert(c>=0&&l>=0&&p>Math.max(c,l)&&claim>p&&env>claim&&b>env)
 assert.match(main,/windows\[0\]\.create\s*=\s*false/)
 assert.match(main,/WebviewWindowBuilder::from_config[\s\S]{0,250}data_directory\(candidate_paths\.profile\.clone\(\)\)/)
 assert.match(main,/session_runtime::commercial_candidate_root\(&candidate_paths\.profile,&configured\)/)
})
