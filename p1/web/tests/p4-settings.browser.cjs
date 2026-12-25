const {matrix720,checkView,checkAction,loopbackAssetsOnly}=require('./p4-ui-matrix.cjs')
// Synthetic native IPC only. Exercises the production login → workbench → settings path.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {mock}=require('./settings-integration.browser.cjs')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web/dist')
const server=http.createServer(async(req,res)=>{const pathname=new URL(req.url,'http://local').pathname,file=path.resolve(root,'.'+(pathname==='/'?'/index.html':pathname));if(!file.startsWith(root+path.sep))return res.writeHead(404).end();try{const data=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(data)}catch{res.writeHead(404).end()}})
function candidate({enabled,keys}){
 const base=window.__TAURI_INTERNALS__.invoke;let profiles=[],device={revision:0,weatherEnabled:false,autoLocate:false,notifyAlerts:false,networkPaused:false,city:null,favorites:[],refresh:'manual',weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
 window.p4Commands=[]
 window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
 if(!cmd.startsWith('p4_'))return base(cmd,args)
 window.p4Commands.push(cmd)
 if(cmd==='p4_settings_available')return enabled
 if(cmd==='p4_ai_key_available')return keys
 if(cmd==='p4_weather_providers_available')return false
 if(args.token!=='member-0')throw {code:'session.locked'}
 if(cmd==='p4_device_settings'){
  if(window.p4Wait&&!args.change){window.p4Wait=false;await new Promise(ok=>{window.releaseRead=ok});return {...device,city:'beijing'}}
  if(args.change){if(window.conflict){window.conflict=false;throw {code:'record.revisionConflict',traceId:'raw-secret-do-not-display'}}const {expectedRevision,...payload}=args.change;if(expectedRevision!==device.revision)throw {code:'record.revisionConflict'};device={...device,...payload,revision:device.revision+1}}
  return {...device}}
 if(cmd==='p4_list_ai_profiles')return structuredClone(profiles)
 if(cmd==='p4_save_ai_profile'){
  const prev=profiles[0];const d=args.draft,profile={id:'a'.repeat(32),revision:args.expectedRevision+1,endpointRevision:prev?.endpointRevision??1,draft:d,origin:'https://api.openai.com',pathPrefix:'/v1',keyRevision:0,hasKey:false,cleanupPending:false,needsRevoke:false};profiles=[profile];return structuredClone(profile)}
 if(cmd==='p4_delete_ai_profile'){profiles=[];return null}
 const p=profiles[0];if(!keys||!p||p.id!==args.id||args.expectedKeyRevision!==p.keyRevision)throw 'input.invalid'
 if(cmd==='p4_save_ai_key'){if(args.key!=='synthetic-test-only')throw 'input.invalid';p.hasKey=true}
 else if(cmd==='p4_revoke_ai_key')p.hasKey=false
 else throw 'app.unexpected'
 p.keyRevision++;return structuredClone(p)
 }
}
const s=(p,id)=>p.locator('[data-test="'+id+'"]')
;(async()=>{
 await new Promise(ok=>server.listen(0,'127.0.0.1',ok));const origin='http://127.0.0.1:'+server.address().port;let browser
 try{
 browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 for(const [enabled,keys,lang,theme,width,height] of [[false,false,'zh','light',1440,900],[true,true,'zh','light',1440,900],[true,false,'en','dark',853,480],...matrix720.map(c=>[true,true,...c])]){
  const p=await browser.newPage({viewport:{width,height},reducedMotion:'reduce',serviceWorkers:'block'});p.setDefaultTimeout(9000);const errors=[],external=[];p.on('pageerror',e=>errors.push(e.message));await loopbackAssetsOnly(p,origin,external)
  await p.addInitScript({content:';('+mock.toString()+')('+JSON.stringify({lang,theme,candidate:false})+');('+candidate.toString()+')('+JSON.stringify({enabled,keys})+')'})
  await p.goto(origin);await s(p,'username').locator('input').fill('Demo');await p.locator('.gate input[type=password]').first().fill('Synthetic-password');await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click();await s(p,'workspace-nav-toggle').waitFor()
  await checkView(p,lang,theme,width,height)
  if(!enabled){assert.equal(await s(p,'p4-workbench-config').count(),0);let launch=s(p,'workspace-settings');if(!await launch.isVisible())await s(p,'chrome-more').click();await launch.click();assert.equal(await s(p,'sc-mobile-category').locator('option').count(),10);assert.deepEqual(await p.evaluate(()=>window.p4Commands),['p4_settings_available']);assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close();console.log('PASS default build has no P4 operations');continue}
  assert.equal(await s(p,'p4-open-services').innerText(),lang==='zh'?'配置模型服务':'Configure model services');await s(p,'p4-open-weather').click();await s(p,'p4-weather').waitFor();assert.equal(await s(p,'sc-mobile-category').locator('option').count(),12)
  const category=async id=>{if(await s(p,'sc-mobile-category').isVisible())await s(p,'sc-mobile-category').selectOption(id);else await s(p,'sc-nav-'+id).click();await s(p,'sc-section-'+id).waitFor()}
  await s(p,'p4-city').selectOption('shenzhen');await s(p,'p4-weather-enabled').check();await s(p,'p4-save-device').click();await p.waitForFunction(()=>document.querySelector('[data-test=p4-save-device]')?.disabled&&document.querySelector('[data-test=p4-weather] [role=status]')?.textContent.match(/已确认|Saved/))
  await category('privacy');await s(p,'p4-pause').check();await p.evaluate(()=>window.conflict=true);await s(p,'p4-save-device').click();await s(p,'p4-reload').waitFor();assert.equal(await p.getByText('raw-secret-do-not-display').count(),0);await s(p,'p4-reload').click();assert.equal(await s(p,'p4-pause').isChecked(),false)
  await s(p,'p4-pause').check();await s(p,'p4-save-device').click();await p.waitForFunction(()=>document.querySelector('[data-test=p4-privacy] [role=status]')?.textContent.match(/已确认|Saved/))
  await p.evaluate(()=>window.p4Wait=true);await category('weather');await p.waitForFunction(()=>Boolean(window.releaseRead));await category('ai');await category('weather');await s(p,'p4-city').waitFor();await p.evaluate(()=>window.releaseRead());assert.equal(await s(p,'p4-city').inputValue(),'shenzhen')
  if(process.env.HEALTHDESK_SETTINGS_SCREENSHOTS){await fs.mkdir(process.env.HEALTHDESK_SETTINGS_SCREENSHOTS,{recursive:true});await s(p,'settings-center').screenshot({path:path.join(process.env.HEALTHDESK_SETTINGS_SCREENSHOTS,'p4-weather-'+lang+'-'+theme+'-'+width+'.png')})}
  const search=s(p,'sc-search');await search.fill('API');await search.press('Enter');await s(p,'p4-model').waitFor();assert.equal(await s(p,'p4-preset').locator('option').count(),13);await s(p,'p4-model').fill('synthetic.v1')
  await checkAction(s(p,'p4-save-service'));await s(p,'p4-save-service').press('Enter');await s(p,'p4-saved-target').waitFor()
  if(keys){await s(p,'p4-key').fill('synthetic-test-only');await s(p,'p4-save-key').click();await p.waitForFunction(()=>document.querySelector('[data-test=p4-key-status]')?.textContent.match(/已绑定|Credential bound/));assert.equal(await s(p,'p4-key').inputValue(),'');assert.equal(await s(p,'p4-preset').isDisabled(),true);assert.equal(await s(p,'p4-model').isDisabled(),false);assert(!await p.evaluate(()=>JSON.stringify({...localStorage,...sessionStorage}).includes('synthetic-test-only')))
    await p.getByRole('button',{name:lang==='zh'?'撤销凭据':'Revoke credential',exact:true}).click();await p.getByRole('button',{name:lang==='zh'?'确认':'Confirm',exact:true}).click();await p.waitForFunction(()=>!document.querySelector('[data-test=p4-model]')?.matches(':disabled'))
  }else assert.equal(await s(p,'p4-key').count(),0)
  const content=s(p,'sc-content');assert(await content.evaluate(e=>e.scrollWidth<=e.clientWidth+1));assert.equal(await p.getByRole('button',{name:/测试连接|test connection/i}).count(),0)
  if(process.env.HEALTHDESK_SETTINGS_SCREENSHOTS)await s(p,'settings-center').screenshot({path:path.join(process.env.HEALTHDESK_SETTINGS_SCREENSHOTS,'p4-ai-'+lang+'-'+theme+'-'+width+'.png')})
  await p.getByRole('button',{name:lang==='zh'?'移除服务配置':'Remove service configuration',exact:true}).click();await p.getByRole('button',{name:lang==='zh'?'确认':'Confirm',exact:true}).click();await s(p,'p4-saved-target').waitFor({state:'detached'});assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close();console.log('PASS signed-in candidate '+lang+'/'+theme+' '+width+'×'+height+' / credentials '+keys)
 }
 }finally{if(browser)await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);process.exitCode=1})
