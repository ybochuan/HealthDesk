const {matrix720,checkView,checkAction,loopbackAssetsOnly}=require('./p4-ui-matrix.cjs')
// Synthetic native IPC only. Exercises the production login → workbench → settings path.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {mock}=require('./settings-integration.browser.cjs')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve('p1/web/dist')
const server=http.createServer(async(req,res)=>{const pathname=new URL(req.url,'http://local').pathname,file=path.resolve(root,'.'+(pathname==='/'?'/index.html':pathname));if(!file.startsWith(root+path.sep))return res.writeHead(404).end();try{const data=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(data)}catch{res.writeHead(404).end()}})
function candidate({enabled,keys}){
 const base=window.__TAURI_INTERNALS__.invoke;let profiles=[],device={revision:0,weatherEnabled:false,autoLocate:false,notifyAlerts:false,networkPaused:false,city:null,favorites:[],refresh:'manual',weatherRuntimeAvailable:false,airRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
 const providerBook={revision:4,provider:'qweather',providers:[
 ['open-meteo','Open-Meteo','personalDebugCandidate','paidOrSelfHosted','nonePersonal',true,true],
 ['qweather','QWeather','notConnected','conditional','keyAndHost',false,false],
 ['visual-crossing','Visual Crossing','notConnected','conditional','projectKey',false,false],
 ['met-norway','MET Norway','notConnected','conditional','identifiedClient',false,false],
 ['weatherapi','WeatherAPI','notConnected','conditional','projectKey',false,false]
 ].map(([id,name,status,commercialUse,credentials,forecastRuntimeAvailable,airRuntimeAvailable])=>({id,name,status,commercialUse,credentials,forecastRuntimeAvailable,airRuntimeAvailable,docsUrl:'https://fixture.invalid/docs',termsUrl:'https://fixture.invalid/terms'}))}
 window.p4Commands=[];window.weatherPreferenceWrites=[];window.weatherCapabilityReads=[]
 window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
 if(!cmd.startsWith('p4_'))return base(cmd,args)
 window.p4Commands.push(cmd)
 if(cmd==='p4_settings_available')return enabled
 if(cmd==='p4_ai_key_available')return keys
 if(cmd==='p4_weather_service_capabilities'){
  window.weatherCapabilityReads.push(args??{})
  if(args&&Object.keys(args).length)throw {code:'input.invalid'}
  if(window.weatherCapabilityMode==='missing')throw {code:'internal.unavailable',traceId:'synthetic-not-for-display'}
  if(window.weatherCapabilityMode==='malformed')return {schemaVersion:1,runtimeAvailable:true,mode:'available'}
  return {schemaVersion:1,mode:'disabled',runtimeAvailable:false,actualAuthorization:false,policyRevision:null,allowedProviders:[],allowedCities:[],allowedProducts:[],display:false,operationalCache:false,archiveNew:false,privateBackup:false,authorizedFamilyRestore:false,derivedExport:false,reason:'not-connected'}
 }
 if(cmd==='p4_weather_providers_available')return enabled
 if(args?.token!=='member-0')throw {code:'session.locked'}
 if(cmd==='p4_weather_providers'){
  if(args.change){if(args.change.expectedRevision!==providerBook.revision)throw {code:'record.revisionConflict'};window.weatherPreferenceWrites.push(structuredClone(args.change));providerBook.provider=args.change.provider;providerBook.revision++}
  return structuredClone(providerBook)
 }
 if(cmd==='p4_weather_legacy_status'){
  const result=window.legacyStatusMalformed?{schemaVersion:1,cleanupAvailable:true,providers:[{providerId:'qweather',state:'configured',key:'fixture-never-display'}]}:{schemaVersion:1,cleanupAvailable:false,providers:[{providerId:'qweather',state:window.legacyVariant??'bound-metadata'},{providerId:'weatherapi',state:'cleanup-pending'}]}
  if(window.holdLegacy){window.holdLegacy=false;await new Promise(ok=>window.releaseLegacy=ok)}
  return result
 }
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
  // Real Desk > Settings route, exact native closed DTO plus local CAS.
  const route=s(p,'weather-service-route'),status=s(p,'weather-service-status'),selectSource=s(p,'weather-service-provider-select'),reloadService=s(p,'weather-service-reload')
  await route.waitFor();await selectSource.waitFor();await s(p,'weather-legacy-qweather').waitFor()
  assert.equal(await status.getAttribute('data-state'),'not-connected');assert.equal(await status.getAttribute('data-authorization'),'false')
  assert.equal(await selectSource.locator('option').count(),5);assert.equal(await selectSource.inputValue(),'qweather')
  assert.equal(await route.locator('input,textarea').count(),0);assert.equal(await s(p,'weather-provider-panel').count(),0)
  await selectSource.selectOption('visual-crossing');await s(p,'weather-service-provider-save').click();await s(p,'weather-service-provider-saved').waitFor()
  assert.deepEqual(await p.evaluate(()=>window.weatherPreferenceWrites),[{expectedRevision:4,provider:'visual-crossing'}])
  assert.equal(await status.getAttribute('data-state'),'not-connected')
  assert.equal(await reloadService.isDisabled(),false);await checkAction(reloadService)
  // Malformed/missing public capability and unexpected positive migration
  // metadata must not expose any old controls, nor display the raw payload.
  await p.evaluate(()=>{window.weatherCapabilityMode='malformed';window.legacyStatusMalformed=true})
  await reloadService.click();await p.waitForFunction(()=>document.querySelector('[data-test=weather-service-status]')?.dataset.state==='unknown')
  await s(p,'weather-legacy-unknown').waitFor();assert.equal(await p.getByText('fixture-never-display').count(),0)
  assert.equal(await route.locator('input,textarea').count(),0)
  await p.evaluate(()=>window.weatherCapabilityMode='missing')
  await reloadService.click();await p.waitForFunction(()=>document.querySelector('[data-test=weather-service-status]')?.dataset.state==='unknown')
  await reloadService.waitFor();assert.equal(await p.getByText('synthetic-not-for-display').count(),0)
  await p.waitForFunction(()=>!document.querySelector('[data-test=weather-service-reload]')?.disabled)
  await p.evaluate(()=>{window.weatherCapabilityMode='closed';window.legacyStatusMalformed=false})
  await reloadService.click();await p.waitForFunction(()=>document.querySelector('[data-test=weather-service-status]')?.dataset.state==='not-connected')
  await s(p,'weather-legacy-qweather').waitFor()
  // Stale read from the previous settings view cannot publish after navigation.
  await p.evaluate(()=>{window.holdLegacy=true;window.legacyVariant='configured'})
  await reloadService.click();await p.waitForFunction(()=>typeof window.releaseLegacy==='function')
  await category('ai');await category('weather')
  await p.evaluate(()=>window.legacyVariant='absent')
  await s(p,'weather-legacy-qweather').waitFor()
  await p.waitForFunction(()=>!document.querySelector('[data-test=weather-service-reload]')?.disabled)
  await reloadService.click()
  await s(p,'weather-legacy-qweather').filter({hasText:/未登记旧配置|No registered legacy/}).waitFor()
  await p.evaluate(()=>window.releaseLegacy());await p.waitForTimeout(30)
  assert.match(await s(p,'weather-legacy-qweather').innerText(),/未登记旧配置|No registered legacy/)
  assert(await route.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'application weather route overflow')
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
  assert(await p.evaluate(()=>window.weatherCapabilityReads.length>0&&window.weatherCapabilityReads.every(args=>Object.keys(args).length===0)))
  assert(await p.evaluate(()=>![...window.p4Commands,...window.allCalls].some(cmd=>/^(p4_weather_live_available|p4_air_live_available|p4_location_available|p4_weather_credential|p4_save_weather_|p4_revoke_weather_|p4_commercial_weather|p4_weather_service_(prepare|start|cancel)|p4_weather_legacy_(prepare|confirm|cancel)|(?:prepare|start|cancel)_p4_(location|weather|forecast|air|commercial))/.test(cmd))),'old/direct or write permission commands executed')
  await p.getByRole('button',{name:lang==='zh'?'移除服务配置':'Remove service configuration',exact:true}).click();await p.getByRole('button',{name:lang==='zh'?'确认':'Confirm',exact:true}).click();await s(p,'p4-saved-target').waitFor({state:'detached'});assert.deepEqual(errors,[]);assert.deepEqual(external,[]);await p.close();console.log('PASS signed-in candidate '+lang+'/'+theme+' '+width+'×'+height+' / credentials '+keys)
 }
 }finally{if(browser)await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);process.exitCode=1})
