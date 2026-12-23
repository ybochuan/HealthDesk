/* Exercise actual Vue components without any native privileges or personal data.
   Run from the repository root, with the same Playwright/Chromium as our other browser tests. */
const assert = require('node:assert/strict')
const path = require('node:path')
const http = require('node:http')
const {chromium} = require(process.env.HEALTHDESK_PLAYWRIGHT || path.resolve('.p0/design-tools/playwright/package'))
const root = path.resolve(__dirname, '..')
const entry = 'virtual:window-chrome-fixture'
const source = `
import '/src/base.css'
import '/src/app.css'
import '/src/v2.css'
import {createApp,h,reactive} from 'vue'
import {createI18n} from 'vue-i18n'
import AuthWindowBar from '/src/AuthWindowBar.vue'
import WindowChrome from '/src/WindowChrome.vue'
import WindowResizeHandles from '/src/WindowResizeHandles.vue'
const state=window.fixture=reactive({auth:true, member:false, maximized:false, busy:false, events:[]})
const i18n=createI18n({legacy:false,locale:'en',fallbackLocale:'zh',messages:{en:{},zh:{}}})
window.setLocale=value=>i18n.global.locale.value=value
const ev=name=>(payload)=>state.events.push(payload ? name+':'+payload : name)
const controlEvents={onDrag:ev('drag'),onMinimize:ev('minimize'),onClose:ev('close')}
createApp({render:()=>h('div',{},[
state.auth ? h(AuthWindowBar,controlEvents) : h(WindowChrome,{...controlEvents,maximized:state.maximized,memberActions:state.member,busy:state.busy,onToggleMaximize:ev('maximize'),onReference:ev('reference'),onBackup:ev('backup'),onPreferences:ev('preferences'),onLock:ev('lock')}),
h(WindowResizeHandles,{enabled:!state.auth,maximized:state.maximized,onResize:ev('resize')}),h('button',{id:'body-button'},'Body')])}).use(i18n).mount('#fixture-root')
`
;(async()=>{
 const {build}=await import('vite')
 const {default:vue}=await import('@vitejs/plugin-vue')
 const result=await build({root,configFile:false,logLevel:'error',plugins:[vue(),{name:'window-fixture',resolveId(id){return id===entry?'\0'+entry:null},load(id){return id==='\0'+entry?source:null}}],
  define:{__VUE_I18N_LEGACY_API__:false,__INTLIFY_PROD_DEVTOOLS__:false},build:{write:false,rollupOptions:{input:entry},assetsInlineLimit:0}})
 const files=result.output
 const js=files.find(f=>f.type==='chunk'&&f.isEntry).fileName
 const css=files.find(f=>f.fileName.endsWith('.css')).fileName
 const html='<!doctype html><html><head><style>body{margin:0}</style><link rel="stylesheet" href="/'+css+'"></head><body><div id="fixture-root"></div><script type="module" src="/'+js+'"></script></body></html>'
 const server=http.createServer((req,res)=>{
  if(req.url==='/')return res.writeHead(200,{'Content-Type':'text/html'}).end(html)
  const f=files.find(f=>'/'+f.fileName===req.url)
  if(!f)return res.writeHead(404).end()
  res.writeHead(200,{'Content-Type':f.type==='chunk'?'text/javascript':'text/css'}).end(f.code||f.source)
 })
 await new Promise(r=>server.listen(0,'127.0.0.1',r))
 let browser
 try{
  const executablePath=process.env.HEALTHDESK_CHROMIUM_PATH
  browser=await chromium.launch(executablePath?{headless:true,executablePath,args:['--no-sandbox']}:{headless:true,channel:'msedge'})
  const page=await browser.newPage({viewport:{width:1200,height:600}})
  await page.goto('http://127.0.0.1:'+server.address().port)
  const by=id=>page.locator('[data-test="'+id+'"]')
  const state=async patch=>{await page.evaluate(p=>Object.assign(window.fixture,p),patch);await page.evaluate(()=>new Promise(requestAnimationFrame))}
  const events=()=>page.evaluate(()=>window.fixture.events.slice())
  await by('auth-close').waitFor()
  assert.equal((await by('auth-close').boundingBox()).width,40)
  assert.equal((await by('auth-close').boundingBox()).height,32)
  const close=by('auth-close')
  await close.hover()
  await page.waitForFunction(()=>getComputedStyle(document.querySelector('[data-test=auth-close]')).backgroundColor==='rgb(180, 35, 53)')
  assert.ok(await close.evaluate(el=>parseFloat(getComputedStyle(el).transitionDuration)>=0.12))
  await page.mouse.down()
  await page.waitForFunction(()=>getComputedStyle(document.querySelector('[data-test=auth-close] .wc-glyph')).transform.startsWith('matrix(0.9,'))
  await page.mouse.up()
  await page.emulateMedia({reducedMotion:'reduce'})
  await page.mouse.down()
  assert.equal(await close.locator('.wc-glyph').evaluate(el=>getComputedStyle(el).transform),'none')
  await page.mouse.up()
  await page.emulateMedia({reducedMotion:'no-preference'})
  await close.press('Shift+Tab')
  assert.ok(await by('auth-minimize').evaluate(el=>el.matches(':focus-visible')&&getComputedStyle(el).outlineStyle==='solid'))
  await state({events:[]})
  await by('auth-minimize').click();await by('auth-close').press('Enter');await by('auth-drag').dblclick()
  assert.deepEqual(await events(),['minimize','close','drag'])
  assert.equal(await page.locator('[data-resize]').count(),0)
  await state({auth:false,events:[]})
  assert.equal(await by('medical-reference-open').count(),0)
  await state({member:true})
  const quick=['medical-reference-open','workspace-backup','workspace-settings','workspace-lock']
  const expected=['reference','backup','preferences','lock']
  let lastX=0
  for(const id of quick){const b=await by(id).boundingBox();assert.ok(b.x>lastX);lastX=b.x;assert.equal(b.width,36);await by(id).click()}
  await by('chrome-minimize').press('Enter');await by('chrome-close').click();await by('chrome-drag').dblclick()
  assert.deepEqual(await events(),[...expected,'minimize','close','drag','maximize'])
  assert.equal((await by('chrome-maximize').boundingBox()).height,36)
  assert.equal((await by('chrome-close').boundingBox()).width,46)
  assert.equal(await page.locator('[data-resize]').count(),8)
  // Actual hit testing, including the top-right corner next to Close.
  for(const [direction,x,y] of [['North',600,1],['NorthEast',1199,1],['East',1199,300],['SouthEast',1199,599],['South',600,599],['SouthWest',1,599],['West',1,300],['NorthWest',1,1]]){
   const tag=await page.evaluate(([x,y])=>document.elementFromPoint(x,y)?.getAttribute('data-resize'),[x,y]);assert.equal(tag,direction)
   await page.mouse.click(x,y);assert.equal((await events()).at(-1),'resize:'+direction)
  }
  const initialBox=await by('chrome-maximize').boundingBox()
  assert.equal(await by('chrome-maximize').locator('.copy').evaluate(el=>getComputedStyle(el).opacity),'0')
  await state({maximized:true,busy:true})
  await page.waitForFunction(()=>getComputedStyle(document.querySelector('[data-test=chrome-maximize] .copy')).opacity==='1')
  assert.deepEqual(await by('chrome-maximize').boundingBox(),initialBox)
  assert.equal(await page.locator('[data-resize]').count(),0)
  assert.equal(await by('chrome-maximize').getAttribute('aria-label'),'Restore')
  assert.ok(await by('chrome-maximize').isDisabled());assert.ok(await by('chrome-close').isEnabled())
  await page.setViewportSize({width:700,height:400})
  await by('chrome-more').waitFor()
  assert.equal(await by(quick[0]).count(),0)
  await by('chrome-more').press('Enter');await by(quick[0]).waitFor()
  await page.keyboard.press('Escape');assert.ok(await by('chrome-more').evaluate(el=>el===document.activeElement))
  await by('chrome-more').press('Enter');await by(quick[1]).press('Enter');assert.equal((await events()).at(-1),'backup')
  await by('chrome-more').click();await state({member:false})
  assert.equal(await by('chrome-more').count(),0);assert.equal(await by(quick[0]).count(),0)
  await state({member:true})
  assert.equal(await by(quick[0]).count(),0)
  await page.evaluate(()=>window.setLocale('zh'));assert.equal(await by('chrome-close').getAttribute('aria-label'),'关闭')
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
  console.log('PASS: Auth controls; member-gated Workspace shortcuts; 8 hit directions; OS-state affordances; narrow keyboard menu and revocation; bilingual labels; hover/pressed/focus/reduced motion; fixed icon footprint.')
 }finally{await browser?.close();await new Promise(r=>server.close(r))}
})().catch(e=>{console.error(e);process.exitCode=1})
