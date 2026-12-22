// Run after npm run build; synthetic IPC and a disposable Chromium browser context only.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
const menu='offline-family-import-menu'
const fixture=({lang,theme})=>{
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const member={id:'a'.repeat(32),name:'Sample Alex',label:'A',role:'selfRole',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const token='test-menu'
 const groups=[
  {groupId:'group-a-1',slotId:'slot-a',slotLabel:'Same source slot',claimedMode:'self',eventCount:1},
  {groupId:'group-a-2',slotId:'slot-a',slotLabel:'Same source slot',claimedMode:'self',eventCount:1},
  {groupId:'group-b-1',slotId:'slot-b',slotLabel:'Other source slot',claimedMode:'delegate',eventCount:1}
 ]
 const members=[member,{...member,id:'b'.repeat(32),label:'B',role:'child'},{...member,id:'c'.repeat(32),label:'C',state:'archived',role:'child'}]
 window.__ofi=[]
 const writes=new Set();let menuToken,serial=0,activeTicket,review
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,args={},options={})=>{
  if(cmd==='authenticate'){menuToken=token+'-'+(++serial);return {token:menuToken,accountId:'testing',selfMemberId:member.id,username:'Synthetic',members,backups:[],restoreCleanupPending:false}}
  if(cmd==='lock'){menuToken=null;activeTicket=null;review=null;return}
  if(!cmd.includes('ingest_'))return true
  window.__ofi.push([cmd,args.ticket,args.groupId,args.memberId,args.expectedRevision])
  const actionToken=cmd==='ingest_package_preview'?new Headers(options.headers).get('x-healthdesk-token'):args.token
  if(actionToken!==menuToken)throw {code:'session.locked'}
  if(cmd==='ingest_package_preview'){
   assertFile(args);window.__receivedRaw=args
   activeTicket='fixture-ticket-'+window.__ofi.length;review=null
   return {ticket:activeTicket,expiresInSeconds:300,groups}
  }
  if(cmd==='cancel_ingest_package'){if(args.ticket===activeTicket){activeTicket=null;review=null};return}
  if(args.ticket!==activeTicket)throw {code:'session.locked'}
  if(cmd==='ingest_group_prepare'){
   const group=groups.find(g=>g.groupId===args.groupId), target=members.find(m=>m.id===args.memberId)
   if(!group||target?.state!=='active'||args.expectedRevision!==1)throw {code:'input.invalid'}
   const reviewTicket='test-review-'+window.__ofi.length
   review={group,target,reviewTicket}
   if(window.__hold)await new Promise(r=>window.__release=r)
   const payload={kind:'weight',at:{utc:'2026-02-12T01:02:03.000Z',offset_min:480,zone:'Asia/Shanghai'},value:'60125.00',unit:'g'}
   return {...group,memberId:target.id,memberName:target.name,memberLabel:target.label,memberRevision:target.revision,
    reviewTicket,groupDigest:'d'.repeat(64),wireDigest:'e'.repeat(64),batchId:group.groupId,sourceNamespace:'fixture.scale',sourceInstance:'test-device',sourceChannel:'fixture',submitterVerified:false,
    events:[{op:'upsert',identity:{external_id:'record-01'},revision:1,origin:{app:'synthetic.app',device:'synthetic-device'},payload}],
    projections:[{projection_version:1,iana_tzdb:'2026f',elapsed_ms:null,staged_ms:null,view:{kilograms:'60.125',date:'2026-02-12'}}]}
  }
  if(cmd==='cancel_ingest_review'){if(args.reviewTicket===review?.reviewTicket)review=null;return}
  if(cmd==='ingest_group_commit'){
   if(args.reviewTicket!==review?.reviewTicket)throw {code:'record.revisionConflict'}
   if(window.__conflict){window.__conflict=false;throw {code:'operation.conflict'}}
   const {group,target}=review;review=null
   const key=group.groupId+target.id,replayed=writes.has(key);writes.add(key)
   if(window.__lost){window.__lost=false;throw {code:'app.unexpected'}}
   return {groupId:group.groupId,slotId:group.slotId,memberId:target.id,receipt:{replayed,batchId:group.groupId,inserted:1,revised:0,unchanged:0}}
  }
 }}
 function assertFile(bytes){if(!(bytes instanceof Uint8Array)||!bytes.length||bytes[0]!==123)throw {code:'input.invalid'}}
}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 const base='http://127.0.0.1:'+server.address().port
 const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH}:{channel:'msedge'})
 try {
  for(const [lang,theme,width,height] of [['zh','light',853,480],['en','dark',1440,900]]){
   const page=await browser.newPage({viewport:{width,height}});page.setDefaultTimeout(10000)
   const by=id=>page.locator('[data-test="'+id+'"]')
   try {
    await page.route('**/*',r=>new URL(r.request().url()).origin===base?r.continue():r.abort())
    await page.addInitScript(fixture,{lang,theme});await page.goto(base)
    const login=async()=>{
     await by('username').locator('input').fill('Synthetic');await page.locator('.gate input[type=password]').fill('synthetic login password');await page.locator('.gate button[type=submit]').click();await by(menu).press('Enter')
    }
    const load=async()=>{await by('ofi-file').setInputFiles({name:'fixture.hdi',mimeType:'application/json',buffer:Buffer.from('{"synthetic":true}')});await by('ofi-preview').click();await by('ofi-group').first().waitFor()}
    const choose=async(row,letter)=>{await by('ofi-member').nth(row).selectOption(letter.repeat(32));await by('ofi-prepare').nth(row).click();await by('ofi-review').waitFor()}
    const submit=async()=>{await by('ofi-confirm').check();await by('ofi-commit').click()}
    await login()
    await by('ofi-file').setInputFiles({name:'too-large.hdi',mimeType:'application/json',buffer:Buffer.alloc(8*1024*1024+1,'x')})
    await page.getByRole('alert').waitFor();assert(await by('ofi-preview').isDisabled())
    await load()
    assert.equal(await by('ofi-group').count(),3)
    assert(await page.evaluate(()=>window.__receivedRaw instanceof Uint8Array&&window.__receivedRaw.every(v=>v===0)),'sent raw buffer is wiped when the preview returns')
    assert(await by('ofi-prepare').first().isDisabled())
    assert.equal(await by('ofi-member').first().locator('option').count(),3,'No archived profile may be offered')
    await choose(0,'a')
    assert.match(await by('ofi-review').textContent(),/Sample Alex · A/)
    assert.match(await by('ofi-review').textContent(),/60125.00/)
    assert.match(await by('ofi-review').textContent(),/60.125/)
    const technical=by('ofi-technical')
    assert.equal(await technical.getAttribute('open'),null)
    if(width===1440){
     const submitBox=await by('ofi-commit').boundingBox()
     assert(submitBox&&submitBox.y+submitBox.height<=height,'confirmation is in the initial desktop viewport')
     const r=await by('import-record').boundingBox(),p=await by('ofi-review').boundingBox()
     assert(r&&p&&r.width/p.width>.8,'original and projected data fill the review card')
    }
    await technical.locator('summary').press('Enter')
    assert(await technical.getByText('d'.repeat(64),{exact:true}).isVisible())
    assert(await technical.getByText('e'.repeat(64),{exact:true}).isVisible())
    await technical.locator('summary').press('Enter')
    assert.match(await by('ofi-review').textContent(),/d{64}/);assert.match(await by('ofi-review').textContent(),/e{64}/)
    assert(await by('ofi-commit').isDisabled())
    await by('ofi-back-to-groups').click();await by('ofi-group').first().waitFor()
    await page.waitForFunction(()=>window.__ofi.some(([cmd])=>cmd==='cancel_ingest_review'))
    assert.equal(await page.evaluate(()=>window.__ofi.filter(([c])=>c==='ingest_group_commit').length),0)
    await choose(0,'a');await submit();await by('ofi-receipts').waitFor()
    assert(await by('ofi-member').first().isDisabled(),'same slot destination cannot change after an acknowledged batch')
    assert.equal(await by('ofi-member').first().inputValue(),'a'.repeat(32))
    await by('ofi-prepare').first().click();await by('ofi-review').waitFor();await submit()
    await choose(0,'b')
    assert.match(await by('ofi-review').textContent(),/Sample Alex · B/)
    await page.evaluate(()=>window.__lost=true);await submit();await by('ofi-file').waitFor()
    assert.equal(await by('ofi-review').count(),0)
    assert.equal(await page.evaluate(()=>window.__ofi.filter(([c])=>c==='ingest_group_commit').length),3,'no automatic commit retry')
    await load();await choose(2,'b');await submit()
    await by('ofi-receipts').getByText(/existing receipt|已有回执/i).waitFor()
    await choose(0,'a');await page.evaluate(()=>window.__conflict=true);await submit()
    await by('ofi-group').first().waitFor();await page.getByRole('alert').waitFor()
    assert.equal(await by('ofi-receipts').count(),1);assert.equal(await by('ofi-group').count(),3)
    await by('ofi-cancel').click();await by('ofi-file').waitFor()
    await load()
    await page.evaluate(()=>window.__hold=true)
    await by('ofi-member').first().selectOption('a'.repeat(32));await by('ofi-prepare').first().click();await page.waitForFunction(()=>!!window.__release)
    await page.evaluate(()=>{window.dispatchEvent(new Event('hd-session-lock'));window.__release()})
    await by('username').waitFor()
    assert.equal(await by('ofi-review').count(),0)
    assert.equal(await by('offline-family-import').count(),0)
    assert(await page.evaluate(()=>window.__ofi.filter(([c])=>c==='cancel_ingest_package').length>=2))
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true)
    console.log('PASS offline family import',lang,theme)
   }finally{await page.close()}
  }
 }finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
