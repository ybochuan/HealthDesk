// Run after npm run build; synthetic IPC and a disposable Chromium browser context only.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
// Chromium with synthetic IPC only; this must never open a live member database.
function synthetic({lang,theme}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const a={id:'a',name:'Twin synthetic',label:'First',role:'selfRole',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const b={...a,id:'b',role:'child',label:'Second',profileAvailable:true,creationOrigin:'manual'}
 let serial=0,token='',profile=''
 const menu=()=>({accountId:'synthetic-family',selfMemberId:'a',username:'family-fixture',members:[a,b],token:token='menu-'+(++serial),restoreCleanupPending:false,backups:[]})
 const start=m=>{profile=m.id;return {...Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(k=>[k,[]])),
   token:token='member-'+(++serial),profile,member:m}}
 window.__historyCalls=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,args={})=>{
  if(cmd==='authenticate')return menu()
  if(cmd==='enter')return start(args.member==='a'?a:b)
  if(cmd==='resume_locked')return start(profile==='b'?b:a)
  if(cmd==='leave')return menu()
  if(cmd==='lock'){token='';return}
  if(cmd==='pending_alerts'||cmd==='reminder_agenda')return []
  if(cmd==='preview_enabled'||cmd==='locked_alert_status'||cmd==='safety_candidate_enabled')return false
  if(cmd==='read_alerts')return {enabled:false,version:1}
  if(cmd==='ingest_receipts'){
   if(!token.startsWith('member-')||token!==args.token)throw {code:'session.locked'}
   const scope=profile
   window.__receiptCall={args,scope}
   if(window.__holdReceipt){window.__holdReceipt=false;await new Promise(r=>window.__releaseReceipt=r)}
   return scope==='a'?Array.from({length:22},(_,i)=>22-i).filter(n=>args.before===null||n<args.before).slice(0,args.limit).map(n=>({
    seq:n,sourceNamespace:'fixture.scale',sourceInstance:'instance-a',slotId:'slot-a',slotLabel:n===22?'Unchanged-only receipt A':'Receipt A #'+n,
    claimedMode:'delegate',batchId:'receipt-a-'+n,confirmedAt:'2026-12-22T10:10:00.000Z',submitterVerified:false,
    ...(n===22?{deviceBound:true}:n===21?{deviceBound:false}:{}),inserted:0,revised:0,unchanged:2
   })):[]
  }
  if(cmd==='ingest_history'){
   if(!token.startsWith('member-')||token!==args.token)throw {code:'session.locked'}
   const scope=profile
   window.__historyCalls.push({args,scope})
   if(window.__holdHistory){window.__holdHistory=false;await new Promise(r=>window.__releaseHistory=r)}
   if(window.__badHistory){window.__badHistory=false;return [{}]}
   const seqs=scope==='a'?Array.from({length:23},(_,i)=>23-i):[1]
   return seqs.filter(n=>args.before===null||n<args.before).slice(0,args.limit).map(n=>({
    seq:n,sourceNamespace:'fixture.scale',sourceInstance:'instance-'+scope,slotId:'slot-'+scope,slotLabel:'External '+scope+' #'+n,
    claimedMode:'delegate',batchId:'receipt-'+scope+'-'+n,version:1,receivedAt:'2026-12-22T10:00:00.000Z',submitterVerified:false,
    ...(scope==='a'&&n===23?{deviceBound:true}:n===22?{deviceBound:false}:{}),event:{op:'upsert',identity:{external_id:'sample-'+n},revision:7,origin:{app:'fixture-app',device:null},
     payload:{kind:'weight',at:{utc:'2026-12-22T08:00:00.000Z',offset_min:480,zone:'Asia/Shanghai'},value:'12345.6700',unit:'g'}},
    projection:{projection_version:1,iana_tzdb:'2026f',view:{kilograms:'12.34567',date:'2026-12-22'}}
   }))
  }
  return true
 }}
}
;(async()=>{
 await new Promise((ok,no)=>{server.once('error',no);server.listen(0,'127.0.0.1',ok)})
 const base='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch({headless:true,...(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})})
 try{for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1440,900]]){
  const p=await browser.newPage({viewport:{width,height}});p.setDefaultTimeout(8000)
  const by=k=>p.locator('[data-test="'+k+'"]')
  const choose=async label=>{await p.getByRole('button',{name:new RegExp('Twin synthetic · '+label)}).click();await by('family').waitFor()}
  try{
   await p.route('**/*',r=>new URL(r.request().url()).origin===base?r.continue():r.abort())
   await p.addInitScript(synthetic,{lang,theme});await p.goto(base)
   await by('username').locator('input').fill('family-fixture')
   await p.locator('.gate input[type=password]').fill('synthetic-login-pass')
   await p.locator('.gate button[type=submit]').click()
   await choose('First')
   const openHistory=async()=>{
    if(width<959){await by('workspace-nav-toggle').click();await by('externalHistory-menu').press('Enter')}
    else await by('externalHistory').press('Enter')
    await by('member-external-history').waitFor()
   }
   const frame=by('member-external-history'),rows=by('external-history-row')
   const openReceipts=()=>by('external-history-receipts').press('Enter')
   const openRows=()=>by('external-history-records').press('Enter')
   await openHistory();await frame.getByText('External a #23',{exact:true}).waitFor()
   const paired=lang==='zh'?'已配对设备 · 未核实本人身份':'Paired device · person not verified'
   const file=lang==='zh'?'文件提交人未验证':'File submitter not verified'
   async function checkSources(items){
    assert.equal(await items.first().getByText(paired,{exact:true}).count(),1)
    assert.equal(await items.nth(1).getByText(file,{exact:true}).count(),1)
    assert.equal(await items.nth(2).getByText(file,{exact:true}).count(),1,'Legacy rows without deviceBound must remain unverified file data')
   }
   await checkSources(rows)
   assert.equal(await rows.count(),20);assert(await by('external-history-previous').isDisabled())
   assert.equal(await frame.getByText('External b #1',{exact:true}).count(),0)
   await rows.first().locator('summary').press('Enter')
   await rows.first().locator('[data-test=import-record]').waitFor()
   const geometry=await rows.first().evaluate(row=>{
    const details=row.querySelector('details'),record=details.querySelector('[data-test=import-record]')
    return {
     row:row.getBoundingClientRect().width, details:details.getBoundingClientRect().width, record:record.getBoundingClientRect().width,
     contentFits:row.scrollWidth<=row.clientWidth+1&&details.scrollWidth<=details.clientWidth+1,
     titleHeight:record.querySelector('.ir-title').getBoundingClientRect().height,
    }
   })
   assert(geometry.details>=geometry.row*.88&&geometry.record>=geometry.details*.96,'Expanded record must use the full history card width')
   if(width===1440)assert(geometry.record>=700,'Wide workspace must not squeeze expanded details into one narrow column')
   assert(geometry.titleHeight>0&&geometry.titleHeight<=44,'Workspace header CSS must not inflate the short metric heading')
   assert(geometry.contentFits&&await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
   assert.match(await rows.first().innerText(),/12345\.6700/)
   assert.match(await rows.first().innerText(),/12\.34567/)
   assert.match(await rows.first().innerText(),/2026-12-22T10:00:00\.000Z/)
   await by('external-history-next').press('Enter')
   await frame.getByText('External a #3',{exact:true}).waitFor()
   assert.equal(await rows.count(),3);assert(await by('external-history-next').isDisabled())
   assert.equal(await p.evaluate(()=>document.activeElement?.tagName),'H2')
   assert.deepEqual(await p.evaluate(()=>window.__historyCalls.slice(0,2).map(x=>[x.args.before,x.args.limit,x.scope])),[[null,21,'a'],[4,21,'a']])
   await by('external-history-previous').click();await frame.getByText('External a #23',{exact:true}).waitFor()
   await openReceipts();await frame.getByText('Unchanged-only receipt A',{exact:true}).waitFor()
   await checkSources(by('external-receipt-row'))
   assert.equal(await rows.count(),0)
   assert.match(await by('external-receipt-counts').first().textContent(),lang==='zh'?/未变 2/:/Unchanged: 2/)
   assert.deepEqual(await p.evaluate(()=>[window.__receiptCall.args.before,window.__receiptCall.args.limit,window.__receiptCall.scope]),[null,21,'a'])
   await by('external-history-next').press('Enter');await frame.getByText('Receipt A #2',{exact:true}).waitFor()
   assert.equal(await by('external-receipt-row').count(),2);assert(await by('external-history-next').isDisabled())
   assert.equal(await p.evaluate(()=>window.__receiptCall.args.before),3)
   await p.evaluate(()=>window.__holdReceipt=true);await by('external-history-refresh').click();await p.waitForFunction(()=>!!window.__releaseReceipt)
   await openRows();await frame.getByText('External a #23',{exact:true}).waitFor();await p.evaluate(()=>window.__releaseReceipt())
   assert.equal(await frame.getByText('Unchanged-only receipt A',{exact:true}).count(),0)
   await p.evaluate(()=>window.__badHistory=true);await by('external-history-refresh').click()
   await frame.getByRole('alert').waitFor();assert.equal(await rows.count(),20)
   await p.evaluate(()=>window.__holdHistory=true);await by('external-history-refresh').click()
   await p.waitForFunction(()=>!!window.__releaseHistory)
   await by('family').click();await choose('Second');await openHistory()
   await frame.getByText('External b #1',{exact:true}).waitFor();await p.evaluate(()=>window.__releaseHistory())
   assert.equal(await rows.count(),1);assert.equal(await frame.getByText('External a #23',{exact:true}).count(),0)
   await openReceipts();await frame.getByText(lang==='zh'?'此档案没有已导入的外部批次。':'No external batches have been imported into this profile.',{exact:true}).waitFor()
   assert.equal(await p.evaluate(()=>window.__receiptCall.scope),'b');assert.equal(await frame.getByText('Unchanged-only receipt A',{exact:true}).count(),0)
   await openRows();await frame.getByText('External b #1',{exact:true}).waitFor()
   await p.evaluate(()=>{window.__holdHistory=true;window.__releaseHistory=null});await by('external-history-refresh').click()
   await p.waitForFunction(()=>!!window.__releaseHistory)
   await p.evaluate(()=>{window.dispatchEvent(new Event('hd-session-lock'));window.__releaseHistory()})
   await by('locked-password').waitFor();assert.equal(await frame.count(),0)
   assert.equal(await p.evaluate(()=>JSON.stringify(localStorage).includes('External')),false)
   assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
   console.log('PASS IA-5 member external history',lang,theme,width,height)
  }finally{await p.close()}
 }}finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
