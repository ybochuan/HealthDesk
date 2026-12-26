// Actual production UI with synthetic Tauri IPC; no native/live vendor data.
const assert=require('node:assert/strict')
const http=require('node:http'),path=require('node:path'),fs=require('node:fs/promises')
const {chromium}=require(process.env.HEALTHDESK_PLAYWRIGHT||path.resolve('.p0/design-tools/playwright/package'))
const {mock}=require('./medical-reference.browser.cjs')
const root=path.resolve(process.env.HEALTHDESK_WEB_DIST||'p1/web/dist')
const server=http.createServer(async(req,res)=>{
 const file=path.resolve(root,'.'+(req.url==='/'?'/index.html':new URL(req.url,'http://local').pathname))
 if(!file.startsWith(root+path.sep))return res.writeHead(404).end()
 try{res.writeHead(200,{'content-type':({'.html':'text/html','.js':'text/javascript','.mjs':'text/javascript','.css':'text/css','.svg':'image/svg+xml'})[path.extname(file)]||'application/octet-stream'}).end(await fs.readFile(file))}
 catch{res.end()}
})
function augment(scale){
 localStorage.setItem('hd.device-preferences.v1',JSON.stringify({v:2,restoreWindow:false,density:'standard',textScale:scale,motion:'system',startPage:'calendar'}))
 const old=window.__TAURI_INTERNALS__.invoke
 const now=new Date()
 const day=[now.getFullYear(),String(now.getMonth()+1).padStart(2,'0'),String(now.getDate()).padStart(2,'0')].join('-')
 window.__TAURI_INTERNALS__.invoke=(cmd,args)=>{
  if(cmd==='oral_calendar'||cmd==='meal_calendar')return Promise.resolve([{date:day,time:'03:00',id:'synthetic-'+cmd,kind:cmd==='oral_calendar'?'brush':'lunch'}])
  if(cmd==='lifestyle')return Promise.resolve({templates:{m:{name:'water',kind:'quantity',unit:'mL',enabled:true}},events:[],entries:{s:{metric:'m',batch:null,reading:{date:day,time:'03:10',value:'100',note:''},voided:false,revisions:[]}}})
  return old(cmd,args)
 }
}
function luminance(rgb){return rgb.match(/\d+/g).slice(0,3).map(x=>Number(x)/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4).reduce((s,v,i)=>s+v*[.2126,.7152,.0722][i],0)}
function contrast(a,b){const x=luminance(a),y=luminance(b);return (Math.max(x,y)+.05)/(Math.min(x,y)+.05)}
const selectors=['.catalog .rows strong','.result-aliases','.reader-note p','.reader-note small']
const failures=[]
function check(label,fn){try{fn();console.log('PASS '+label)}catch(e){failures.push(label+': '+e.message);console.error('FAIL '+label+': '+e.message)}}
;(async()=>{
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 const browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH?{executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,headless:true,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
 try{
  for(const [lang,theme,width,height] of [['en','dark',1280,720],['zh','light',853,480]]){
   let original
   for(const scale of [100,125]){
    const page=await browser.newPage({viewport:{width,height}})
    const origin='http://127.0.0.1:'+server.address().port,external=[]
    await page.route('**/*',r=>{if(new URL(r.request().url()).origin===origin)return r.continue();external.push(r.request().url());return r.abort()})
    await page.addInitScript({content:';('+mock.toString()+')('+JSON.stringify({lang,theme,pdf:''})+');('+augment.toString()+')('+scale+')'})
    await page.goto(origin)
    await page.locator('[data-test=public-medical-reference]').click()
    await page.locator('.result-aliases').first().waitFor()
    const measured=await page.evaluate(s=>s.map(q=>parseFloat(getComputedStyle(document.querySelector(q)).fontSize)),selectors)
    if(scale===100)original=measured
    else check('Q1-02 '+lang+' '+width+'px text scale',()=>selectors.forEach((s,i)=>assert(Math.abs(measured[i]-original[i]*1.25)<.05,s+' '+original[i]+'→'+measured[i])))
    await page.locator('.catalog .rows button').first().click()
    await page.locator('.card-detail .name').waitFor()
    const geometry=()=>page.evaluate(()=>{const list=document.querySelector('.catalog .rows'),detail=document.querySelector('.card-detail'),footer=document.querySelector('.medref footer');return {leftTop:list.getBoundingClientRect().top,leftHeight:list.clientHeight,leftScroll:list.scrollTop,rightTop:detail.getBoundingClientRect().top,rightHeight:detail.clientHeight,rightContent:detail.scrollHeight,rightScroll:detail.scrollTop,footer:footer.getBoundingClientRect().top}})
    const before=await geometry()
    await page.locator('.card-detail').evaluate(e=>e.scrollTop=e.scrollHeight)
    const after=await geometry()
    check('reference independent scroll '+lang+' '+scale,()=>{assert(before.rightHeight>=80);assert(after.rightScroll>0);for(const key of ['leftTop','leftHeight','leftScroll','rightTop','footer'])assert.equal(after[key],before[key],key)})
    await page.locator('[data-test=public-reference-back]').click()
    await page.locator('[data-test=username] input').fill('Demo')
    await page.locator('.gate input[type=password]').first().fill('Synthetic-only-password')
    await page.locator('.gate button[type=submit]').click()
    await page.locator('.person').first().click()
    await page.locator('[data-test=cal-month]').click()
    const day=page.locator('button[aria-current=date]')
    await day.locator('[data-mark=oralHealth]').waitFor()
    const colors=()=>day.locator('b').evaluate(el=>{const s=getComputedStyle(el);return [s.color,s.backgroundColor]})
    for(const state of ['selected','not selected']){
     if(state==='not selected'){await day.press('ArrowRight');await day.evaluate(e=>{if(e.classList.contains('chosen'))throw Error('still selected')})}
     const c=await colors()
     check('Q1-01 '+lang+' '+state+' '+scale,()=>assert(contrast(...c)>=4.5,'today '+c.join(' / ')+' contrast '+contrast(...c).toFixed(2)))
    }
    const markerEvidence=()=>page.evaluate(()=>{
     const names=['meals','oralHealth','lifestyle'],cell=document.querySelector('button[aria-current=date]')
     const signature=el=>{
      const s=getComputedStyle(el)
      if(el.tagName.toLowerCase()==='svg')return {shape:Array.from(el.children).map(n=>n.outerHTML.replace(/\s+(data-v-[\w-]+|key)="[^"]*"/g,'')).join(''),paint:s.stroke}
      return {shape:[s.width,s.height,s.borderRadius,s.borderStyle,s.borderWidth,s.transform,s.clipPath].join('|'),paint:s.backgroundColor}
     }
     return {cell:names.map(n=>signature(cell.querySelector('[data-mark='+n+']'))),legend:names.map(n=>signature(document.querySelector('.cal-key [data-mark='+n+']'))),accessible:cell.getAttribute('aria-label'),labels:names.map(n=>document.querySelector('.cal-key [data-mark='+n+']').parentElement.textContent.trim())}
    })
    for(const forcedColors of ['none','active']){
     await page.emulateMedia({forcedColors})
     const evidence=await markerEvidence()
     check('Q1-03 '+lang+' '+scale+' forced-colors '+forcedColors,()=>{
      assert.equal(new Set(evidence.cell.map(v=>v.shape)).size,3,'three date marks must differ in geometry')
      assert.deepEqual(evidence.cell.map(v=>v.shape),evidence.legend.map(v=>v.shape),'legend must match date marks')
      for(const label of evidence.labels)assert(evidence.accessible.includes(label),'date label missing category '+label)
     })
    }
    check('loopback only',()=>assert.deepEqual(external,[]))
    await page.close()
   }
  }
  assert.equal(failures.length,0,failures.join('\n'))
 }finally{await browser.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);process.exitCode=1})
