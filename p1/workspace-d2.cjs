const settingsUi=require('./settings-desktop.cjs')
// Isolated Windows WebView2 with a fresh synthetic member.
const assert=require('node:assert/strict')
module.exports=async(page,clickChrome,add)=>{
 const toggle=page.locator('[data-test=workspace-nav-toggle]')
 const search=page.locator('.nav-search input')
 const cards=page.locator('.metrics .metric')
 const custom=page.locator('.metric-panel .section-line button')
 const dialog=page.locator('.t-dialog:visible')
 const size=async(width,height=720)=>{
  await page.setViewportSize({width,height})
  await page.waitForTimeout(150)
 }
 const expanded=async value=>assert.equal(await toggle.getAttribute('aria-expanded'),String(value))
 const focused=async(el,step)=>{
  await el.waitFor({state:'visible'})
  const node=await el.elementHandle()
  try{await page.waitForFunction(e=>document.activeElement===e,node,{timeout:2500})}
  catch{
   const state=await page.evaluate(()=>[innerWidth,document.activeElement.tagName,document.activeElement.getAttribute('data-test'),document.querySelector('#app')?.className])
   assert.fail('Lost focus: '+step+' '+JSON.stringify(state))
  }
  finally{await node.dispose()}
 }
 const issues=[]
 await page.emulateMedia({reducedMotion:'reduce'})
 await size(1440,900)
 await expanded(true)
 await toggle.click()
 await size(1280)
 await expanded(false)
 await size(1199)
 await expanded(false)
 await toggle.click()
 await size(1100)
 await expanded(true)
 await size(1200)
 await expanded(true)
 const member=page.locator('aside [data-test=family]')
 await member.focus()
 await focused(member,'initial member switch')
 await size(1199)
 await focused(toggle,'hidden member switch')
 await size(1200)
 await search.fill('SyntheticNoSuchPage')
 await page.locator('.nav-empty button').press('Enter')
 await focused(search,'cleared sidebar search')
 await search.focus()
 await focused(search,'initial search')
 await size(1199)
 await focused(toggle,'automatic fold')
 await page.locator('aside nav button').first().focus()
 await focused(page.locator('aside nav button').first(),'initial navigation')
 await size(853,480)
 await focused(toggle,'narrow navigation')
 await toggle.press('Enter')
 await dialog.waitFor()
 await size(960)
 await dialog.waitFor({state:'hidden'})
 await focused(toggle,'closed navigation')
 await expanded(false)
 await size(1440,900)
 await add()
 await custom.press('Enter')
 const checks=dialog.locator('input[type=checkbox]')
 const apply=dialog.locator('button.primary')
 assert.equal(await checks.count(),5)
 await checks.first().uncheck()
 assert(await apply.isDisabled())
 assert.match(await dialog.locator('[data-test=card-range]').innerText(),/3/)
 await checks.first().check()
 await checks.last().check()
 await apply.click()
 await dialog.waitFor({state:'hidden'})
 await focused(custom,'customize trigger')
 assert.equal(await cards.count(),5)
 await size(1199)
 await focused(custom,'unrelated main focus during resize')
 await size(1440,900)
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  await size(1440,900)
  await settingsUi.openSettings(page)
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  for(const [width,height] of [[1440,900],[1280,720],[1200,720],[1199,720],[960,720],[853,480]]){
   await size(width,height)
   if(width===960){
    await toggle.click()
    await expanded(true)
    const geometry=await page.locator('main').evaluate(el=>{
     const rect=el.getBoundingClientRect(),stage=document.querySelector('.window-stage__body')
     return {viewport:[innerWidth,innerHeight],main:[el.scrollWidth,el.clientWidth],
      stage:[stage.scrollWidth,stage.clientWidth],fold:document.querySelector('#app').className,
      overflow:Array.from(el.querySelectorAll('*')).filter(n=>n.clientWidth&&(n.scrollWidth>n.clientWidth+1||n.getBoundingClientRect().right>rect.right+1)).slice(0,40).map(n=>({tag:n.tagName,cls:typeof n.className==='string'?n.className:'svg',width:n.clientWidth,scroll:n.scrollWidth,right:Math.round(n.getBoundingClientRect().right-rect.right)}))}
    })
    if(geometry.main[0]>geometry.main[1]+1)console.error('D2 expanded sidebar geometry',JSON.stringify(geometry))
    assert(geometry.main[0]<=geometry.main[1]+1,'expanded sidebar '+lang+' '+theme)
    await page.waitForFunction(()=>{const host=document.querySelector('#plot .hd-chart-host'),svg=host?.querySelector('svg');return !!host?.clientWidth&&!!svg&&Math.abs(svg.getBoundingClientRect().width-host.clientWidth)<=1},null,{timeout:5000})
    await toggle.click()
   }
   const bad=await page.evaluate(()=>{
    const selectors=['main','header','.metrics','.metric','.metric-top','.metric .num','aside .nav button','aside .nav button span.wide','.views button','[data-test=family]']
    return selectors.filter(s=>Array.from(document.querySelectorAll(s)).some(el=>el.clientWidth&&el.scrollWidth>el.clientWidth+1))
   })
   if(bad.length)issues.push([lang,theme,width,bad])
   assert.equal(await page.locator('#app').evaluate(el=>getComputedStyle(el).transitionDuration),'0s')
  }
 }
 await size(1280)
 await custom.press('Enter')
 assert.equal(await dialog.locator('input:checked').count(),5)
 await checks.last().uncheck()
 await apply.press('Enter')
 await dialog.waitFor({state:'hidden'})
 assert.equal(await cards.count(),4)
 await focused(custom,'restored four-card layout')
 assert.deepEqual(issues,[])
 console.log('PASS D2 sidebar, focus, metric cards, reduced motion and layouts')
}
