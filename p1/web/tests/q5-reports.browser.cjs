// Synthetic IPC only, no installed desktop or health files. Run from repo root after npm run build.
const assert=require('node:assert/strict'),http=require('node:http'),fs=require('node:fs/promises'),path=require('node:path')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://localhost').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{const b=await fs.readFile(file);res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.mjs':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(b)}catch{res.writeHead(404).end()}
})
function mock({pdf,count,name}){
 localStorage.setItem('lang','en');localStorage.setItem('theme','light')
 const a={id:'a',name:'Synthetic A',role:'selfRole',label:'',profileAvailable:true,creationOrigin:'registration',state:'active',revision:1}
 const b={...a,id:'b',name:'Synthetic B',role:'child',creationOrigin:'manual'}
 const members=[a,b],family={token:'menu',username:'Demo',accountId:'fixture',selfMemberId:a.id,members,backups:[],restoreCleanupPending:false}
 let current=a
 const row={metric:'Fixture',value:'70',unit:'bpm',date:'2025-01-01',page:1,rect:[100,100,200,100],range:'',flag:'',context:'',confidence:1}
 const reports=who=>[{id:'same-report',name:'Synthetic '+who.id,pages:1,candidates:Array.from({length:count},(_,i)=>({...row,metric:'Fixture '+i})),decisions:who===b||name==='revise-detached'?[{index:0,row:{...row,metric:who===b?'Fixture B':'Fixture 0'},skip:false}]:[],audit:['fixture'],revisions:[]}]
 const session=()=>({...Object.fromEntries(['medications','encounters','episodes','routines','activities','sleeps','follows','entries','changes'].map(k=>[k,[]])),profile:current.id,token:'reused-token',member:current,reports:reports(current)})
 window.__calls=[]
 window.__TAURI_INTERNALS__={transformCallback:()=>0,invoke:async(cmd,args)=>{
  window.__calls.push(cmd)
  if(cmd==='authenticate'||cmd==='leave')return family
  if(cmd==='enter'){current=members.find(m=>m.id===args.member);return session()}
  if(cmd==='resume_locked')return session()
  if(cmd==='refresh_session')return session()
  if(cmd==='ocr_page')return []
  if(['review','revise','import_pdf'].includes(cmd)){
   const source=session().reports[0]
   await new Promise(resolve=>{window.__releaseReview=resolve})
   window.__reviewFinished=true
   if(cmd==='revise')return {...source,revisions:[{change:args.change,at:'2026-12-01T00:00:00Z'}]}
   if(cmd==='import_pdf')return {...source,id:'added-report',name:'Synthetic uploaded',candidates:args.candidates,decisions:[]}
   return {...source,decisions:[...(source.decisions??[]),args.decision],audit:[...source.audit,'committed']}
  }
  return ({
   original_pdf:Uint8Array.from(atob(pdf),c=>c.charCodeAt(0)).buffer,
   preview_enabled:false,pending_alerts:[],dose_labels:{},reminder_agenda:[],
   read_alerts:{version:1,enabled:false,desktop:false,locked:true,inAppOnly:false,follow:false,medication:false,routine:false,routineMode:'both',clock:'09:00',rules:[],marks:{}}
  })[cmd]
 }}
}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 let failed=0
 try{
  const pdf=(await fs.readFile('p0/fixtures/sample.pdf')).toString('base64')
  for(const [name,count] of [['same-session',1],['return-while-pending',1],['revise-detached',1],['import-detached',1],['lock-aba',1],['member-switch',1],['member-aba',1],['capacity-full',500],['capacity-open',499],['capacity-last',499]]){
   const p=await browser.newPage({viewport:{width:1440,height:900}})
   try{
    const url='http://127.0.0.1:'+server.address().port
    await p.route('**/*',r=>new URL(r.request().url()).origin===url?r.continue():r.abort())
    await p.addInitScript(mock,{pdf,count,name})
    await p.goto(url)
    await p.locator('.gate input').first().fill('Demo')
    await p.locator('.gate input[type=password]').first().fill('Demo-only-password')
    await p.locator('.gate button[type=submit]').click()
    await p.locator('.person').first().click()
    const nav=dest=>p.locator('nav [data-test='+dest+']').click()
    await nav('reports')
    if(name==='import-detached'){
     await p.locator('input[type=file]').setInputFiles('p0/fixtures/sample.pdf')
     await p.locator('[data-test=owner]').click()
     await p.locator('[data-test=import]').click()
     await p.waitForFunction(()=>typeof window.__releaseReview==='function')
     await nav('overview')
     await p.evaluate(()=>window.__releaseReview())
     await p.waitForFunction(()=>window.__reviewFinished===true)
     await nav('reports')
     await p.getByText('Synthetic uploaded',{exact:true}).waitFor()
     assert.equal(await p.locator('.report-file').count(),2)
     console.log('PASS',name);continue
    }
    await p.locator('.report-file').click()
    if(name==='revise-detached'){
     await p.locator('[data-test=voidResult]').click()
     await p.locator('[data-test=reason] input').fill('Synthetic correction')
     await p.locator('[data-test=commit-change]').click()
     await p.waitForFunction(()=>typeof window.__releaseReview==='function')
     await nav('overview')
     await p.evaluate(()=>window.__releaseReview())
     await p.waitForFunction(()=>window.__reviewFinished===true)
     await nav('reports');await p.locator('.report-file').click()
     assert.equal(await p.locator('[data-review-index="0"]').getAttribute('data-state'),'voided')
     console.log('PASS',name);continue
    }
    const submit=p.locator('[data-test=confirm]')
    await submit.waitFor({state:'visible'})
    await p.waitForFunction(()=>!document.querySelector('[data-test=confirm]')?.disabled)
    if(name.startsWith('capacity')){
     const mark=p.locator('button[aria-pressed]').filter({hasText:'Mark'})
     assert.equal(await mark.count(),1)
     assert.equal(await mark.isEnabled(),name!=='capacity-full','manual append must respect the 500 row cap')
     if(name==='capacity-full'){
      await p.getByText('This report has reached the 500-row limit. Existing results can still be reviewed or revised.').waitFor()
      await submit.click()
      await p.waitForFunction(()=>typeof window.__releaseReview==='function')
      await p.evaluate(()=>window.__releaseReview())
      await p.locator('[data-review-index="0"].done').waitFor()
      assert.equal(await mark.isEnabled(),false)
     }
     if(name==='capacity-last'){
      await mark.press('Enter');await p.keyboard.press('Enter')
      await p.keyboard.press('ArrowRight');await p.keyboard.press('ArrowDown');await p.keyboard.press('Enter')
      await p.locator('[data-test=metric-field] input').fill('Last synthetic row')
      await p.locator('[data-test=value-field] input').fill('42')
      await p.locator('[data-test=unit-field] input').fill('bpm')
      await p.locator('.pdf-form .t-date-picker input').click()
      await p.locator('.t-date-picker__cell:not(.t-date-picker__cell--additional)').filter({hasText:new RegExp('^'+new Date().getDate()+'$')}).first().click()
      await submit.click()
      await p.waitForFunction(()=>typeof window.__releaseReview==='function')
      await p.evaluate(()=>window.__releaseReview())
      await p.locator('[data-review-index="499"].done').waitFor()
      assert.equal(await p.locator('.review-row').count(),500)
      assert.equal(await mark.isEnabled(),false)
     }
    }else{
     await submit.click()
     await p.waitForFunction(()=>typeof window.__releaseReview==='function')
     await nav('overview')
     if(name==='lock-aba'){
      await p.evaluate(()=>window.dispatchEvent(new CustomEvent('hd-session-lock',{detail:{nativeLocked:true}})))
      await p.locator('.gate input[type=password]').fill('Demo-only-password')
      await p.locator('.gate button[type=submit]').click()
     }
     if(name.startsWith('member-')){
      for(const index of name==='member-aba'?[1,0]:[1]){
       await p.locator('[data-test=family]').click()
       await p.locator('.person').nth(index).click()
       await p.locator('nav [data-test=overview]').waitFor()
      }
     }
     await p.locator('nav [data-test=overview]').waitFor()
     if(name==='return-while-pending'){
      await nav('reports')
      assert.equal(await p.locator('.report-file').count(),0,'must not reopen a stale editable report while the write is pending')
     }
     await p.evaluate(()=>window.__releaseReview())
     await p.waitForFunction(()=>window.__reviewFinished===true)
     if(name!=='return-while-pending')await nav('reports')
     await p.locator('.report-file').click()
     await p.locator('[data-review-index="0"]').waitFor()
     assert.equal(await p.locator('[data-review-index="0"]').getAttribute('data-state'),['same-session','return-while-pending','member-switch'].includes(name)?'labDone':'labPending',name+' received the wrong member/generation report')
     if(name==='member-switch')assert.match(await p.locator('[data-review-index="0"]').textContent(),/Fixture B/)
    }
    console.log('PASS',name)
   }catch(e){failed++;console.error('FAIL',name,e.message)}finally{await p.close()}
  }
 }finally{await browser.close();server.close()}
 if(failed)process.exitCode=1
})().catch(e=>{console.error(e);server.close();process.exitCode=1})
