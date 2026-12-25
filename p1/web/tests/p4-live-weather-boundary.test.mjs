import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
const read = path => readFileSync(new URL(path,import.meta.url),'utf8')
const main=read('../../core/src/main.rs'),owner=read('../../core/src/p4_weather_live.rs'),cargo=read('../../core/Cargo.toml')
test('public manual forecast lives in independent debug candidate only',()=>{
 assert.match(cargo,/^p4-weather-providers-candidate=\["p4-settings-candidate"\]/m)
 assert.match(cargo,/^p4-forecast-live-candidate=\["p4-weather-providers-candidate"\]/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-weather-providers-candidate/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-forecast-live-candidate/m)
 assert.match(main,/fn p4_weather_live_available\(.*\)[^{]*\{\s*window\.label\(\) == MAIN_WINDOW && cfg!\(all\(debug_assertions, feature = "p4-forecast-live-candidate"\)\)/)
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
test('independent air candidate is debug-only with a separate native owner',()=>{
 const air=read('../../core/src/p4_air_live.rs')
 assert.match(cargo,/^p4-air-live-candidate=\["p4-forecast-live-candidate"\]/m)
 assert.doesNotMatch(cargo,/^default\s*=.*p4-air-live-candidate/m)
 assert.match(main,/fn p4_air_live_available\(.*\)[^{]*\{\s*window\.label\(\) == MAIN_WINDOW && cfg!\(all\(debug_assertions, feature = "p4-air-live-candidate"\)\)/)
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
 assert.match(main,/fn p4_weather_credentials_available[\s\S]*?cfg!\(all\(windows,debug_assertions,feature="p4-weather-credentials-candidate"\)\)/)
 for(const name of ['p4_weather_credential','p4_save_weather_credential_host','p4_save_weather_credential_key','p4_revoke_weather_credential_key']){
   assert.match(main,new RegExp('#\\[cfg\\(all\\(windows,debug_assertions,feature="p4-weather-credentials-candidate"\\)\\)\\]\\s*#\\[tauri::command\\]\\s*fn '+name+'\\('))
   assert.match(main,new RegExp('#\\[cfg\\(all\\(windows,debug_assertions,feature="p4-weather-credentials-candidate"\\)\\)\\]\\s*'+name+','))
 }
 assert.match(main,/fn p4_save_weather_credential_key[\s\S]*?let secret=zeroize::Zeroizing::new\(key.into_bytes\(\)\)/)
})
