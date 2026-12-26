const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const src=path.resolve(__dirname,'../../src'),read=p=>fs.readFileSync(path.join(src,p),'utf8');
const main=read('main.rs'),lib=read('lib.rs'),mod=read('p4_weather/mod.rs'),legacy=read('p4_weather/service_legacy.rs'),credentials=read('p4_weather_credentials.rs'),common=read('network_policy/credentials.rs');
const candidate=read('p4_weather/legacy_store_tests.rs'),owner=read('p4_weather/service_owner.rs'),runtime=read('p4_weather/service_runtime.rs');
test('actual legacy status and closed actions registered with actual account wrapper',()=>{
 const adapter=read('p4_weather/service_legacy_accounts.rs');
 for(const n of ['status','prepare','confirm','cancel']){
  const id='p4_weather_legacy_'+n;
  assert.match(main,new RegExp('#\\[tauri::command\\]\\s*fn '+id+'\\('));
  assert.match(main.slice(main.indexOf('.invoke_handler(tauri::generate_handler![')),new RegExp('\\b'+id+','));
  const f=main.slice(main.indexOf('fn '+id),main.indexOf('\n}',main.indexOf('fn '+id))+2);
  assert.match(f,/require_weather_service_window\(&window\)/);assert.match(f,/vault\(&state\)/);
  assert.match(adapter,new RegExp('fn '+id+'\\('));
 }
 assert.match(adapter,/capture_account\(token\)/);assert.match(adapter,/with_network_account/);
 assert.match(mod,/mod service_legacy/);assert.match(mod,/#\[cfg\(test\)\]\s*mod legacy_store_tests;/);
 assert.match(lib,/pub use p4_weather::service_legacy::\{/);
});
test('read-only actual weather metadata (fixed two providers) has no raw OS/host response',()=>{
 const pos=credentials.indexOf('fn weather_legacy_metadata');assert(pos>=0);
 const end=credentials.indexOf('\n    pub ',pos+15);const snippet=credentials.slice(pos,end>pos?end:credentials.length);
 assert.match(snippet,/get\(/);assert.match(snippet,/slot\(/);assert.match(snippet,/LegacyState::Unknown/);
 assert.doesNotMatch(snippet,/WindowsCredentials|\.write\(|\.delete\(|read_authorized|\.contains\(|resolve_weather/);
 assert.match(legacy,/CleanupPrepare[\s\S]*?provider_id: LegacyProvider/);
 assert.doesNotMatch(owner+runtime,/p4_weather_credentials|with_credential_scope|resolve_weather_credential|WindowsCredentials/);
});
test('synthetic SQL exact schema strings are still the actual old store contract',()=>{
 for(const [n,s] of [['WEATHER',credentials],['SLOTS',common],['GC',common]]){
  const m=candidate.match(new RegExp('(?:pub )?const '+n+'\\s*:\\s*&str\\s*=\\s*("[^"\\n]*")'));assert(m,n);assert(s.includes(m[1]),n+' schema changed');
 }
 assert.match(legacy,/cleanup_available:\s*false/);
});
test('old registered routes remain identifiable but closed in the immutable shared mode',()=>{
 for(const cmd of ['prepare_p4_commercial_weather','start_p4_commercial_weather','prepare_p4_weather_live','start_p4_weather_live','p4_save_weather_credential_host','p4_save_weather_credential_key','p4_revoke_weather_credential_key'])assert.match(main,new RegExp('\\b'+cmd+','));
 const mode=read('weather_access.rs');assert.match(mode,/WeatherAccessMode[\s\S]*?SharedService/);
 for(const cmd of ['prepare_p4_commercial_weather','start_p4_commercial_weather','prepare_p4_weather_live','start_p4_weather_live','p4_save_weather_credential_host','p4_save_weather_credential_key','p4_revoke_weather_credential_key']){
  const first=main.indexOf('fn '+cmd+'(');assert(first>=0);assert.match(main.slice(first,main.indexOf('\n}',first)+2),/require_legacy_weather_access/);
 }
});
