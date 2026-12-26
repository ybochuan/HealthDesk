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
 const measure={id:'hba1c',category:'glycemia',nameZh:'糖化血红蛋白',nameEn:'Haemoglobin A1c',aliases:['HbA1c'],unit:'%',summaryZh:'合成测试说明',summaryEn:'Synthetic comparison demo',sections:[{titleZh:'测试条件',titleEn:'Demo conditions',bodyZh:'不得用于医学判断。',bodyEn:'Not intended for clinical decisions.'},...Array.from({length:12},(_,i)=>({titleZh:'合成章节 '+i,titleEn:'Synthetic section '+i,bodyZh:'仅用于验证目录与详情独立滚动。'.repeat(12),bodyEn:'Synthetic text for scroll verification. '.repeat(12)}))],sources:[source],rules:[]}
 const library=[measure,...Array.from({length:102},(_,i)=>({...measure,id:'synthetic-'+i,nameZh:'合成条目 '+i,nameEn:'Synthetic item '+i,aliases:['Fixture '+i],sections:[],sources:[],rules:[]}))]
 window.__referenceCalls=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async (cmd,args)=>{
  window.__referenceCalls.push({cmd,args})
  if(cmd==='medical_reference_search'){if(!args.query&&args.offset>0&&window.__failAppend){window.__failAppend=false;throw {code:'reference.notFound',traceId:'0'.repeat(32)}} if(!args.query&&args.offset>0&&window.__holdAppend)await new Promise(r=>{window.__releaseAppend=r});const filtered=args.query?library.filter(row=>[row.nameZh,row.nameEn,...row.aliases].some(v=>v.toLowerCase().includes(args.query.toLowerCase()))):library;return {items:filtered.slice(args.offset,args.offset+args.limit),total:filtered.length}}
  if(cmd==='medical_reference_detail')return library.find(row=>row.id===args.id)
  return ({
   authenticate:{token:'demo',username:'Demo',accountId:'demo-household',selfMemberId:member.id,members:[member],backups:[],restoreCleanupPending:false},
   enter:session,original_pdf:Uint8Array.from(atob(pdf),c=>c.charCodeAt(0)).buffer,preview_enabled:false,read_alerts:{version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}},
   dose_labels:{},pending_alerts:[],reminder_agenda:[],
   medical_reference_info:{schemaVersion:1,version:1,indicatorCount:library.length,sourceCount:1,categories:['glycemia']},
   medical_update_status:{configured:false,activeVersion:1,rollbackVersion:null,revoked:false},
  })[cmd]
 }}
}
module.exports={mock}
if(require.main===module)(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 const executablePath=process.env.HEALTHDESK_CHROMIUM_PATH
 const browser=await chromium.launch(executablePath?{headless:true,executablePath,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 try{
  const pdf=(await fs.readFile('p0/fixtures/sample.pdf')).toString('base64')
  for(const [width,height,lang,theme,reducedMotion] of [[1280,810,'zh','light','no-preference'],[1440,900,'zh','light','no-preference'],[1280,720,'en','dark','reduce'],[853,480,'en','dark','reduce'],[853,480,'zh','dark','no-preference'],[1440,900,'en','light','reduce']]){
   const page=await browser.newPage({viewport:{width,height},reducedMotion})
   const foreign=[]
   const url='http://127.0.0.1:'+server.address().port
   await page.route('**/*',r=>{if(new URL(r.request().url()).origin===url)return r.continue();foreign.push(r.request().url());return r.abort()})
   await page.addInitScript(mock,{lang,theme,pdf})
   await page.goto(url)
   assert.equal(await page.getByText(lang==='zh'?'账号仅在这台电脑上使用，数据保存在本机。':'Use this account on this computer. Your data stays local.',{exact:true}).count(),0,'obsolete login hint remained')
   await page.locator('.gate .segment button').nth(1).click()
   await page.getByText(lang==='zh'?'密码至少 10 个字符，请妥善保存。注册后可添加家庭成员。':'Use at least 10 characters. Keep your password safe. Add family members after registration.',{exact:true}).waitFor()
   await page.locator('.gate .segment button').first().click()
   const opener=page.locator('[data-test=public-medical-reference]')
   await opener.press('Enter')
   let dlg=page.locator('[data-test=public-reader]')
   await dlg.waitFor()
   assert.equal(await page.getByRole('dialog').count(),0)
   assert.equal(await page.locator('.gate, [data-test=reference-reading], [data-test=workspace-settings], [data-test=program-update-open]').count(),0)
   const result=dlg.getByRole('button').filter({hasText:lang==='zh'?'糖化血红蛋白':'Haemoglobin A1c'})
   await dlg.locator('.rows .result-alternate').first().waitFor()
   await dlg.locator('.rows .result-aliases').first().waitFor()
   await result.first().click()
   await dlg.getByText(lang==='zh'?'测试条件':'Demo conditions',{exact:true}).waitFor()
   assert.equal(await dlg.locator('.pager').count(),0,'reader must not page the directory')
   if(width>=1280){
    const geometry=()=>dlg.evaluate(el=>{
      const left=el.querySelector('.catalog'),list=el.querySelector('.rows'),right=el.querySelector('.card-detail'),body=el,search=el.querySelector('.filters'),footer=el.querySelector('.medref footer'),dialog=el.getBoundingClientRect()
      return {leftTop:left.getBoundingClientRect().top,leftHeight:left.clientHeight,listScroll:list.scrollTop,footerTop:footer.getBoundingClientRect().top,footerBottom:footer.getBoundingClientRect().bottom,footerHeight:footer.clientHeight,dlgBottom:dialog.bottom,searchTop:search.getBoundingClientRect().top,bodyScroll:body.scrollTop,detailScroll:right.scrollTop,detailHeight:right.clientHeight,detailContent:right.scrollHeight}
    })
    const before=await geometry()
    assert(before.detailHeight>=height*.64,'reading pane should use at least 64% of a tall screen: '+JSON.stringify(before))
    assert(before.dlgBottom-before.footerBottom<35&&before.footerHeight<=48,'unnecessarily tall or detached footnote')
    assert(before.dlgBottom>=height-28,'reader should extend close to bottom of viewport')
    assert(await dlg.evaluate(el=>el.scrollHeight<=el.clientHeight+2),'desktop lookup should fit the outer dialog with its guidance footer')
    assert(before.detailContent>before.detailHeight,'long detail does not have an independent scroll area')
    await dlg.locator('.card-detail').evaluate(el=>{el.scrollTop=el.scrollHeight})
    const after=await geometry()
    assert(after.detailScroll>0,'detail did not scroll')
    for(const key of ['leftTop','leftHeight','listScroll','footerTop','searchTop','bodyScroll'])assert.equal(after[key],before[key],key+' moved with the detail')
    await page.evaluate(()=>window.__failAppend=true)
    await dlg.locator('.rows').evaluate(el=>{el.scrollTop=el.scrollHeight})
    await dlg.locator('.catalog').getByRole('button',{name:lang==='zh'?'重试':'Retry'}).click()
    await page.waitForFunction(()=>window.__referenceCalls.filter(c=>c.cmd==='medical_reference_search'&&c.args.offset>0).length>=2)
    const afterLeft=await geometry()
    assert(afterLeft.listScroll>0,'directory did not scroll')
    for(const key of ['detailScroll','footerTop','searchTop','bodyScroll'])assert.equal(afterLeft[key],after[key],key+' moved with the directory')
    // There is no pagination UI: scrolling and keyboard focus expose the complete result set.
    for(let step=0;step<6&&await dlg.locator('.rows li').count()<103;step++){
     const count=await dlg.locator('.rows li').count()
     await dlg.locator('.rows button').last().focus()
     await page.waitForFunction(n=>document.querySelectorAll('.medref .rows li').length>n,count)
    }
    assert.equal(await dlg.locator('.rows li').count(),103)
    const names=await dlg.locator('.rows strong').allTextContents()
    assert.equal(new Set(names).size,103,'appended rows duplicated')
    const search=dlg.getByRole('searchbox')
    await search.fill('Fixture 99');await dlg.locator('.rows strong').filter({hasText:'99'}).waitFor()
    assert.equal(await dlg.locator('.rows li').count(),1)
    assert.equal(await dlg.locator('.rows').evaluate(el=>el.scrollTop),0)
    await dlg.getByRole('button',{name:lang==='zh'?'清除筛选':'Clear filters'}).click()
    await result.first().waitFor()
    // An in-flight append for the cleared filter must never leak into a later search.
    await page.evaluate(()=>window.__holdAppend=true)
    await dlg.locator('.rows').evaluate(el=>el.scrollTop=el.scrollHeight)
    await page.waitForFunction(()=>typeof window.__releaseAppend==='function')
    await search.fill('Fixture 99');await dlg.locator('.rows strong').filter({hasText:'99'}).waitFor()
    await page.evaluate(()=>{window.__holdAppend=false;window.__releaseAppend()});await page.waitForTimeout(80)
    assert.equal(await dlg.locator('.rows li').count(),1)
    await dlg.getByRole('button',{name:lang==='zh'?'清除筛选':'Clear filters'}).click()
    await result.first().click()
    await dlg.getByText(lang==='zh'?'测试条件':'Demo conditions',{exact:true}).waitFor()
    assert.equal(await dlg.locator('.card-detail').evaluate(el=>el.scrollTop),0,'new detail did not reset scroll')
   }
   assert(await dlg.evaluate(el=>el.scrollWidth<=el.clientWidth+3),'dialog overflow')
   if(process.env.HD_READER_SCREENSHOT&&width===1280&&lang==='zh')await page.screenshot({path:process.env.HD_READER_SCREENSHOT,animations:'disabled'})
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
   dlg=page.getByRole('dialog').last();await dlg.waitFor()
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
