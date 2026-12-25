const assert=require('node:assert/strict')
const http=require('node:http')
const fs=require('node:fs/promises')
const path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const body=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(body)}catch{res.writeHead(404).end()}
})
function mock(){
 localStorage.setItem('lang','en');localStorage.setItem('theme','dark')
 const source={id:'source',titleZh:'合成资料',titleEn:'Synthetic source',publisher:'Fixture',version:'1',url:'https://example.com/reference',locator:'Fixture'}
 const items=Array.from({length:23},(_,i)=>({id:'sample-'+i,category:'glycemia',nameZh:'合成指标 '+i,nameEn:'Synthetic measure '+i,aliases:[],unit:'%',summaryZh:'合成摘要',summaryEn:'Synthetic description'}))
 const rule={id:'info',indicatorId:'sample-0',status:'informational',kind:'threshold',unit:'%',upper:{value:'5',inclusive:false},requiredContext:{region:'CN'},labelZh:'仅供查阅',labelEn:'For reading',noteZh:'合成说明',noteEn:'Synthetic rule',sourceId:'source',locator:'Fixture'}
 window.__updateMode='offline'
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,args)=>{
  if(cmd==='medical_reference_search'){
   await new Promise(r=>setTimeout(r,100))
   const filtered=items.filter(i=>i.nameEn.toLowerCase().includes(args.query.toLowerCase()))
   return {items:filtered.slice(args.offset,args.offset+args.limit),total:filtered.length}
  }
  if(cmd==='medical_reference_detail'){
   if(window.__delayDetail)await new Promise(r=>setTimeout(r,180))
    if(window.__failDetail)throw {code:'reference.notFound',traceId:'0'.repeat(32)}
   const row=items.find(v=>v.id===args.id)
   return {...row,rules:[rule],sources:[source],sections:[]}
  }
  if(cmd==='medical_update_check'){
   if(window.__updateMode==='slow-install')return {version:3,available:true,summaryZh:'合成版本说明',summaryEn:'Synthetic signed summary'}
    throw {code:'reference.updateNetwork',traceId:'0'.repeat(32)}
  }
  if(cmd==='medical_update_install'){
   window.__revoked=true
   await new Promise(r=>setTimeout(r,1800))
   window.__installDone=true
    throw {code:'reference.updateNetwork',traceId:'0'.repeat(32)}
  }
  if(cmd==='medical_update_status')return {configured:true,activeVersion:2,rollbackVersion:1,revoked:!!window.__revoked}
  if(cmd==='medical_reference_info')return {schemaVersion:1,version:2,indicatorCount:23,sourceCount:1,categories:['glycemia']}
 }}
}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 const executablePath=process.env.HEALTHDESK_CHROMIUM_PATH
 const browser=await chromium.launch(executablePath?{headless:true,executablePath,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 try{
  const page=await browser.newPage({viewport:{width:580,height:400},reducedMotion:'reduce'})
  page.setDefaultTimeout(4500)
  await page.addInitScript(mock)
  await page.goto('http://127.0.0.1:'+server.address().port)
  await page.locator('[data-test=public-medical-reference]').press('Enter')
  const dlg=page.locator('[data-test=public-reader]');await dlg.waitFor()
  const focused=control=>control.evaluate(e=>e===document.activeElement)
  const last=dlg.locator('.rows button').filter({hasText:'Synthetic measure 22'})
  await last.waitFor();await last.focus();assert(await focused(last),'Catalog tail is not keyboard-reachable')
  assert.equal(await dlg.locator('.pager').count(),0)
  const search=dlg.getByRole('searchbox')
  await search.fill('measure 0');await dlg.getByText('1 results',{exact:true}).waitFor()
  await dlg.getByRole('button',{name:'Clear filters'}).press('Enter');await last.waitFor()
  assert(await focused(search),'Clear filters did not return to search')
  await search.fill('measure 0')
  const result=dlg.locator('.rows button').first()
  await result.press('Enter')
  const name=dlg.locator('.card-detail .name');await name.waitFor()
  assert(await focused(name),'Compact result did not focus the detail heading')
  assert(await name.evaluate(el=>{const r=el.getBoundingClientRect(),v=el.closest('[data-test=public-reader]').getBoundingClientRect();return r.top>=v.top&&r.bottom<=v.bottom}),'Selected detail heading not visible in compact layout')
  await dlg.getByRole('button',{name:'Back to results'}).press('Enter')
  assert(await focused(result),'Back to results did not restore selected row')
  await result.press('Enter');await name.waitFor()
  const save=dlg.getByRole('button',{name:'Save for this session'});await save.press('Enter')
  await dlg.getByRole('button',{name:'Remove session favorite'}).waitFor()
  const summary=dlg.locator('.med-update summary')
  await summary.focus();await page.keyboard.press('Shift+Tab');assert(await dlg.evaluate(el=>el.contains(document.activeElement)))
  await summary.press('Enter')
  const rollback=dlg.getByRole('button',{name:'Revert to local v1'});await rollback.press('Enter')
  const confirm=dlg.getByRole('button',{name:'Confirm rollback'})
  await page.waitForFunction(()=>document.activeElement?.textContent?.trim()==='Confirm rollback')
  assert(await focused(confirm),'Rollback did not focus its confirmation')
  await dlg.getByRole('button',{name:'Cancel',exact:true}).press('Enter')
  assert(await focused(rollback),'Cancel did not restore the rollback trigger')
  const check=dlg.getByRole('button',{name:'Check online for updates'})
  await check.press('Enter')
  await dlg.getByText('The reference library update could not reach the network. Check your connection and try again.').waitFor()
  assert(await name.isVisible(),'Ordinary update failure erased the verified card')
  assert(await dlg.locator('.saved').isVisible(),'Ordinary update failure erased same-window favorites')
  await page.evaluate(()=>{window.__updateMode='slow-install'})
  await check.press('Enter')
  await dlg.getByRole('button',{name:'Download and install v3'}).press('Enter')
  await dlg.getByText('This version was withdrawn. Check for updates before using its content.',{exact:true}).last().waitFor()
  assert.equal(await page.evaluate(()=>!!window.__installDone),false,'Withdrawal was not shown until after download')
  assert.equal(await name.count(),0,'Known revoked card is still visible')
  assert.equal(await dlg.locator('.saved').count(),0,'Known revoked favorites are still visible')
  // The last focusable element while other results are blocked is a control
  // in the expanded update panel. Neither direction can reach the login form.
  await summary.press('Enter')
  await summary.focus()
  for(const key of ['Tab','Shift+Tab'])for(let i=0;i<5;i++){
   await page.keyboard.press(key)
   assert.equal(await page.locator('.gate :focus, [data-test=reference-reading], [data-test=workspace-settings]').count(),0,'public Tab navigation exposed a non-public control')
  }
  await dlg.locator('[data-test=public-reference-back]').press('Enter')
   await page.waitForFunction(()=>document.activeElement?.dataset.test==='public-medical-reference')
  console.log('medical reference focus, compact navigation and verified update states passed')
 }finally{await browser.close();server.close()}
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
