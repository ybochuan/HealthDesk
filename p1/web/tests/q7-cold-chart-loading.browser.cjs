// Production bundle, synthetic IPC only. Verify chart chunks stay off public/auth
// routes and still mount with actual SVG renderers after entering a member.
const assert=require('node:assert/strict'),http=require('node:http')
const fs=require('node:fs/promises'),path=require('node:path')
const {mock}=require('./medical-reference.browser.cjs')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://local').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.mjs':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(await fs.readFile(file))}
 catch{res.end()}
})
function withReading(){
 const original=window.__TAURI_INTERNALS__.invoke
 const day=new Date(),date=[day.getFullYear(),String(day.getMonth()+1).padStart(2,'0'),String(day.getDate()).padStart(2,'0')].join('-')
 window.__TAURI_INTERNALS__.invoke=async(cmd,args)=>{
  const value=await original(cmd,args)
  if(cmd==='enter')return {...value,entries:[{id:'synthetic-weight',kind:'weight',date,time:'07:30',values:['60'],offset:-day.getTimezoneOffset(),zone:'UTC',context:'',note:''}]}
  return value
 }
}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 try{
  const names=await fs.readdir(path.join(root,'assets'))
  const charts=names.filter(n=>/^(Trend|LabTrends)-.+\.js$/.test(n)).sort()
  const failures=[]
  for(const [lang,theme] of [['en','dark'],['zh','light']]){
   const page=await browser.newPage({viewport:{width:1280,height:810},timezoneId:'UTC',reducedMotion:'reduce'})
   const origin='http://127.0.0.1:'+server.address().port,external=[],requests=new Set(),errors=[]
   await page.route('**/*',r=>{if(new URL(r.request().url()).origin===origin)return r.continue();external.push(r.request().url());return r.abort()})
   page.on('response',r=>{const url=new URL(r.url());if(url.origin===origin&&r.ok()&&/\.(?:m?js|css)$/.test(url.pathname))requests.add(url.pathname)})
   page.on('pageerror',e=>errors.push(e.message))
   await page.addInitScript({content:';('+mock.toString()+')('+JSON.stringify({lang,theme,pdf:''})+');('+withReading.toString()+')()'})
   async function evidence(){
    const files=[...requests].sort();let javascriptBytes=0,cssBytes=0
    for(const name of files){const n=(await fs.stat(path.join(root,name))).size;if(name.endsWith('.css'))cssBytes+=n;else javascriptBytes+=n}
    return {javascriptBytes,cssBytes,files}
   }
   await page.goto(origin);await page.locator('[data-test=public-medical-reference]').waitFor()
   const gate=await evidence()
   await page.locator('[data-test=public-medical-reference]').click()
   await page.locator('.catalog .rows button').first().waitFor()
   await page.locator('.catalog .rows button').first().click()
   await page.locator('.card-detail .name').waitFor()
   const lookup=await evidence()
   assert((await page.evaluate(()=>window.__referenceCalls)).every(x=>!['authenticate','enter','original_pdf','medical_update_check','medical_update_install'].includes(x.cmd)))
   await page.locator('[data-test=public-reference-back]').click()
   await page.locator('[data-test=username] input').fill('Demo')
   await page.locator('.gate input[type=password]').first().fill('Synthetic-only-password')
   await page.locator('.gate button[type=submit]').click()
   await page.locator('.person').first().click()
   await page.locator('#plot .hd-chart-host svg').waitFor()
   await page.locator('.labs .hd-chart-host svg').waitFor()
   const overview=await evidence()
   // Keep the exposed report comparison action, keyboard focus and exact report range.
   const compare=page.locator('[data-test=lab-reference]')
   await compare.press('Enter')
   const dialog=page.getByRole('dialog').last()
   await dialog.getByText('4.0–6.0',{exact:true}).waitFor()
   await page.keyboard.press('Escape')
   await dialog.waitFor({state:'hidden'})
   await page.waitForFunction(()=>document.activeElement?.getAttribute('data-test')==='lab-reference')
   assert.deepEqual(external,[]);assert.deepEqual(errors,[])
   console.log(JSON.stringify({lang,theme,chartChunks:charts,gate,lookup,overview}))
   try{
    assert.equal(charts.length,2,'Trend and LabTrends must have independent lazy-loading boundaries')
    for(const name of charts){
     const url='/assets/'+name
     assert(!gate.files.includes(url)&&!lookup.files.includes(url),'signed-out path fetched chart '+name)
     assert(overview.files.includes(url),'authenticated overview did not load chart '+name)
    }
   }catch(e){failures.push(lang+': '+e.message)}
   await page.close()
  }
  assert.equal(failures.length,0,failures.join('\n'))
  // Hold both lazy chart modules until the member has been locked. A late
  // module resolution must not recreate the old member's charts or workbench.
  const page=await browser.newPage({viewport:{width:1280,height:810},timezoneId:'UTC'})
  const origin='http://127.0.0.1:'+server.address().port,external=[],started=new Set()
  let release,ready
  const blocked=new Promise(r=>release=r),both=new Promise(r=>ready=r)
  try{
   await page.route('**/*',async r=>{
    const url=new URL(r.request().url())
    if(url.origin!==origin){external.push(r.request().url());return r.abort()}
    if(charts.includes(path.basename(url.pathname))){started.add(path.basename(url.pathname));if(started.size===charts.length)ready();await blocked}
    return r.continue()
   })
   await page.addInitScript({content:';('+mock.toString()+')('+JSON.stringify({lang:'en',theme:'light',pdf:''})+');('+withReading.toString()+')()'})
   await page.goto(origin)
   await page.locator('[data-test=username] input').fill('Demo')
   await page.locator('.gate input[type=password]').first().fill('Demo-only-password')
   await page.locator('.gate button[type=submit]').click()
   await page.locator('.person').first().click()
   let timer
   try{await Promise.race([both,new Promise((_,reject)=>timer=setTimeout(()=>reject(new Error('Both chart chunks should be pending after member entry')),10000))])}finally{clearTimeout(timer)}
   assert.equal(await page.locator('.hd-chart-host').count(),0,'held components unexpectedly rendered')
   await page.locator('[data-test=workspace-lock]').click()
   await page.locator('[data-test=locked-password]').waitFor()
   release()
   await page.waitForLoadState('networkidle')
   await page.evaluate(()=>new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))))
   assert.equal(await page.locator('#app,.hd-chart-host,.lab-detail').count(),0,'late load republished the locked member view')
   assert(await page.locator('[data-test=locked-password]').isVisible())
   assert.deepEqual(external,[])
   console.log('PASS delayed chart loading cannot republish a locked member')
  }finally{release();await page.close()}
 }finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);process.exitCode=1})
