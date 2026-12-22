// Run from repo root after the frontend build. Synthetic IPC only.
const assert=require('node:assert/strict')
const http=require('node:http')
const fs=require('node:fs/promises')
const path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT || path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST || 'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.mjs':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(await fs.readFile(file))}catch{res.end()}
})
function mock({lang,theme,pdf}){
 localStorage.setItem('lang',lang);localStorage.setItem('theme',theme)
 const member={id:'demo',name:'Synthetic member',role:'selfRole',label:'',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const session=Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes','reports'].map(key=>[key,[]]))
 session.profile='demo';session.token='demo';session.member=member
 const row={metric:'HbA1c',value:'5.1',unit:'%',date:'2025-01-01',page:1,rect:[1,1,2,2],range:'4.0–6.0',flag:'',context:'',confidence:1}
 session.reports=[{id:'demo-source',name:'Synthetic test report',pages:1,candidates:[row],decisions:[{index:0,row,skip:false}],audit:[],revisions:[]}]
 const source={id:'source-a',titleZh:'合成测试文献',titleEn:'Synthetic source',publisher:'Synthetic test',version:'demo',url:'https://example.com/reference',locator:'Fixture'}
 const measure={id:'hba1c',category:'glycemia',nameZh:'糖化血红蛋白',nameEn:'Haemoglobin A1c',aliases:['HbA1c'],unit:'%',summaryZh:'合成测试说明',summaryEn:'Synthetic comparison demo',sections:[{titleZh:'测试条件',titleEn:'Demo conditions',bodyZh:'不得用于医学判断。',bodyEn:'Not intended for clinical decisions.'}],sources:[source],rules:[]}
 window.__referenceCalls=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async (cmd,args)=>{
  window.__referenceCalls.push({cmd,args})
  return ({
   authenticate:{token:'demo',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},
   enter:session,original_pdf:Uint8Array.from(atob(pdf),c=>c.charCodeAt(0)).buffer,preview_enabled:false,read_alerts:{version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}},
   dose_labels:{},pending_alerts:[],reminder_agenda:[],
   medical_reference_info:{schemaVersion:1,version:1,indicatorCount:1,sourceCount:1,categories:['glycemia']},
   medical_reference_search:{items:[measure],total:1},medical_reference_detail:measure,
   medical_update_status:{configured:false,activeVersion:1,rollbackVersion:null,revoked:false},
  })[cmd]
 }}
}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 const executablePath=process.env.HEALTHDESK_CHROMIUM_PATH
 const browser=await chromium.launch(executablePath?{headless:true,executablePath,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 try{
  const pdf=(await fs.readFile('p0/fixtures/sample.pdf')).toString('base64')
  for(const [width,height,lang,theme,reducedMotion] of [[1440,900,'zh','light','no-preference'],[853,480,'en','dark','reduce'],[853,480,'zh','dark','no-preference'],[1440,900,'en','light','reduce']]){
   const page=await browser.newPage({viewport:{width,height},reducedMotion})
   const foreign=[]
   const url='http://127.0.0.1:'+server.address().port
   await page.route('**/*',r=>{if(new URL(r.request().url()).origin===url)return r.continue();foreign.push(r.request().url());return r.abort()})
   await page.addInitScript(mock,{lang,theme,pdf})
   await page.goto(url)
   const opener=page.locator('[data-test=public-medical-reference]')
   await opener.press('Enter')
   const dlg=page.getByRole('dialog').last()
   await dlg.waitFor()
   const result=dlg.getByRole('button').filter({hasText:lang==='zh'?'糖化血红蛋白':'Haemoglobin A1c'})
   await result.first().click()
   await dlg.getByText(lang==='zh'?'测试条件':'Demo conditions',{exact:true}).waitFor()
   assert(await dlg.evaluate(el=>el.scrollWidth<=el.clientWidth+3),'dialog overflow')
   await page.keyboard.press('Escape')
   await dlg.waitFor({state:'hidden'})
   await page.waitForFunction(()=>document.activeElement?.getAttribute('data-test')==='public-medical-reference')
   assert((await page.evaluate(()=>window.__referenceCalls)).every(x=>!/(original_pdf|medical_update_check|medical_update_install)/.test(x.cmd)))
   await page.locator('[data-test=username] input').fill('Demo')
   await page.locator('.gate input[type=password]').first().fill('Demo-only-password')
   await page.locator('.gate button[type=submit]').click()
   await page.locator('.person').first().click()
   const compare=page.locator('[data-test=lab-reference]')
   await compare.press('Enter')
   await dlg.waitFor()
   await dlg.getByText('4.0–6.0',{exact:true}).waitFor()
   await dlg.getByRole('button',{name:lang==='zh'?'与本次报告的区间对照':'Compare with this report interval'}).click()
   await dlg.getByText(lang==='zh'?'在所选区间内':'Within the selected interval',{exact:true}).waitFor()
   await page.keyboard.press('Escape')
   await dlg.waitFor({state:'hidden'})
   await page.waitForFunction(()=>document.activeElement?.getAttribute('data-test')==='lab-reference')
   await compare.press('Enter')
   await dlg.getByRole('button',{name:lang==='zh'?'查看原报告':'View original report'}).click()
   await dlg.waitFor({state:'hidden'})
   const review=page.locator('[data-test=check-tab]')
   if(width<=959)await review.click()
   await page.locator('[data-test=report-reference]').click()
   await dlg.getByText('Synthetic test report · PDF · P1',{exact:true}).waitFor({timeout:3000})
   const originalCount=await page.evaluate(()=>window.__referenceCalls.filter(x=>x.cmd==='original_pdf').length)
   await dlg.getByRole('button',{name:lang==='zh'?'查看原报告':'View original report'}).click()
   await dlg.waitFor({state:'hidden'})
   await page.waitForFunction(()=>document.activeElement?.classList.contains('pdf-source'))
   await page.locator('.pdf-source .anchor').waitFor({timeout:6000})
   assert.equal(await page.evaluate(()=>window.__referenceCalls.filter(x=>x.cmd==='original_pdf').length),originalCount)
   assert.deepEqual(foreign,[])
   console.log('OK',width,height,lang,theme,reducedMotion)
   await page.close()
  }
 }finally{await browser.close();server.close()}
})().catch(err=>{console.error(err);server.close();process.exitCode=1})
