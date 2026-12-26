const test=require('node:test'),assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const src=path.resolve(__dirname,'../../src');
const main=fs.readFileSync(path.join(src,'main.rs'),'utf8'),lib=fs.readFileSync(path.join(src,'lib.rs'),'utf8'),moduleSource=fs.readFileSync(path.join(src,'p4_weather/mod.rs'),'utf8'),owner=fs.readFileSync(path.join(src,'p4_weather/service_owner.rs'),'utf8');
const os=fs.readFileSync(path.join(src,'desktop_alert.rs'),'utf8'),acl=JSON.parse(fs.readFileSync(path.resolve(__dirname,'../../capabilities/main-chrome.json')));
function between(text,start,end){const a=text.indexOf(start),b=text.indexOf(end,a+start.length);assert(a>=0&&b>a,'missing anchor '+start);return text.slice(a,b);}
test('actual module registration and main-only closed commands',()=>{
 assert.match(moduleSource,/#\[path\s*=\s*"service_contract.rs"\]\s*mod contract;/);
 assert.match(moduleSource,/mod service_runtime;/);assert.match(moduleSource,/mod service_owner;/);
 assert.match(lib,/pub use p4_weather::service_owner::\{/);
 const names=['p4_weather_service_capabilities','p4_weather_service_prepare','p4_weather_service_start','p4_weather_service_cancel'];
 const handler=main.slice(main.indexOf('.invoke_handler(tauri::generate_handler!['));
 for(const n of names){assert.match(main,new RegExp('#\\[tauri::command\\]\\s*fn '+n+'\\('));assert.match(handler,new RegExp('\\b'+n+','));
 }
 const cap=between(main,'fn p4_weather_service_capabilities','fn p4_weather_service_prepare');
 assert.match(cap,/window.label\(\)\s*==\s*MAIN_WINDOW/); assert.doesNotMatch(cap,/vault\(|capture_member|transport::|\.await/);
 const actions=between(main,'fn p4_weather_service_prepare','fn p4_weather_providers_available');
 for(const n of names.slice(1)){
  const at=actions.indexOf('fn '+n);assert(at>=0); const body=actions.slice(at,actions.indexOf('\n}',at)+2);
  assert.match(body,/require_weather_service_window\(&window\)/);assert.match(body,/capture_member\(&token\)/);assert.match(body,/operation_guard\(&token\)/);assert.match(body,/revalidate_member\(&authority\)/);
  assert.doesNotMatch(body,/spawn_blocking|\.execute\(|\.send\(|\.await|install_fixture|Fixture provider/);
 }
});
test('actual lock/idle/member and exit hooks retire new owner',()=>{
 const retire=between(main,'fn invalidate_forecast_live()','fn prune_forecast_live()');
 assert.match(retire,/P4_WEATHER_SERVICE\.invalidate\(\)/);
 const prune=between(main,'fn prune_forecast_live()','fn session_stamp()');assert.match(prune,/P4_WEATHER_SERVICE\.prune_expired\(\)/);
 const cleanup=between(main,'fn cleanup_pending','fn native_expired');assert.match(cleanup,/invalidate_forecast_live\(\)/);assert.match(cleanup,/prune_forecast_live\(\)/);
 const idle=between(main,'fn native_expired','fn vault');assert.match(idle,/BARRIER.invalidate\(\)/);assert.match(idle,/invalidate_forecast_live\(\)/);
 assert.match(main,/enter_on_transition\(&token,&member,invalidate_member_runtime\)/);assert.match(main,/leave_on_transition\(&token,invalidate_member_runtime\)/);
 assert.match(between(main,'fn invalidate_member_runtime','fn enter'),/invalidate_forecast_live\(\)/);
 const lock=between(main,'fn lock(state','fn resume_locked');assert.match(lock,/BARRIER.invalidate\(\)/);assert.match(lock,/cleanup_pending/);
 const logout=between(main,'fn logout(state','fn touch');assert.match(logout,/BARRIER.invalidate\(\)/);assert.match(logout,/cleanup_pending/);
 assert.match(between(main,'"tray-quit"=>','_=>{}'),/P4_WEATHER_SERVICE.invalidate\(\)/);
 assert.match(between(main,'window.on_window_event','window_chrome::prepare_hidden_auth'),/P4_WEATHER_SERVICE.invalidate\(\)/);
 const osLock=between(os,'fn request_lock(','fn idle_tick()');assert.match(osLock,/BARRIER.invalidate\(\)/);assert.match(osLock,/cleanup_pending/);
});
test('no actual transport/config/key/test enrollment in new production IPC and no broader ACL',()=>{
 assert.deepEqual(acl.windows,['main']);assert.ok(acl.permissions.every(v=>!v.includes('http')&&!v.includes('shell')&&!v.includes('fs:')));
 for(const id of ['prepare_p4_commercial_weather','start_p4_commercial_weather','prepare_p4_weather_live','start_p4_weather_live','p4_weather_credential'])assert.match(main,new RegExp('\\b'+id+','));
 assert.doesNotMatch(owner,/reqwest|ureq|TcpStream|https?:\/\//);assert.match(owner,/#[\[]cfg\(test\)\]/);
});
