const assert=require('node:assert/strict')
const path=require('node:path')
const {pathToFileURL}=require('node:url')
const fs=require('node:fs/promises')
const root=path.resolve(__dirname,'..')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
;(async()=>{
 const {createServer}=await import(pathToFileURL(path.join(root,'node_modules/vite/dist/node/index.js')).href)
 const server=await createServer({root,server:{host:'127.0.0.1',port:0,strictPort:false}})
 await server.listen()
 const base='http://127.0.0.1:'+server.httpServer.address().port
 let browser
 try{
  const executablePath=process.env.HEALTHDESK_CHROMIUM_PATH
  browser=await chromium.launch(executablePath?{headless:true,executablePath,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  for(const [width,height,lang,theme] of [[1440,900,'zh','light'],[1280,720,'en','dark'],[853,480,'en','light'],[720,480,'zh','dark'],[390,760,'en','dark']]){
   const page=await browser.newPage({viewport:{width,height},reducedMotion:'reduce'})
   const errors=[];page.on('pageerror',e=>errors.push(e.message));page.on('request',r=>{if(!r.url().startsWith(base)&&!r.url().startsWith('data:'))errors.push('external request:'+r.url())})
   await page.goto(base+'/tests/fixtures/settings-center.html?lang='+lang+'&theme='+theme)
   await page.locator('[data-test=sc-title]').waitFor({timeout:8000})
   const shell=page.locator('[data-test=settings-center]'),search=page.locator('[data-test=sc-search]')
   assert.equal(await page.locator('[data-test=sc-mobile-category] option').count(),10)
   assert.equal(await page.locator('.sc-nav-title').textContent(),lang==='zh'?'设置中心':'Settings')
   const category=async(id)=>{
    const compact=page.locator('[data-test=sc-mobile-category]')
    if(await compact.isVisible())await compact.selectOption(id)
    else await page.locator('[data-test=sc-nav-'+id+']').click()
    await page.locator('[data-test=sc-section-'+id+']').waitFor()
   }
   for(const id of ['general','appearance','family','privacy','notifications','data','devices','reference','update','about']){
    await category(id)
    if(id==='appearance'){assert.equal(await page.locator('[data-test^=sc-theme-preview-]').count(),3);assert.equal(await page.locator('[data-test^=sc-theme-preview-][data-selected=true]').count(),1)}
    if(id==='update')assert.equal(await page.locator('[data-test=sc-update-status]').getAttribute('data-enabled'),'false')
    assert(await page.locator('.sc-group-head').evaluateAll(rows=>rows.every(e=>e.getBoundingClientRect().height<58)),'oversized group header '+id)
    assert(await shell.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'outer overflow '+id)
    assert(await page.locator('[data-test=sc-content]').evaluate(e=>e.scrollWidth<=e.clientWidth+1),'content overflow '+id)
   }
   await search.fill('OCR')
   await page.locator('[data-test="sc-result-devices.ocrStatus"]').waitFor()
   await page.locator('[data-test="sc-result-devices.ocrStatus"]').click()
   assert(await page.locator('[data-test="sc-row-devices.ocrStatus"]').evaluate(e=>e===document.activeElement))
   await search.fill('not-present-1234')
   await page.locator('[data-test=sc-no-results]').waitFor()
   await search.press('Escape')
   assert.equal(await search.inputValue(),'')
   await search.fill('theme');await search.press('Enter')
   assert(await page.locator('[data-test="sc-row-appearance.theme"]').evaluate(e=>e===document.activeElement))
   await category('update')
   assert.equal(await page.locator('[data-test="sc-row-update.check"]').count(),0)
   await page.locator('[data-test=fixture-capability]').click()
   await category('update')
   assert.equal(await page.locator('[data-test="sc-row-update.check"] button').count(),0,'signed-in update exposed action')
   await category('reference')
   await page.locator('[data-test="sc-action-reference.browse"]').click()
   assert.equal(await page.locator('[data-test=fixture-calls]').textContent(),'reference.browse')
   await search.fill('private')
   await page.locator('[data-test=fixture-epoch]').click()
   assert.equal(await search.inputValue(),'')
   if(width===1440||width===1280){
    await category(width===1440?'appearance':'update')
    const out=process.env.HEALTHDESK_SETTINGS_SCREENSHOTS
    if(out){await fs.mkdir(out,{recursive:true});await shell.screenshot({path:path.join(out,'settings-'+lang+'-'+theme+'.png')})}
   }
   await page.locator('[data-test=fixture-signout]').click()
   await category('notifications')
   assert.equal(await page.locator('[data-test="sc-row-notifications.master"]').count(),0)
   await page.locator('[data-test=sc-back]').click()
   assert(await page.locator('[data-test=fixture-open]').evaluate(e=>e===document.activeElement))
   assert.deepEqual(errors,[])
   await page.close();console.log('PASS settings shell '+[width,height,lang,theme].join(' '))
  }
 }finally{if(browser)await browser.close();await server.close()}
})().catch(e=>{console.error(e);process.exitCode=1})
