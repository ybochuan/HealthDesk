const {matrix720,checkView,checkAction,checkFocusedAction,loopbackAssetsOnly}=require('./p4-ui-matrix.cjs')
// Production Vue entry point + synthetic native IPC. No vendor/network, Key or health data.
const assert=require('node:assert/strict'),path=require('node:path'),http=require('node:http'),fs=require('node:fs/promises')
const {mock}=require('./settings-integration.browser.cjs')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web/dist'),s=(p,q)=>p.locator('[data-test="'+q+'"]')
const server=http.createServer(async(req,res)=>{const f=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://local').pathname));if(!f.startsWith(root+path.sep))return res.writeHead(404).end();try{const data=await fs.readFile(f);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css'})[path.extname(f)]||'application/octet-stream'}).end(data)}catch{res.writeHead(404).end()}})
function fixture({cap,keyCap}){
 const base=window.__TAURI_INTERNALS__.invoke
 let eventSeq=100;const callbacks=new Map,events=new Map
 window.__TAURI_INTERNALS__.transformCallback=f=>{const id=++eventSeq;callbacks.set(id,f);return id}
 window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:(e,id)=>{events.delete(id)}}
 window.fireProbeInvalidated=()=>{for(const [id,cb] of events)callbacks.get(cb)?.({event:'p4-probe-invalidated',id,payload:null})}
 const stages=['reachability','listModels','syntheticInference'],[a,b]=['a','b'].map(x=>({id:x.repeat(32),revision:2,endpointRevision:1,draft:{catalogVersion:1,presetId:'openai',protocol:'responses',authKind:'bearer',destination:{kind:'preset'},modelId:'synthetic.'+x},origin:'https://api.openai.com',pathPrefix:'/v1',keyRevision:x==='a'?1:0,hasKey:x==='a',needsRevoke:false,cleanupPending:false}))
 const fresh=p=>({profileId:p.id,profileRevision:2,stages:stages.map(stage=>({stage,state:'notRun',taskId:null,elapsedMs:null,evidence:null,code:null,traceId:null,safeActionKey:null,requestedModel:p.draft.modelId,actualModelIfVerified:null}))})
 Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{window.testCopiedText=text}}})
 let statuses={[a.id]:fresh(a),[b.id]:fresh(b)},counter=1,pending=new Map();window.probeCalls=[]
 window.__TAURI_INTERNALS__.invoke=async(cmd,args={})=>{
 if(cmd==='plugin:event|listen'&&args?.event==='p4-probe-invalidated'){const id=++eventSeq;events.set(id,args.handler);return id}
 if(cmd==='plugin:event|unlisten')return null
 if(cmd==='p4_settings_available')return true
 if(cmd==='p4_ai_key_available')return keyCap
 if(cmd==='p4_list_ai_profiles')return [a,b]
 if(!cmd.startsWith('p4_probe_'))return base(cmd,args)
 window.probeCalls.push({cmd,args:structuredClone(args)})
 if(cmd==='p4_probe_available')return cap
 if(args.token!=='member-0')throw 'session.locked'
 if(cmd==='p4_probe_status'){if(window.probeLocked)throw {code:'session.locked'};if(window.paused)throw {code:'ai.permissionDenied',traceId:'raw-provider-body'};return structuredClone(statuses[args.id])}
 if(cmd==='p4_probe_prepare'){
 const {stage}=args,p=args.id===a.id?a:b,taskId=(counter++).toString(16).padStart(32,'0')
 const v={taskId,stage,profileId:p.id,profileRevision:2,origin:p.origin,pathPrefix:p.pathPrefix,modelId:p.draft.modelId,usesKey:stage!=='reachability',mayCharge:stage==='syntheticInference'};pending.set(taskId,v)
 if(window.holdPreview){window.holdPreview=false;await new Promise(ok=>window.releasePreview=ok)}
 return v}
 const v=pending.get(args.taskId);if(!v)throw 'ai.authorizationChanged'
 const status=statuses[v.profileId],r=status.stages.find(x=>x.stage===v.stage)
 if(cmd==='p4_probe_cancel'){pending.delete(v.taskId);if(r.state==='running')Object.assign(r,{state:'cancelled',elapsedMs:1});return null}
 if(cmd==='p4_probe_start'){
 if(args.action!==({reachability:'checkTransport',listModels:'checkModels',syntheticInference:'confirmPotentiallyBillableInference'})[v.stage])throw 'ai.permissionDenied'
 Object.assign(r,{state:'running',taskId:v.taskId,elapsedMs:null,evidence:null,code:null})
 const out=structuredClone(status);Object.assign(out.stages.find(x=>x.stage===v.stage),v.stage==='listModels'?{state:'failed',elapsedMs:31,code:'ai.authenticationFailed',traceId:'e1'.repeat(16),safeActionKey:'ai.authenticationFailed'}:{state:'passed',elapsedMs:12,actualModelIfVerified:v.stage==='syntheticInference'?v.modelId:null,evidence:v.stage==='reachability'?'transportReached':'exactSyntheticReply'})
 if(window.holdStart){window.holdStart=false;await new Promise(ok=>window.releaseStart=ok)}
 if(pending.has(v.taskId)){statuses[v.profileId]=out;pending.delete(v.taskId)}return out}
 throw 'app.unexpected'}
}
;(async()=>{await new Promise(ok=>server.listen(0,'127.0.0.1',ok));const origin='http://127.0.0.1:'+server.address().port;let browser
try{browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,headless:true,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
for(const [cap,keyCap,lang,theme,width,height] of [['true',true,'zh','light',1440,900],[true,false,'en','dark',853,480],[true,true,'zh','light',1440,900],[true,true,'en','dark',853,480],...matrix720.map(c=>[true,true,...c])]){
 const p=await browser.newPage({viewport:{width,height},reducedMotion:'reduce',serviceWorkers:'block'});p.setDefaultTimeout(4000);const errors=[],external=[]
 p.on('pageerror',e=>errors.push(e.message));await loopbackAssetsOnly(p,origin,external)
 await p.addInitScript({content:';('+mock.toString()+')('+JSON.stringify({lang,theme,candidate:false})+');('+fixture.toString()+')('+JSON.stringify({cap,keyCap})+')'})
 await p.goto(origin);await s(p,'username').locator('input').fill('Demo');await p.locator('.gate input[type=password]').first().fill('Synthetic-password');await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click();await s(p,'p4-open-services').click();await s(p,'p4-saved-target').waitFor();await p.waitForFunction(()=>window.probeCalls.some(x=>x.cmd==='p4_probe_available'))
 await checkView(p,lang,theme,width,height)
 const commands=()=>p.evaluate(()=>window.probeCalls.filter(x=>['p4_probe_prepare','p4_probe_start'].includes(x.cmd)));assert.deepEqual(await commands(),[])
 if(cap!==true){assert.equal(await s(p,'p4-probe').count(),0);assert.equal(await p.evaluate(()=>window.probeCalls.filter(x=>x.cmd==='p4_probe_status').length),0);assert.deepEqual(errors,[]);assert.deepEqual(external,[]);console.log('PASS strict capability false');await p.close();continue}
 if(!keyCap){await s(p,'probe-state-reachability').waitFor();assert(await s(p,'probe-prepare-reachability').isEnabled());assert(await s(p,'probe-prepare-listModels').isDisabled());assert(await s(p,'probe-prepare-syntheticInference').isDisabled());assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close();console.log('PASS unavailable native credential store');continue}
 const prep=stage=>s(p,'probe-prepare-'+stage).click(),start=()=>s(p,'probe-confirm').click()
 assert.equal(await s(p,'p4-probe').getAttribute('aria-label'),lang==='zh'?'连接测试（候选）':'Connection tests (candidate)')
  if(width===1280){
   const nav=s(p,'sc-nav-ai'),content=s(p,'sc-content')
   const scroll=await content.evaluate(el=>{el.scrollTop=0;return {doc:document.scrollingElement.scrollTop,nav:document.querySelector('.sc-sidebar').getBoundingClientRect().top}})
   await content.evaluate(el=>{el.scrollTop=el.scrollHeight})
   assert(await content.evaluate(el=>el.scrollTop>0));assert.equal(await p.evaluate(()=>document.scrollingElement.scrollTop),scroll.doc)
   assert.equal(await nav.evaluate(el=>el.closest('.sc-sidebar').getBoundingClientRect().top),scroll.nav)
  }
 const trigger=s(p,'probe-prepare-reachability')
 await checkAction(trigger);await trigger.press('Enter');await s(p,'probe-preview').waitFor()
 await p.waitForFunction(()=>document.activeElement?.dataset.test==='probe-confirm');await checkFocusedAction(s(p,'probe-confirm'))
 await p.keyboard.press('Tab');assert(await s(p,'probe-cancel').evaluate(el=>el===document.activeElement))
 assert.equal((await commands()).filter(x=>x.cmd==='p4_probe_start').length,0);await p.keyboard.press('Enter');await s(p,'probe-preview').waitFor({state:'detached'});await p.waitForFunction(()=>document.activeElement?.dataset.test==='probe-prepare-reachability');await checkFocusedAction(trigger)
 await prep('reachability');await start();await p.waitForFunction(()=>document.querySelector('[data-test=probe-state-reachability]')?.dataset.state==='passed')
 assert.equal((await commands()).filter(x=>x.cmd==='p4_probe_start').length,1)
 await prep('listModels');await start();await p.waitForFunction(()=>document.querySelector('[data-test=probe-state-listModels]')?.dataset.state==='failed')
 assert((await s(p,'probe-state-listModels').textContent()).includes('ai.authenticationFailed'));assert((await s(p,'probe-state-listModels').textContent()).includes('e1'.repeat(16)))
 await s(p,'probe-copy-listModels').click();assert.equal(await p.evaluate(()=>window.testCopiedText),'ai.authenticationFailed · '+'e1'.repeat(16))
 await prep('syntheticInference');await p.waitForFunction(()=>document.activeElement?.dataset.test==='probe-billing-consent');await checkFocusedAction(s(p,'probe-billing-consent'));assert(await s(p,'probe-confirm').isDisabled())
 assert.equal((await commands()).filter(x=>x.cmd==='p4_probe_start').length,2)
 await s(p,'probe-billing-consent').check();await p.evaluate(()=>window.holdStart=true);await start();await p.waitForFunction(()=>typeof window.releaseStart==='function');await s(p,'probe-cancel').click();await p.waitForFunction(()=>document.querySelector('[data-test=probe-state-syntheticInference]')?.dataset.state==='cancelled')
 await p.evaluate(()=>window.releaseStart());assert.equal(await s(p,'probe-state-syntheticInference').getAttribute('data-state'),'cancelled')
 await prep('syntheticInference');assert((await s(p,'probe-preview').textContent()).includes('Reply only TEST_OK.'));assert(await s(p,'probe-confirm').isDisabled());await s(p,'probe-billing-consent').check();await start();await p.waitForFunction(()=>document.querySelector('[data-test=probe-state-syntheticInference]')?.dataset.state==='passed');assert((await s(p,'probe-state-syntheticInference').textContent()).includes('synthetic.a'));assert.match(await s(p,'probe-usage-unknown').innerText(),/实际用量和费用未知|Actual usage and charges are unknown/)
 await p.evaluate(()=>window.holdPreview=true);await prep('reachability');await p.waitForFunction(()=>typeof window.releasePreview==='function');await s(p,'p4-picker').selectOption('b'.repeat(32));await p.evaluate(()=>window.releasePreview());await p.waitForFunction(()=>window.probeCalls.some(x=>x.cmd==='p4_probe_status'&&x.args.id==='b'.repeat(32)));await p.waitForFunction(()=>window.probeCalls.filter(x=>x.cmd==='p4_probe_cancel').length>=3)
 assert.equal(await s(p,'probe-preview').count(),0);assert.equal(await s(p,'probe-state-reachability').getAttribute('data-state'),'notRun');assert(await s(p,'probe-prepare-reachability').isEnabled());assert(await s(p,'probe-prepare-listModels').isDisabled());assert(await s(p,'probe-prepare-syntheticInference').isDisabled())
 await p.evaluate(()=>{window.paused=true;window.fireProbeInvalidated()});await s(p,'probe-error').waitFor();assert((await s(p,'probe-error').textContent()).includes('ai.permissionDenied'));assert(!(await p.locator('body').textContent()).includes('raw-provider-body'));assert(await s(p,'probe-prepare-reachability').isDisabled())
 assert(await s(p,'sc-content').evaluate(e=>e.scrollWidth<=e.clientWidth+1));await p.evaluate(()=>{window.paused=false;window.probeLocked=true;window.fireProbeInvalidated()});await s(p,'p4-probe').waitFor({state:'detached'});assert.deepEqual(errors,[]);assert.deepEqual(external,[])
 await p.close();console.log('PASS explicit stages, privacy, cancellation, stale profile and billing '+lang+'/'+theme+' '+width+'x'+height)
}}finally{if(browser)await browser.close();await new Promise(ok=>server.close(ok))}})().catch(e=>{console.error(e);process.exitCode=1})
