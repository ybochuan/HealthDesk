// Production Vue entry, synthetic Tauri IPC and loopback-only static assets. No provider calls.
const assert = require('node:assert/strict')
const fs = require('node:fs/promises')
const http = require('node:http')
const path = require('node:path')
const { mock } = require('./settings-integration.browser.cjs')
const { chromium } = require(process.env.HEALTHDESK_PLAYWRIGHT || path.resolve('.p0/design-tools/playwright/package'))
const root = path.resolve('p1/web/dist')
const server = http.createServer(async (req, res) => {
  const route = new URL(req.url, 'http://local').pathname
  const file = path.resolve(root, '.' + (route === '/' ? '/index.html' : route))
  if (!file.startsWith(root + path.sep)) return res.writeHead(404).end()
  try {
    const buf = await fs.readFile(file)
    res.writeHead(200, { 'content-type': ({ '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml' })[path.extname(file)] || 'application/octet-stream' }).end(buf)
  } catch { res.writeHead(404).end() }
})
function native(enabled) {
  const base = window.__TAURI_INTERNALS__.invoke
  window.weatherCalls = []
  window.weatherDevice = { revision: 1, weatherEnabled: true, city: 'shenzhen', autoLocate: true, notifyAlerts: true, refresh: 'm60', networkPaused: false, favorites: [], weatherRuntimeAvailable: false, locationRuntimeAvailable: false, alertRuntimeAvailable: false }
  window.__TAURI_INTERNALS__.invoke = async (cmd, args) => {
    if (!cmd.startsWith('p4_')) return base(cmd, args)
    window.weatherCalls.push({cmd, args})
    if (cmd === 'p4_settings_available') return enabled
    if (cmd === 'p4_weather_history_available') return {read:false,saveCandidate:false}
    if (cmd === 'p4_weather_service_capabilities') {
      if (args && Object.keys(args).length) throw {code:'input.invalid'}
      if (window.serviceUnknown) return {schemaVersion:1,mode:'enabled',runtimeAvailable:true}
      return {schemaVersion:1,mode:'disabled',runtimeAvailable:false,actualAuthorization:false,policyRevision:null,allowedProviders:[],allowedCities:[],allowedProducts:[],display:false,operationalCache:false,archiveNew:false,privateBackup:false,authorizedFamilyRestore:false,derivedExport:false,reason:'not-connected'}
    }
    if (cmd === 'p4_weather_legacy_status' && args?.token==='member-0') return {schemaVersion:1,cleanupAvailable:false,providers:[{providerId:'qweather',state:'unknown'},{providerId:'weatherapi',state:'absent'}]}
    if (cmd === 'p4_weather_providers_available' || cmd === 'p4_weather_live_available' || cmd === 'p4_analysis_available' || cmd === 'p4_ai_key_available') return false
    if (cmd !== 'p4_device_settings' || args.token !== 'member-0') throw {code:'app.unexpected'}
    if (args.change!==null) {
      if(!window.allowCityWrite)throw {code:'app.unexpected'}
      const {expectedRevision,...update}=args.change
      if(expectedRevision!==window.weatherDevice.revision)throw {code:'record.revisionConflict'}
      window.weatherDevice={...window.weatherDevice,...update,revision:expectedRevision+1}
      return structuredClone(window.weatherDevice)
    }
    if (window.failRead) { window.failRead = false; throw {code:'storage.failed', traceId:'fixture-secret'} }
    const result = structuredClone(window.weatherDevice)
    if(window.holdRead) {window.holdRead=false;await new Promise(ok=>window.finishWeatherRead=ok)}
    return result
  }
}
const s = (p, id) => p.locator('[data-test="' + id + '"]')
module.exports={server,native,s,mock,chromium}
if(require.main===module)(async()=>{
  await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
  const origin='http://127.0.0.1:'+server.address().port
  let browser
  try {
    browser=await chromium.launch(process.env.HEALTHDESK_CHROMIUM_PATH ? {headless:true,executablePath:process.env.HEALTHDESK_CHROMIUM_PATH,args:['--no-sandbox']} : {headless:true,channel:'msedge'})
    for(const [enabled,width,height,lang,theme] of [[false,1440,900,'zh','light'],[true,1440,900,'zh','light'],[true,853,480,'en','dark']]){
      const p=await browser.newPage({viewport:{width,height},reducedMotion:'reduce'})
      try {
        p.setDefaultTimeout(7000)
        const errors=[],external=[]
        p.on('pageerror',e=>errors.push(e.message))
        await p.route('**/*',r=> new URL(r.request().url()).origin===origin ? r.continue() : (external.push(r.request().url()),r.abort()))
        await p.addInitScript({content:';('+mock.toString()+')('+JSON.stringify({lang,theme,candidate:false})+');('+native.toString()+')('+JSON.stringify(enabled)+')'})
        await p.goto(origin)
        await s(p,'username').locator('input').fill('Demo');await p.locator('.gate input[type=password]').first().fill('Synthetic-password')
        await p.locator('.gate button[type=submit]').click();await p.locator('.person').first().click();await s(p,'workspace-nav-toggle').waitFor()
        assert.equal(await p.evaluate(()=>window.weatherCalls.filter(v=>v.cmd==='p4_device_settings').length),0)
        if(!enabled){assert.equal(await s(p,'p4-weather-launch').count(),0);console.log('PASS standard build hides weather workbench');continue}
        await s(p,'p4-weather-launch').press('Enter')
        await s(p,'p4-wb-city').filter({hasText:/深圳|Shenzhen/}).waitFor()
        assert.equal(await s(p,'p4-wb-status').getAttribute('data-state'),'unreleased')
        assert.equal(await p.locator('main header .date').count(),0)
        assert.equal(await s(p,'quick').count(),0)
        assert.equal(await s(p,'p4-weather-workbench').locator('[role=img],canvas').count(),0)
        assert.equal(await p.locator('main h1').evaluate(e=>document.activeElement===e),true)
        const reload=s(p,'p4-wb-reread'), panel=s(p,'p4-weather-workbench')
        await p.evaluate(()=>{window.weatherDevice.networkPaused=true;window.weatherDevice.city='beijing';window.weatherDevice.revision++})
        await reload.click()
        await s(p,'p4-wb-city').filter({hasText:/北京|Beijing/}).waitFor()
        assert.equal(await s(p,'p4-wb-status').getAttribute('data-state'),'paused')
        await p.evaluate(()=>{window.failRead=true})
        await reload.click();await panel.locator('[role=alert]').waitFor()
        assert.equal(await s(p,'p4-wb-city').count(),0);assert(!(await panel.innerText()).includes('fixture-secret'))
        assert.equal(await p.evaluate(()=>window.weatherCalls.filter(v=>v.cmd==='p4_weather_live_available').length),0)
        // Deliberately retained legacy candidate bits cannot enable direct
        // queries or block valid local preferences on the application route.
        await p.evaluate(()=>{window.weatherDevice.weatherRuntimeAvailable=true;window.weatherDevice.airRuntimeAvailable=true;window.weatherDevice.locationRuntimeAvailable=true})
        await reload.click();await s(p,'p4-wb-city').waitFor()
        assert.equal(await s(p,'p4-wb-status').getAttribute('data-state'),'paused')
        for(const id of ['live-prepare','air-prepare','commercial-prepare','location-prepare'])assert.equal(await s(p,id).count(),0)
        await p.evaluate(()=>{window.weatherDevice.networkPaused=false;window.serviceUnknown=true})
        await reload.click();await s(p,'p4-wb-city').waitFor()
        assert.equal(await s(p,'p4-wb-status').getAttribute('data-state'),'unknown')
        for(const id of ['live-prepare','air-prepare','commercial-prepare'])assert.equal(await s(p,id).count(),0)
        await p.evaluate(()=>{window.serviceUnknown=false;window.weatherDevice.weatherRuntimeAvailable=false;delete window.weatherDevice.airRuntimeAvailable;window.weatherDevice.locationRuntimeAvailable=false;window.holdRead=true})
        await reload.click();await p.waitForFunction(()=>typeof window.finishWeatherRead==='function')
        await s(p,'p4-wb-configure').click();await s(p,'p4-city').waitFor()
        await p.evaluate(()=>{window.weatherDevice.city='shenzhen';window.weatherDevice.weatherEnabled=false;window.weatherDevice.revision++})
        await s(p,'sc-back').click();await s(p,'p4-wb-city').filter({hasText:/深圳|Shenzhen/}).waitFor()
        await p.evaluate(()=>window.finishWeatherRead());await p.waitForFunction(()=>document.querySelector('[data-test=p4-wb-status]')?.dataset.state==='off')
        assert.equal(await s(p,'p4-wb-configure').evaluate(e=>document.activeElement===e),true)
        assert(await panel.evaluate(e=>e.scrollWidth<=e.clientWidth+1))
        await s(p,'back-overview').press('Enter');await s(p,'p4-weather-launch').waitFor()
        assert.equal(await s(p,'p4-weather-launch').evaluate(e=>document.activeElement===e),true)
        const operations=await p.evaluate(()=>window.weatherCalls)
        assert.equal(operations.filter(v=>v.cmd==='p4_weather_live_available'||v.cmd==='p4_air_live_available'||v.cmd==='p4_location_available').length,0,'retired capability probes must never run')
        assert(operations.filter(v=>v.cmd==='p4_weather_service_capabilities').length>0)
        assert(operations.filter(v=>v.cmd==='p4_weather_service_capabilities').every(v=>!v.args||Object.keys(v.args).length===0),'public capability read must not carry a member token')
        assert(operations.every(({cmd,args})=>['p4_weather_history_available','p4_settings_available','p4_ai_key_available','p4_analysis_available','p4_weather_service_capabilities','p4_weather_legacy_status','p4_weather_providers_available'].includes(cmd) || cmd==='p4_device_settings'&&args.change===null))
        await s(p,'p4-weather-launch').click()
        await s(p,'wb-edit').click()
        await s(p,'wb-city-beijing').check()
        await s(p,'wb-star-shenzhen').check()
        await s(p,'wb-discard').click()
        assert.equal(await p.evaluate(()=>window.weatherCalls.filter(v=>v.cmd==='p4_device_settings'&&v.args.change).length),0)
        const before=await p.evaluate(()=>{window.allowCityWrite=true;return window.weatherDevice})
        await s(p,'wb-edit').click()
        await s(p,'wb-city-beijing').check()
        await s(p,'wb-star-shenzhen').check()
        assert(await panel.evaluate(e=>e.scrollWidth<=e.clientWidth+1))
        await s(p,'wb-save').press('Enter')
        await s(p,'p4-wb-saved').waitFor()
        assert.deepEqual(await p.evaluate(()=>window.weatherDevice),{...before,revision:before.revision+1,city:'beijing',favorites:['shenzhen']})
        await s(p,'wb-quick-shenzhen').click()
        assert(await s(p,'wb-city-shenzhen').isChecked())
        await p.evaluate(()=>{window.weatherDevice.revision++;window.weatherDevice.networkPaused=true})
        await s(p,'wb-save').click()
        await panel.getByRole('alert').waitFor()
        assert.equal(await s(p,'p4-wb-city').count(),0)
        await reload.click()
        await s(p,'p4-wb-city').filter({hasText:/北京|Beijing/}).waitFor()
        assert.equal(await s(p,'p4-wb-status').getAttribute('data-state'),'paused')
        assert.equal(await p.evaluate(()=>window.weatherCalls.filter(v=>v.cmd==='p4_device_settings'&&v.args.change).length),2)
        assert.deepEqual(errors,[]);assert.deepEqual(external,[])
        console.log('PASS candidate weather workbench '+lang+' '+width+'×'+height+', fail-closed, settings return, stale read and zero external requests')
      }finally{await p.close()}
    }
  }finally{await browser?.close();await new Promise(resolve=>server.close(resolve))}
})().catch(e=>{console.error(e);process.exitCode=1})
