const {matrix720,checkView,checkAction,loopbackAssetsOnly}=require('./p4-ui-matrix.cjs')
// Actual Vue build in Chromium; the only transport here is a synthetic Tauri mock.
// Provider endpoints (including loopback "providers") are never contacted.
const assert=require('node:assert/strict'),fs=require('node:fs/promises'),path=require('node:path'),http=require('node:http')
const {mock}=require('./settings-integration.browser.cjs'),{nativeEvidenceFixture}=require('./p4-analysis-workbench.browser.cjs')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package')),root=path.resolve('p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const f=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://local').pathname))
 if(!f.startsWith(root+path.sep))return res.writeHead(404).end()
 try{res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(f)]||'application/octet-stream'}).end(await fs.readFile(f))}catch{res.end()}
})
function sendFixture({cap,fixed}){
 const base=window.__TAURI_INTERNALS__.invoke,hex=c=>c.repeat(32),calls=window.sendCalls=[]
 let count=0
 window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
  if(cmd==='p4_analysis_send_available')return cap
  if(cmd==='p4_list_ai_profiles'){
   const ps=await base(cmd,args),p=ps[0]
   return [p,{...ps[1],draft:{...ps[1].draft,destination:{...ps[1].draft.destination,origin:'https://unknown.example',networkClass:'publicHttps'}},origin:'https://unknown.example'}]
  }
  if(cmd==='save_p4_analysis')return 1
  if(cmd==='p4_analysis_history')return [{seq:1,model:'Synthetic',saved:123456789}]
  if(cmd==='p4_analysis_detail')return args.nonce?'HealthDesk-fixture.json':{deleteTicket:'delete',nonce:window.staleArchiveReference?null:'once',report:{version:1,saved:123456789,model:'Synthetic',reference:1,sourcesCurrent:true,referenceCurrent:!window.staleArchiveReference,origins:[],result:{observations:[window.frozenFact],comparisons:[],clinicianQuestions:[]}}}
  if(!['prepare_p4_analysis_send','start_p4_analysis_send','cancel_p4_analysis_send'].includes(cmd))return base(cmd,args)
  calls.push({cmd,args:structuredClone(args)})
  if(cmd==='cancel_p4_analysis_send')return null
  if(cmd==='prepare_p4_analysis_send'){
   if(window.unverified)throw {code:'ai.permissionDenied',traceId:'SECRET-FIXTURE'}
   if(window.prepRejected)throw {code:'ai.evidenceRejected',traceId:'f'.repeat(32),message:'RAW_PROVIDER_PRIVATE_FIXTURE'}
   const r=args.selection.rows[0],evidenceId=hex('e'),fact={evidenceId,sourceAlias:hex('d'),metricCode:'hba1c',date:'2026-12-10',value:'4.30',unit:'%'}
   const facts={schema:1,scope:'singleReport',sources:[{sourceAlias:fact.sourceAlias}],facts:[fact],comparisons:[]}
   const taskId=(++count).toString(16).padStart(32,'0')
   const out={taskId,digest:'c'.repeat(64),recipient:'http://127.0.0.1:9998/v1/chat/completions',method:'POST',modelId:'demo-0',routeDisclosure:'loopbackMayForward',referenceVersion:2,expiresInSeconds:window.shortSendTTL?1:120,
    payloadJson:JSON.stringify({model:'demo-0',messages:[{role:'system',content:fixed},{role:'user',content:JSON.stringify(facts)}],stream:false,max_tokens:2048}),
    origins:[{evidenceId,reportId:r.reportId,index:r.index,revision:r.expectedRevision,page:2,rect:[1,2,3,4]}],omitted:[]}
   window.frozenFact=fact
   if(window.holdSendPrep){window.holdSendPrep=false;await new Promise(ok=>window.releaseSendPrep=ok)}
   return out
  }
  const out={taskId:args.taskId,observations:[window.frozenFact],comparisons:[],limitations:['selectedRecordsOnly','notDiagnostic'],clinicianQuestions:['measurementConditions']}
  if(window.malformed)out.prose='UNTRUSTED-MODEL-FIXTURE'
  if(window.holdSend){window.holdSend=false;await new Promise(ok=>window.releaseSend=ok)}
  return out
 }
}
const select=(p,n)=>p.locator('[data-test="'+n+'"]'),hex=c=>c.repeat(32)
;(async()=>{
 const fixed=await fs.readFile('p1/core/src/network_policy/endpoint/analysis-instructions-v1.txt','utf8')
 await new Promise(ok=>server.listen(0,'127.0.0.1',ok));const home='http://127.0.0.1:'+server.address().port
 let browser;try{
  browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  for(const [cap,lang,theme,width,height] of [[false,'zh','dark',1440,900],['true','en','light',853,480],[true,'zh','light',1440,900],[true,'en','dark',853,480],...matrix720.map(c=>[true,...c])]){
   const p=await browser.newPage({viewport:{width,height},reducedMotion:'reduce',serviceWorkers:'block'}),s=n=>select(p,n),errors=[],external=[]
   try{
    p.setDefaultTimeout(7000);p.on('pageerror',e=>errors.push(e.message));await loopbackAssetsOnly(p,home,external)
    await p.addInitScript({content:';('+mock.toString()+')('+JSON.stringify({lang,theme,candidate:false})+');('+nativeEvidenceFixture.toString()+')(true);('+sendFixture.toString()+')('+JSON.stringify({cap,fixed})+');'})
    await p.goto(home);await s('username').locator('input').fill('Demo');await p.locator('.gate input[type=password]').first().fill('Synthetic-password');await p.locator('.gate button[type=submit]').click()
    await p.locator('.person').first().click();await s('p4-analysis-launch').click()
    const set=async()=>{await s('analysis-service').selectOption(hex('a'));await s('analysis-report-0').selectOption(hex('1'));await s('analysis-row-0-1').check()}
    await set();await checkView(p,lang,theme,width,height);assert.deepEqual(await p.evaluate(()=>window.sendCalls),[])
    if(cap!==true){assert.deepEqual(errors,[]);assert.deepEqual(external,[]);assert.equal(await s('analysis-send-panel').count(),0);assert.equal(await p.evaluate(()=>window.sendCalls.length),0);console.log('PASS no send for non-true capability',cap);continue}
    await s('analysis-service').selectOption(hex('b'));await s('send-unsupported').waitFor();assert.equal(await s('send-prepare').count(),0)
    await s('analysis-service').selectOption(hex('a'));await p.evaluate(()=>window.unverified=true);await s('send-prepare').click();await s('send-failure').getByRole('button').waitFor()
    assert(!(await s('send-failure').innerText()).includes('SECRET-FIXTURE'));await p.evaluate(()=>window.unverified=false)
    await p.evaluate(()=>window.prepRejected=true);await s('send-prepare').click();await s('send-failure').waitFor();const prepError=await s('send-failure').innerText();assert(prepError.includes('ai.evidenceRejected')&&prepError.includes('f'.repeat(32)));assert(/本次未发送|nothing was sent/i.test(prepError));assert(!prepError.includes('RAW_PROVIDER_PRIVATE_FIXTURE'));assert.equal(await p.evaluate(()=>window.sendCalls.filter(x=>x.cmd==='start_p4_analysis_send').length),0);await p.evaluate(()=>window.prepRejected=false)
    const consent=async()=>{await s('send-sensitive').check();await s('send-cost').check();assert(await s('send-start').isDisabled());await s('send-forward').check()}
    assert.equal(await s('send-prepare').innerText(),lang==='zh'?'查看实际发送内容':'Review actual request');await s('send-prepare').press('Enter');await s('send-review').waitFor();const body=JSON.parse(await s('send-body').innerText());assert.equal(body.messages[0].content,fixed);assert.equal(JSON.parse(body.messages[1].content).facts[0].value,'4.30')
    assert((await s('send-review').innerText()).includes('HTTP'));assert.equal(await p.evaluate(()=>window.sendCalls.filter(x=>x.cmd==='start_p4_analysis_send').length),0)
    await consent();await checkAction(s('send-start'));await s('send-start').press('Enter');await s('send-result').waitFor();assert.match(await s('send-usage-unknown').innerText(),/实际用量和费用未知|Actual usage and charges are unknown/);await s('archive-save').click()
    const archive=s('archive')
    await archive.locator('button').first().click()
    await archive.locator('.versions button').click()
    assert((await archive.locator('article').innerText()).includes('4.30'))
    assert(await archive.evaluate(e=>e.scrollWidth<=e.clientWidth+1))
    const output=archive.locator('article button').first()
    assert(await output.isDisabled())
    await archive.locator('input').first().check();await output.click()
    await archive.getByText(/HealthDesk-fixture/).waitFor()
    await p.evaluate(()=>window.staleArchiveReference=true)
    await archive.locator('.versions button').click()
    await archive.getByRole('status').filter({hasText:/参考库版本已变更|reference version changed/i}).waitFor()
    assert.equal(await archive.locator('article details').count(),0)
    assert((await archive.locator('article').innerText()).includes('4.30'))
    await p.evaluate(()=>window.staleArchiveReference=false)
    await s('send-evidence-link').press('Enter');assert(await s('send-local-facts').locator('li').evaluate(e=>e===document.activeElement))
    const args=await p.evaluate(()=>window.sendCalls.find(x=>x.cmd==='start_p4_analysis_send').args);assert.deepEqual(Object.keys(args).sort(),['consent','digest','expectedRevision','selection','serviceId','taskId','token'])
    assert.deepEqual(args.consent,{sendSensitiveData:true,acceptPossibleCharge:true,acknowledgeForwarding:true})
    await s('send-prepare').click();assert(!await s('send-sensitive').isChecked());await consent();await p.evaluate(()=>window.malformed=true);await s('send-start').click();await s('send-failure').waitFor()
    assert.equal(await s('send-result').count(),0);assert((await s('send-local-facts').innerText()).includes('4.30'));assert(!(await s('analysis-send-panel').innerText()).includes('UNTRUSTED-MODEL-FIXTURE'))
    await p.evaluate(()=>{window.malformed=false;window.holdSend=true});await s('send-prepare').click();await consent();await s('send-start').click();await p.waitForFunction(()=>typeof window.releaseSend==='function')
    await s('send-cancel').click();await p.evaluate(()=>window.releaseSend());await s('send-state').filter({hasText:/无法撤回|cannot be recalled/}).waitFor();assert.equal(await s('send-result').count(),0)
    await p.evaluate(()=>window.shortSendTTL=true);await s('send-prepare').click();await s('send-review').waitFor();await s('send-state').filter({hasText:/过期|expired/}).waitFor();assert.equal(await s('send-review').count(),0)
    await p.evaluate(()=>{window.shortSendTTL=false;window.holdSendPrep=true});await s('send-prepare').click();await p.waitForFunction(()=>typeof window.releaseSendPrep==='function');const before=await p.evaluate(()=>window.sendCalls.filter(x=>x.cmd==='cancel_p4_analysis_send').length)
    await s('analysis-row-0-1').uncheck();await p.evaluate(()=>window.releaseSendPrep());await p.waitForFunction(n=>window.sendCalls.filter(x=>x.cmd==='cancel_p4_analysis_send').length>n,before)
    await set();await s('send-prepare').click();await consent();await p.evaluate(()=>{delete window.releaseSend;window.holdSend=true});await s('send-start').click()
    await p.waitForFunction(()=>typeof window.releaseSend==='function');await p.evaluate(()=>{window.analysisVisibility(true);window.releaseSend()});await s('analysis-send-panel').waitFor({state:'detached'})
    await p.evaluate(()=>window.analysisVisibility(false));await set();assert.equal(await s('send-result').count(),0);assert.equal(await s('send-review').count(),0)
    assert(await s('analysis-send-panel').evaluate(e=>e.scrollWidth<=e.clientWidth+1));assert.deepEqual(errors,[]);assert.deepEqual(external,[]);console.log('PASS isolated one-shot consent, route, evidence, cancel, expiry, stale result and safe rejection',lang,theme,width,height)
   }finally{await p.close()}
  }
 }finally{await browser?.close();await new Promise(ok=>server.close(ok))}
})().catch(e=>{console.error(e);process.exitCode=1})
