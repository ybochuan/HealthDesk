// Run after npm run build; synthetic IPC and a disposable Chromium browser context only.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
function fixture(theme){
 localStorage.setItem('lang',theme==='light'?'zh':'en');localStorage.setItem('theme',theme)
 const member={id:'a'.repeat(32),name:'Twin',label:'A',role:'selfRole',state:'active',revision:1,profileAvailable:true,creationOrigin:'registration'}
 let epoch=1,status='active', pending=null
 const binding={bindingId:'binding',deviceId:'device',slotId:'slot',memberId:member.id,mode:'self',capture:'system',sourceNamespace:'fixture.scale',sourceInstance:'scale-1',metrics:['weight'],fromUtc:'2026-01-01T00:00:00.000Z',toUtc:'2026-02-01T00:00:00.000Z',validUntil:'2026-12-31T00:00:00.000Z',oneTime:false,peerFingerprint:'a'.repeat(64)}
 const registry=()=>({accountId:'family',desktopId:'desk',windowOpen:!window.__windowClosed,bindings:[{...binding,status,generation:epoch}],pending})
 window.__grantFactory=s=>{status=s;epoch++};window.r3calls=[];window.__windowClosed=true
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,a={})=>{
  if(cmd==='authenticate')return {token:'menu',accountId:'family',selfMemberId:member.id,username:'fixture',members:[member,{...member,id:'b'.repeat(32),label:'B',role:'child'},{...member,id:'c'.repeat(32),label:'C',state:'archived'}],restoreCleanupPending:false,backups:[]}
  if(!cmd.startsWith('device_'))return true
  if(cmd==='device_candidate_enabled')return true
  if(cmd==='device_registry'){if(window.__syntheticPeer){const scope=window.r3calls.find(x=>x.cmd==='device_pair_begin')?.a.scope;pending=scope?{pairingId:'request-1',scope,memberId:scope.memberId,peerFingerprint:'b'.repeat(64),deviceId:'device-new',slotId:'slot-new'}:null};return registry()}
  if(a.token!=='menu')throw {code:'session.locked'}
  window.r3calls.push({cmd,a})
  if(cmd==='device_pair_begin')return {challenge:'test-local-challenge',requestId:'request-1',expiresInSeconds:300,desktopId:'desk'}
  if(cmd==='device_pair_cancel'){pending=null;return}
  if(cmd==='device_pair_approve'){window.__syntheticPeer=false;pending=null;return}
  if(cmd==='device_binding_change'){if(a.expectedGeneration!==epoch)throw {code:'record.revisionConflict'};status=a.action==='pause'?'paused':a.action==='resume'?'active':'withdrawn';epoch++;return registry()}
 }}
}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r));const base='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})
 try{for(const [i,theme] of ['light','dark'].entries()){
  const p=await browser.newPage({viewport:i?{width:1440,height:900}:{width:853,height:480}})
  const shot=async name=>{if(process.env.HEALTHDESK_R3_SHOTS){const dir=process.env.HEALTHDESK_R3_SHOTS;await fs.mkdir(dir,{recursive:true});await p.screenshot({path:path.join(dir,'family-'+name+'-'+theme+'.png')})}}
  const by=id=>p.locator('[data-test="'+id+'"]');p.setDefaultTimeout(5000)
  try{
   await p.route('**/*',r=>new URL(r.request().url()).origin===base?r.continue():r.abort())
   await p.addInitScript(fixture,theme);await p.goto(base)
   await by('username').locator('input').fill('fixture');await p.locator('.gate input[type=password]').fill('test synthetic password');await p.locator('.gate button[type=submit]').click()
   await by('r3-family-menu').press('Enter')
   await by('r3-pause').waitFor();assert(await by('r3-new').isDisabled());assert.equal(await p.evaluate(()=>window.r3calls.length),0)
   await shot('closed');await p.evaluate(()=>window.__windowClosed=false);await by('r3-reload').click()
   await by('r3-pause').click();assert.equal(await p.evaluate(()=>window.r3calls.length),0)
   await by('r3-change-confirm').click();await by('r3-resume').waitFor()
   await by('r3-revoke').click();await by('r3-change-confirm').click();await by('r3-change-confirm').waitFor({state:'detached'})
   assert.deepEqual(await p.evaluate(()=>window.r3calls.map(x=>[x.a.action,x.a.expectedGeneration])),[['pause',1],['revoke',2]])
   await p.getByText(theme==='light'?/Twin · A · 已撤销/:/Twin · A · Revoked/).waitFor()
   for(const [state,zh,en] of [['invalidated','成员状态已变更，原授权无效','Invalidated by profile change'],['expired','已过期','Expired']]){
    await p.evaluate(s=>window.__grantFactory(s),state);await by('r3-reload').click()
    await p.getByText('Twin · A · '+(theme==='light'?zh:en),{exact:true}).waitFor()
    assert.equal(await by('r3-resume').count(),0);assert.equal(await by('r3-pause').count(),0);assert.equal(await by('r3-revoke').count(),1)
   }
   await by('r3-new').click();assert.equal(await by('r3-member').locator('option').count(),3)
   assert(await by('r3-begin').isDisabled())
   await by('r3-member').selectOption('b'.repeat(32));await by('r3-mode').selectOption('delegate')
   assert.equal(await by('r3-capture').locator('option[value=system]').count(),0)
   await by('r3-capture').selectOption('manual');await by('r3-namespace').selectOption('android.manual.weight')
   assert.equal(await by('r3-namespace').inputValue(),'android.manual.weight')
   await by('r3-namespace').selectOption('fixture.scale');await by('r3-instance').fill('scale-1')
   await by('r3-from').fill('2026-01-01');await by('r3-to').fill('2026-01-31');await by('r3-metric-weight').check()
   await by('r3-consent').check();await by('r3-begin').click();await by('r3-challenge').waitFor()
   await by('r3-cancel').click();await by('r3-challenge').waitFor({state:'detached'})
   assert.equal(await p.evaluate(()=>window.r3calls.find(x=>x.cmd==='device_pair_cancel').a.expectedId),'request-1')
   const scope=await p.evaluate(()=>window.r3calls.find(x=>x.cmd==='device_pair_begin').a.scope)
   assert.equal(scope.memberId,'b'.repeat(32));assert.equal(scope.mode,'delegate');assert.equal(scope.fromUtc,'2026-01-01T00:00:00.000Z');assert.equal(scope.toUtc,'2026-01-31T23:59:59.999Z')
   await p.evaluate(()=>window.__syntheticPeer=true);await by('r3-reload').click()
   await by('r3-pending-scope').waitFor();assert.match(await by('r3-pending-scope').textContent(),/fixture.scale/);assert(await by('r3-peer-approve').isDisabled())
   await shot('scope');await by('r3-peer-consent').check();await by('r3-peer-approve').click();await by('r3-pending-scope').waitFor({state:'detached'})
   assert.equal(await p.evaluate(()=>window.r3calls.find(x=>x.cmd==='device_pair_approve').a.peerFingerprint),'b'.repeat(64))
   await p.evaluate(()=>window.dispatchEvent(new Event('hd-session-lock')));await by('username').waitFor()
   assert.equal(await by('r3-family').count(),0)
   console.log('PASS R3 local candidate UI',theme)
  }finally{await p.close()}
 }}finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
