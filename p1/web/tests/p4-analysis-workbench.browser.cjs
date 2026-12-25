const {matrix720,checkView,checkAction,checkFocusedAction,loopbackAssetsOnly}=require('./p4-ui-matrix.cjs')
// Production Vue entry, synthetic Tauri IPC and loopback-only static assets. No provider calls.
const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const http = require('node:http')
const path = require('node:path')
const { mock } = require('./settings-integration.browser.cjs')
const { chromium } = require(process.env.HEALTHDESK_PLAYWRIGHT || path.resolve('.p0/design-tools/playwright/package'))
const root = path.resolve('p1/web/dist')
const server = http.createServer(async (req, res) => {
  const route = new URL(req.url, 'http://local').pathname
  const file = path.resolve(root, '.' + (route === '/' ? '/index.html' : route))
  if (!file.startsWith(root + path.sep)) return res.writeHead(404).end()
  try {
    const buf = await fs.readFile(file)
    res.writeHead(200, { 'content-type': ({ '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml' })[path.extname(file)] || 'application/octet-stream' }).end(buf)
  } catch { res.writeHead(404).end() }
})
function native(cap){
 const old=window.__TAURI_INTERNALS__.invoke,calls=window.evidenceCalls=[],id=c=>c.repeat(32)
 let n=100;const callbacks=new Map,events=new Map
 window.__TAURI_INTERNALS__.transformCallback=f=>{const i=++n;callbacks.set(i,f);return i}
 window.__TAURI_EVENT_PLUGIN_INTERNALS__={unregisterListener:(_event,id)=>events.delete(id)}
 window.analysisListeners=()=>events.size;window.invalidateAnalysis=()=>{for(const [id,cb] of events)callbacks.get(cb)?.({id,event:'p4-probe-invalidated',payload:null})}
 window.analysisVisibility=hidden=>{Object.defineProperty(document,'hidden',{configurable:true,value:hidden});document.dispatchEvent(new Event('visibilitychange'))}
 const profiles=['a','b'].map((c,i)=>({id:id(c),revision:1,endpointRevision:1,draft:{catalogVersion:1,presetId:'custom',protocol:'chatCompletions',authKind:'noKey',modelId:'demo-'+i,destination:{kind:'custom',origin:'http://127.0.0.1:9998',prefix:'/v1',networkClass:'loopbackHttp'}},origin:'http://127.0.0.1:9998',pathPrefix:'/v1',keyRevision:0,hasKey:false,cleanupPending:false,needsRevoke:false}))
 const row=(metric,value)=>({metric,date:'2026-12-10',value,unit:'%',context:'not for payload',range:'private original range',flag:'report flag',page:2,rect:[1,2,3,4]})
 const report=(c)=>({id:id(c),pages:4,name:'Local-only report '+c,candidates:[row('pending','99')],decisions:[
  {index:1,skip:false,row:row('HbA1c',c==='1'?'4.30':'4.70')},{index:2,skip:false,row:row('unsupported','20')},
  {index:3,skip:false,row:row('voided','30')},{index:4,skip:true,row:row('skipped','98')}
 ],audit:[],revisions:[{change:{index:3,action:'voidResult',row:null}}]})
 window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
  if(cmd==='plugin:event|listen'&&args?.event==='p4-probe-invalidated'){const id=++n;events.set(id,args.handler);return id}
  if(cmd==='plugin:event|unlisten')return null
  if(cmd==='enter'){const s=await old(cmd,args);return {...s,reports:[report('1'),report('2')],encounters:[
   {at:'2026-12-10',edit:{id:id('9'),operation:id('8'),expected:0,action:'create',row:{
    date:'2026-12-10',hospital:'Synthetic clinic',department:'Test',doctor:'',reason:'Follow-up',
    diagnosis:'',advice:'',revisit:'',note:'NEVER_RENDER',links:['report:'+id('1')]
   }}}
  ]}}
  if(window.timelineFixture&&['meal_calendar','oral_calendar','lifestyle'].includes(cmd)){
   window.timelineFixture.push(cmd)
   const day={date:'2026-12-09',time:'12:00'}
   if(cmd==='oral_calendar')return new Promise(resolve=>{window.finishOral=()=>resolve([{...day,id:id('b'),kind:'brush'}])})
   if(cmd==='meal_calendar')return [{...day,id:id('a'),kind:'lunch'}]
   if(window.failLife)throw 'input.invalid'
   return {templates:{test:{name:'Local water',kind:'quantity',unit:'mL',enabled:true}},entries:{water:{metric:'test',reading:{...day,value:'0.00',note:'NEVER_RENDER'},voided:false}}}
  }
  if(!cmd.startsWith('p4_'))return old(cmd,args)
  calls.push({cmd,args:structuredClone(args)})
  if(cmd==='p4_settings_available')return true
  if(cmd==='p4_analysis_send_available')return false
  if(cmd==='p4_analysis_available')return cap
  if(cmd==='p4_ai_key_available')return false
  if(cmd==='p4_list_ai_profiles')return profiles
  if(cmd==='p4_analysis_cancel')return null
  if(cmd==='p4_analysis_confirm'){if(window.rejectVerify)throw {code:'record.revisionConflict',traceId:'secret trace'};return {state:'verifiedLocally',networkUsed:false}}
  if(cmd!=='p4_analysis_prepare')throw Error('Unexpected IPC')
  const selected=args.selection.rows,scope=args.selection.scope,accepted=selected.filter(r=>r.index===1),aliases=[...new Set(accepted.map(r=>r.reportId))].map((reportId,i)=>({reportId,sourceAlias:id(i?'c':'d')}))
  const facts=accepted.map((r,i)=>({evidenceId:id(i?'f':'e'),sourceAlias:aliases.find(a=>a.reportId===r.reportId).sourceAlias,metricCode:'hba1c',date:'2026-12-10',value:r.reportId===id('1')?'4.30':'4.70',unit:'%'}))
  const origins=accepted.map((r,i)=>({evidenceId:facts[i].evidenceId,reportId:r.reportId,index:r.index,revision:1,page:2,rect:[1,2,3,4]})),count=selected.length-accepted.length
  const canConfirm=aliases.length===(scope==='singleReport'?1:2),p=profiles.find(p=>p.id===args.serviceId)
  const out={canConfirm,previewId:canConfirm?id('8'):null,digest:'9'.repeat(64),recipient:p.origin+p.pathPrefix,modelId:p.draft.modelId,routeDisclosure:'loopbackMayForward',referenceVersion:3,expiresInSeconds:canConfirm?(window.shortTTL?1:120):0,
   payloadJson:JSON.stringify({schema:1,scope,sources:aliases.map(({sourceAlias})=>({sourceAlias})),facts,comparisons:[]}),origins,omitted:count?[{reason:'unsupportedMetric',count}]:[]}
  if(window.badPrepare)out.payloadJson=JSON.stringify({...JSON.parse(out.payloadJson),internalRecord:'SENSITIVE-FIXTURE'})
  if(window.holdPrepare){window.holdPrepare=false;await new Promise(ok=>window.releaseEvidence=ok)}
  return out
 }
}
const s=(page,id)=>page.locator('[data-test="'+id+'"]'),id=c=>c.repeat(32)
module.exports.nativeEvidenceFixture=native
if(require.main===module)(async()=>{
 await new Promise(ok=>server.listen(0,'127.0.0.1',ok));const home='http://127.0.0.1:'+server.address().port
 let browser;try{
  browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,headless:true,args:['--no-sandbox']}:{channel:'msedge',headless:true})
  for(const [cap,lang,theme,width,height] of [[false,'zh','dark',1440,900],['true','en','light',853,480],[true,'zh','light',1440,900],[true,'en','dark',853,480],...matrix720.map(c=>[true,...c])]){
   const p=await browser.newPage({viewport:{width,height},reducedMotion:'reduce',serviceWorkers:'block'})
   try{
    p.setDefaultTimeout(8000);const errors=[],external=[]
    p.on('pageerror',e=>errors.push(e.message));await loopbackAssetsOnly(p,home,external)
    await p.addInitScript({content:';('+mock.toString()+')('+JSON.stringify({lang,theme,candidate:false})+');('+native.toString()+')('+JSON.stringify(cap)+')'})
    await p.goto(home);await s(p,'username').locator('input').fill('Demo');await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
    await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click();await s(p,'workspace-nav-toggle').waitFor()
    await p.waitForFunction(()=>window.evidenceCalls.some(x=>x.cmd==='p4_analysis_available'))
    await checkView(p,lang,theme,width,height)
    if(cap!==true){assert.deepEqual(errors,[]);assert.deepEqual(external,[]);assert.equal(await s(p,'p4-analysis-launch').count(),0);assert.equal(await p.evaluate(()=>window.evidenceCalls.filter(x=>x.cmd.startsWith('p4_analysis_')&&x.cmd!=='p4_analysis_available').length),0);console.log('PASS strict unavailable capability',JSON.stringify(cap));continue}
    assert.equal(await s(p,'p4-analysis-launch').innerText(),lang==='zh'?'AI 健康分析':'AI health analysis');await checkAction(s(p,'p4-analysis-launch'));await s(p,'p4-analysis-launch').press('Enter');const panel=s(p,'p4-analysis-workbench');await panel.waitFor()
    await p.evaluate(()=>window.timelineFixture=[])
    await s(p,'open-timeline').press('Enter')
    const timeline=s(p,'timeline')
    await timeline.waitFor()
    await s(p,'timeline-to').fill('2026-12-10')
    await s(p,'timeline-from').fill('2026-12-09')
    assert((await timeline.innerText()).includes('4.30'))
    assert(!(await timeline.innerText()).includes('voided'))
    assert.equal(await timeline.locator('article').count(),4)
    assert.deepEqual(await p.evaluate(()=>window.timelineFixture),[])
    const originalScope=await s(p,'visit-categories').innerText()
    await s(p,'timeline-oralHealth').check()
    await p.waitForFunction(()=>typeof window.finishOral==='function')
    await s(p,'timeline-oralHealth').uncheck()
    await s(p,'timeline-meals').check()
    await p.evaluate(()=>window.finishOral())
    assert.equal(await s(p,'timeline-count').innerText(),'5')
    await p.evaluate(()=>window.failLife=true)
    await s(p,'timeline-lifestyle').check()
    await timeline.getByRole('alert').waitFor()
    assert.equal(await s(p,'timeline-count').count(),0)
    await p.evaluate(()=>window.failLife=false)
    await timeline.getByRole('alert').locator('button').click()
    await timeline.getByText(/Local water/).waitFor()
    assert((await timeline.innerText()).includes('0.00 mL'))
    assert(!(await timeline.innerText()).includes('NEVER_RENDER'))
    assert.equal(await s(p,'timeline-count').innerText(),'6')
    assert.equal(await s(p,'visit-categories').innerText(),originalScope)
    await s(p,'query-together').click()
    assert.equal(await timeline.locator('article').count(),2)
    await s(p,'query-combined').press('Enter')
    for(const k of ['bp','weight','temp','pulse','glucose','labs'])await s(p,'rule-'+k).selectOption('ignore')
    assert.equal(await timeline.locator('article').count(),2)
    assert.equal(await s(p,'day-evidence').count(),1)
    assert.equal(await s(p,'timeline-visit').count(),0)
    await s(p,'minimum-meals').fill('2')
    assert.equal(await timeline.locator('article').count(),0)
    await s(p,'match-some').click()
    assert.equal(await timeline.locator('article').count(),1)
    await s(p,'rule-meals').selectOption('exclude')
    assert.equal(await timeline.locator('article').count(),0)
    await s(p,'rule-meals').selectOption('ignore')
    await s(p,'minimum-lifestyle').fill('0')
    await timeline.getByRole('alert').waitFor()
    await s(p,'rule-lifestyle').selectOption('ignore')
    await s(p,'rule-labs').selectOption('include')
    await s(p,'timeline-encounter').check()
    assert.equal(await timeline.locator('article').count(),5)
    assert.equal(await timeline.locator('.relations').count(),3)
    const links=timeline.locator('.relations').filter({hasText:'4.30'})
    await links.locator('summary').click()
    assert.equal(await links.locator('button').count(),2)
    assert(!(await links.innerText()).includes('4.70'))
    assert(!(await timeline.innerText()).includes('NEVER_RENDER'))
    assert(await timeline.evaluate(e=>e.scrollWidth<=e.clientWidth+1))
    await s(p,'timeline-encounter').uncheck()
    assert.equal(await timeline.locator('.relations').count(),0)
    await s(p,'reset-rules').click()
    await s(p,'query-all').click()
    await s(p,'compare-toggle').click()
    await s(p,'compare-mode').selectOption('quarter')
    assert((await s(p,'period-current').innerText()).includes('2026-07-01'))
    assert(await timeline.evaluate(e=>e.scrollWidth<=e.clientWidth+1))
    await s(p,'compare-mode').selectOption('range')
    assert((await s(p,'period-previous').innerText()).includes('2026-12-07'))
    await s(p,'timeline-lifestyle').uncheck()
    await s(p,'timeline-meals').uncheck()
    await s(p,'query-gaps').click()
    assert((await s(p,'timeline-gaps').innerText()).includes('2026-12-09'))
    await s(p,'timeline-labs').uncheck()
    assert.equal(await s(p,'timeline-visit').count(),0)
    assert(await timeline.evaluate(e=>e.scrollWidth<=e.clientWidth+1))
    await s(p,'timeline-back').click();await panel.waitFor()
    const prepare=s(p,'analysis-prepare'),confirm=s(p,'analysis-confirm'),preview=s(p,'analysis-preview'),sel=i=>s(p,'analysis-report-'+i),row=(i,n)=>s(p,'analysis-row-'+i+'-'+n)
    await p.waitForFunction(()=>document.querySelector('[data-test=analysis-service]')?.options.length===3)
    assert(await prepare.isDisabled());assert.equal(await p.locator('main header .date').count(),0);assert.equal(await s(p,'quick').count(),0)
    await s(p,'analysis-service').selectOption(id('a'));await sel(0).selectOption(id('1'))
    assert.equal(await row(0,3).count(),0);assert.equal(await row(0,4).count(),0)
    assert.equal(await panel.getByText('pending',{exact:true}).count(),0)
    await row(0,1).check();await row(0,2).check()
    assert.equal(await p.evaluate(()=>window.evidenceCalls.filter(x=>x.cmd==='p4_analysis_prepare').length),0)
    await checkAction(prepare);await prepare.press('Enter');await preview.waitFor();assert(await confirm.isDisabled());assert(await s(p,'analysis-omitted').isVisible())
    const content=await s(p,'analysis-facts').textContent();assert.equal(JSON.parse(content).facts[0].value,'4.30')
    for(const v of ['Local-only','not for payload','private original','reportId','rect',id('1')])assert(!content.includes(v))
    assert(await preview.getByText('Local-only report 1',{exact:false}).count());assert(await preview.locator('h3').evaluate(e=>e===document.activeElement))
    await s(p,'analysis-consent').press('Space');await p.keyboard.press('Tab');assert(await confirm.evaluate(e=>e===document.activeElement));await p.keyboard.press('Enter');await s(p,'analysis-status').filter({hasText:/已在本机|verified locally/}).waitFor()
    await p.waitForFunction(()=>document.activeElement?.dataset.test==='analysis-prepare');await checkFocusedAction(prepare)
    const args=await p.evaluate(()=>window.evidenceCalls.find(x=>x.cmd==='p4_analysis_confirm').args);assert.deepEqual(Object.keys(args).sort(),['digest','expectedRevision','previewId','selection','serviceId','token']);assert.deepEqual(args.selection.rows.map(x=>Object.keys(x).sort()),Array(2).fill(['expectedRevision','index','reportId']))
    await s(p,'analysis-compareReports').check();await sel(0).selectOption(id('1'));await sel(1).selectOption(id('2'))
    await row(0,1).check();assert(await prepare.isDisabled());await row(1,2).check();await prepare.click();await s(p,'analysis-incomplete').waitFor()
    assert.equal(await confirm.count(),0);assert.equal(await s(p,'analysis-consent').count(),0)
    await row(1,1).check();assert.equal(await preview.count(),0);await prepare.click();await preview.waitFor()
    assert.equal(JSON.parse(await s(p,'analysis-facts').textContent()).facts.length,2);await s(p,'analysis-not-comparable').waitFor();await s(p,'analysis-cancel').click()
    await p.waitForFunction(()=>document.activeElement?.dataset.test==='analysis-prepare');await checkFocusedAction(prepare);assert.equal(await preview.count(),0);await p.evaluate(()=>window.badPrepare=true);await prepare.click();await panel.locator('[role=alert]').waitFor();assert.equal(await preview.count(),0);assert(!(await panel.innerText()).includes('SENSITIVE-FIXTURE'))
    await p.evaluate(()=>{window.badPrepare=false;window.holdPrepare=true});await prepare.click();await p.waitForFunction(()=>typeof window.releaseEvidence==='function')
    await s(p,'analysis-service').selectOption(id('b'));await p.evaluate(()=>window.releaseEvidence());await p.waitForFunction(()=>window.evidenceCalls.filter(v=>v.cmd==='p4_analysis_cancel').length>=3)
    assert.equal(await preview.count(),0)
    await prepare.click();await preview.waitFor();await s(p,'analysis-consent').check();await p.evaluate(()=>window.rejectVerify=true);await confirm.click();await panel.locator('[role=alert]').waitFor();assert.equal(await preview.count(),0)
    assert(!await panel.innerText().then(v=>v.includes('secret trace')))
    await p.evaluate(()=>{window.shortTTL=true;window.rejectVerify=false});await prepare.click();await preview.waitFor()
    await s(p,'analysis-status').filter({hasText:/过期|expired/}).waitFor();assert.equal(await preview.count(),0)
    // Leave while native preparation is still pending. The late receipt must be retired, not handed to the next mount.
    const oldCanceled=await p.evaluate(()=>window.evidenceCalls.filter(c=>c.cmd==='p4_analysis_cancel').length)
    await p.evaluate(()=>{delete window.releaseEvidence;window.holdPrepare=true;window.shortTTL=false});await prepare.click()
    await p.waitForFunction(()=>typeof window.releaseEvidence==='function');await s(p,'back-overview').click()
    await s(p,'p4-analysis-launch').click();await panel.waitFor();await p.evaluate(()=>window.releaseEvidence())
    await p.waitForFunction(old=>window.evidenceCalls.filter(c=>c.cmd==='p4_analysis_cancel').length>old,oldCanceled)
    assert.equal(await preview.count(),0);assert(await prepare.isDisabled())
    assert.equal(await p.evaluate(()=>window.analysisListeners()),1)
    await s(p,'analysis-service').selectOption(id('a'));await sel(0).selectOption(id('1'));await row(0,1).check();await prepare.click();await preview.waitFor()
    await p.evaluate(()=>window.invalidateAnalysis());await preview.waitFor({state:'detached'});assert(await prepare.isDisabled())
    await s(p,'analysis-service').selectOption(id('b'));await sel(0).selectOption(id('1'));await row(0,1).check()
    await p.evaluate(()=>{delete window.releaseEvidence;window.holdPrepare=true});await prepare.click();await p.waitForFunction(()=>typeof window.releaseEvidence==='function')
    const before=await p.evaluate(()=>window.evidenceCalls.filter(c=>c.cmd==='p4_analysis_prepare').length)
    await p.evaluate(()=>{window.analysisVisibility(true);window.releaseEvidence()});await panel.waitFor({state:'detached'});await p.evaluate(()=>window.analysisVisibility(false));await panel.waitFor();assert(await prepare.isDisabled())
    assert.equal(await p.evaluate(()=>window.evidenceCalls.filter(c=>c.cmd==='p4_analysis_prepare').length),before)
    assert(await panel.evaluate(e=>e.scrollWidth<=e.clientWidth+1));await s(p,'back-overview').press('Enter');await s(p,'p4-analysis-launch').waitFor();assert(await s(p,'p4-analysis-launch').evaluate(e=>e===document.activeElement))
    await p.waitForFunction(()=>window.analysisListeners()===0)
    const commands=await p.evaluate(()=>window.evidenceCalls.map(x=>x.cmd));assert(commands.every(c=>['p4_settings_available','p4_analysis_available','p4_analysis_send_available','p4_ai_key_available','p4_list_ai_profiles','p4_analysis_prepare','p4_analysis_confirm','p4_analysis_cancel'].includes(c)))
    assert.deepEqual(errors,[]);assert.deepEqual(external,[]);console.log('PASS local evidence scope/review/expiry protection/cancel/confirmation only; compare, omissions, refusal and return',lang,theme,width,height)
   }finally{await p.close()}
  }
 }finally{await browser?.close();await new Promise(ok=>server.close(ok))}
})().catch(e=>{console.error(e);process.exitCode=1})
