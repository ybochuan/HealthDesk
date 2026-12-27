'use strict'
// Deployment contract preflight. Deliberately no HTTP client/server, credentials,
// real signature or installer. Product verification remains native Tauri/Rust.
const test=require('node:test')
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const read=name=>fs.readFileSync(path.join(__dirname,name),'utf8')
const native=read('core/src/app_update.rs')
const transfer=read('core/src/app_update_transfer.rs')
const main=read('core/src/main.rs')
const pack=read('package-updater-candidate.ps1')
const endpoint='https://d6-isolated.invalid/latest.json'
const setup='https://d6-isolated.invalid/HealthDesk-Updater-Candidate_0.1.1_x64-setup.exe'
const stub='MOCK-NOT-A-REAL-SIGNATURE'
const m=(url=setup,version='0.1.1',signature=stub)=>({version,notes:'synthetic planning fixture',platforms:{'windows-x86_64':{url,signature}}})
// Validate a *design-time mock route schedule*, not untrusted live input or
// cryptographic signatures. No output can be passed to app_update_install.
function classifyMockRoute({status,url,redirect=false}){
 if(status!==200||redirect)return 'rejected'
 const u=new URL(url),source=new URL(endpoint)
 if(u.protocol!=='https:'||u.origin!==source.origin||u.username||u.password||u.search||u.hash)return 'rejected'
 return 'route-only'
}
test('isolated release smoke permanently disables updater; candidate identity required for real channel',()=>{
 assert.match(native,/pub fn isolated_root[\s\S]*?channel:\s*None[\s\S]*?pub fn candidate_root/)
 assert.match(native,/pub fn candidate_root[\s\S]*?validate_identity\(app\)\?[\s\S]*?if cfg!\(debug_assertions\) \{ None \}/)
 assert.match(native,/option_env!\("HEALTHDESK_APP_UPDATE_ENDPOINT"\)/)
 assert.match(native,/option_env!\("HEALTHDESK_APP_UPDATE_PUBLIC_KEY"\)/)
 assert.match(main,/if isolated\.is_none\(\)\{builder\.plugin\(tauri_plugin_updater::Builder::new\(\)\.build\(\)\)\}/)
})
test('native check and payload both bind fixed HTTPS source, reject redirects and use distinct time budgets',()=>{
 assert.match(native,/url.scheme\(\) == "https"/)
 assert.match(native,/url.username\(\).is_empty\(\)[\s\S]*?url.password\(\).is_none\(\)[\s\S]*?url.query\(\).is_none\(\)[\s\S]*?url.fragment\(\).is_none\(\)/)
 assert.match(native,/offer.download_url.origin\(\) != channel.endpoint.origin\(\)/)
 assert.match(native,/timeout\(Duration::from_secs\(20\)\)[\s\S]*?redirect\(reqwest::redirect::Policy::none\(\)\)/)
 const http=read('core/src/app_update_http.rs')
 assert.match(http,/https_only\(true\)[\s\S]*?max_redirects\(0\)\.timeout_global\(Some\(Duration::from_secs\(300\)\)\)/)
 assert.match(native,/body.status\(\).as_u16\(\)!=200/)
})
test('download cancellation/bounds precede publishing signature-verified bytes',()=>{
 assert.match(native,/receive_package\(reader,tracker,transfer_id,total\)\?[\s\S]*?let verified=update.verify\(&bytes\);[\s\S]*?tracker.active\(transfer_id\)\?[\s\S]*?verified.map_err/)
 assert.match(transfer,/if p.cancelled\{return Ok\(false\);\}[\s\S]*?publish\(\)\?;\*s=None/)
 assert.match(transfer,/received>MAX_PACKAGE/)
})
test('install checks signed-out/session fence and freshly exact version URL signature before the handoff',()=>{
 assert.match(native,/a.version == b.version && a.download_url == b.download_url && a.signature == b.signature/)
 const install=native.slice(native.indexOf('pub async fn app_update_install'))
 assert.match(install,/check_signed_out\(&accounts\)\?[\s\S]*fetch_offer\(&app, channel\).await\?[\s\S]*only_signed_out\(&accounts\)\?[\s\S]*same_release\(&pending.update, offer\)/)
 assert.match(install,/\*guard = None;[\s\S]*return Err\(CHANGED\)/)
 assert.match(install,/install_after_receipt\([\s\S]*receipt.write\(&runtime.receipt\)[\s\S]*check_stamp\(stamp\)[\s\S]*fresh.install\(bytes\)/)
 assert.match(native,/self.target==running\{Some\(true\)\}else if self.previous==running\{Some\(false\)\}else\{None\}/)
})
test('local mock routes classify direct HTTPS only and never treat placeholder signature as verified',()=>{
 const candidate=m()
 assert.equal(classifyMockRoute({status:200,url:candidate.platforms['windows-x86_64'].url}),'route-only')
 assert.equal(candidate.platforms['windows-x86_64'].signature,stub)
 for(const url of [
  'http://d6-isolated.invalid/setup.exe','https://different.invalid/setup.exe','https://d6-isolated.invalid:8443/setup.exe',
  'https://name@d6-isolated.invalid/setup.exe','https://d6-isolated.invalid/setup.exe?ticket=mock',
  'https://d6-isolated.invalid/setup.exe#part','https://release-assets.invalid/setup.exe',
 ])assert.equal(classifyMockRoute({status:200,url}),'rejected')
 for(const status of [301,302,303,307,308,204,401,403,404,500]){
  assert.equal(classifyMockRoute({status,url:setup}),'rejected')
 }
 assert.equal(classifyMockRoute({status:200,url:setup,redirect:true}),'rejected')
})
test('current packaging still stages just updater feature; no approval to silently promote personal-full',()=>{
 assert.match(pack,/cargo tauri build[\s\S]*?--features app-updater/)
 assert.match(pack,/cargo tauri bundle[\s\S]*?--features app-updater/)
 assert.doesNotMatch(pack,/--features (?:personal-full|.*app-updater,personal-full)/)
})

test('candidate package opts into platform certificate validation only through the Windows staging overlay',()=>{
 const overlay=read('core/updater-candidate-deps.toml')
 const daily=read('core/Cargo.toml')
 const reference=read('core/src/medical_reference_update.rs')
 // The package download must use the dedicated tested policy, not an implicit WebPKI default.
 assert.match(native,/#\[cfg\(all\(windows, feature = "app-updater"\)\)\]\s*#\[path = "app_update_http\.rs"\]\s*mod app_update_http;/)
 assert.match(native,/fn get_package[\s\S]*?app_update_http::package_http_config\(\)\.into\(\)/)
 const http=read('core/src/app_update_http.rs')
 assert.match(http,/RootCerts::PlatformVerifier/)
 assert.match(overlay,/^ureq\s*=\s*\{[^}]*version\s*=\s*"=3\.6\.0"[^}]*default-features\s*=\s*false[^}]*features\s*=\s*\["rustls",\s*"platform-verifier"\]/m)
 assert.doesNotMatch(daily,/platform-verifier/)
 assert.doesNotMatch(reference,/PlatformVerifier|app_update_http/)
 assert.doesNotMatch(http,/disable_verification\(true\)|danger_accept_invalid|RootCerts::Specific/)
})

test('isolated D6 pack requires pinned candidate lock and checks final output before publication',()=>{
 const isolated=pack.slice(pack.indexOf("if ($PSBoundParameters.ContainsKey('D6BuildRoot')"),pack.indexOf("$core = Join-Path $work 'core'"))
 assert.match(isolated,/!\$PSBoundParameters\.ContainsKey\('CandidateLock'\)/)
 assert.match(pack,/if \(\$d6\)[\s\S]*?Get-FileHash -LiteralPath \$sourceLock -Algorithm SHA256[\s\S]*?Get-FileHash -LiteralPath \$cargoLock -Algorithm SHA256[\s\S]*?throw 'D6 candidate lock changed before publication\.'/)
 assert.match(pack,/\$installers\[0\]\.Length -gt 512MB/)
})
