// Run through smoke.cjs with the isolated debug application. Real UI only.
const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const gpx=`<gpx xmlns="http://www.topografix.com/GPX/1/1" version="1.1" creator="SD02">
<trk><name>Offline Ride</name><trkseg>
<trkpt lat="30" lon="100"><time>2026-01-01T23:59:30+08:00</time>
<extensions><x:TrackPointExtension xmlns:x="http://www.garmin.com/xmlschemas/TrackPointExtension/v2">
<x:hr>128</x:hr><x:speed>2.5</x:speed><x:cad>0</x:cad>
</x:TrackPointExtension></extensions></trkpt>
<trkpt lat="30" lon="100.001"><time>2026-01-02T00:00:30+08:00</time></trkpt>
</trkseg></trk></gpx>`

module.exports=async function runNative({enter,stop,shot,settingsUi}){
 const {fixture}=await import('./web/tests/fixtures/activity-fit.mjs')
 const xml=fs.readFileSync(path.join(__dirname,'web/tests/fixtures/week.tcx'),'utf8')
  .replace('</Trackpoint>','<HeartRateBpm><Value>111</Value></HeartRateBpm></Trackpoint>')
 let page=await enter(true)
 const by=id=>page.locator('[data-test="'+id+'"]')
 async function open(){
  await by('tcx-open').click()
  await by('tcx-file').waitFor({state:'attached'})
  assert.equal(await by('offline-row').count(),0)
  assert.equal(await by('tcx-row').count(),0)
 }
 async function close(){
  await page.keyboard.press('Escape')
  await by('tcx-file').waitFor({state:'detached'})
  await page.locator('.t-dialog:visible').waitFor({state:'hidden'})
 }
 async function pick(name,bytes){
  await by('tcx-file').setInputFiles({name,buffer:Buffer.from(bytes),mimeType:name.endsWith('.fit')?'application/octet-stream':'application/xml'})
  await page.waitForSelector('.tcx button.primary:enabled')
 }
 async function primary(device){
  await page.waitForFunction(name=>document.querySelector('[data-test=tcx-current]')?.parentElement.textContent.includes(name),device)
  assert.equal(await by('tcx-batch').count(),1)
  assert.equal(await by('tcx-batch').locator('details').count(),3)
  assert.doesNotMatch(await by('tcx-batch').textContent(),/\.fit|\.gpx|Offline Ride/)
  assert.equal(await by('activity-item').count(),2)
 }
 async function restart(){
  await stop()
  page=await enter(false)
 }
 for(const lang of ['zh','en'])for(const theme of ['light','dark']){
  const key=lang+'-'+theme
  console.log('SD02 start',key)
  await page.setViewportSize({width:1440,height:900})
  await settingsUi.openSettings(page)
  await settingsUi.appearance(page,lang,theme)
  await settingsUi.closeSettings(page)
  await page.waitForSelector('html[lang^='+lang+'][theme-mode='+theme+']')
  assert.equal(await by('activity-item').count(),0)
  const before=await by('activity-week').innerText()
  await open()
  await pick('bad.fit',fixture().slice(0,-1))
  assert.match(await page.locator('.tcx > [role=alert]').innerText(),/FIT/)
  await pick('bad.gpx',gpx.replaceAll('+08:00',''))
  assert.match(await page.locator('.tcx > [role=alert]').innerText(),/GPX/)
  assert.equal(await by('offline-row').count(),0)
  await pick('ride.fit',fixture())
  await pick('route.gpx',gpx)
  assert.equal(await by('offline-row').count(),2)
  assert.equal(await by('tcx-confirm').count(),0)
  const fit=by('offline-row').first(),route=by('offline-row').last()
  assert.match(await fit.innerText(),/150 m/)
  assert.match(await route.innerText(),/60 s/)
  await fit.locator('select').selectOption('power')
  assert.match(await fit.locator('output').innerText(),/200 W/)
  await fit.locator('input').press('ArrowRight')
  assert.match(await fit.locator('output').innerText(),/· 0 W/)
  await route.locator('select').selectOption('pace')
  assert.match(await route.locator('output').innerText(),/6:40 min\/km/)
  await route.locator('input').press('ArrowRight')
  assert.match(await route.locator('output').innerText(),/—/)
  for(const [name,bytes,original] of [['copy.fit',fixture(),'ride.fit'],['copy.gpx',gpx,'route.gpx']]){
   await pick(name,bytes)
   assert((await page.locator('.tcx > [role=alert]').innerText()).includes(original))
   assert.equal(await by('offline-row').count(),2)
  }
  await pick('workout.tcx',xml)
  await by('tcx-row').nth(3).waitFor()
  assert.match(await by('tcx-row').first().innerText(),/111 bpm/)
  assert.equal(await by('tcx-decision').count(),3)
  for(const [width,height] of [[1440,900],[853,480]]){
   await page.setViewportSize({width,height})
   await fit.locator('output').scrollIntoViewIfNeeded()
   await shot('sd02-'+key+'-'+width)
   assert(await page.evaluate(()=>[document.documentElement,...document.querySelectorAll('.tcx,.tcx article,.tcx .curve')].every(el=>el.scrollWidth<=el.clientWidth+1)))
   assert.deepEqual(await page.evaluate(()=>[innerWidth,innerHeight]),[width,height])
   console.log('SD02 mixed layout',key,width,height)
  }
  for(let i=0;i<3;i++)await by('tcx-decision').nth(i).selectOption('keep')
  assert(await by('tcx-confirm').isDisabled())
  await by('tcx-decision').nth(1).selectOption({index:2})
  await by('tcx-confirm').click()
  await primary('Watch A')
  const original=by('activity-item').filter({hasText:'2026-12-20 23:50 UTC+08:00'})
  assert.equal(await original.count(),1)
  assert.match(await original.innerText(),/2\.200 km/)
  assert.equal(await by('offline-row').count(),0)
  await by('tcx-select').click()
  await primary('Watch B')
  assert.equal(await original.count(),0)
  console.log('SD02 saved 2, linked 1, switched A to B',key)
  await restart()
  await by('activity-item').nth(1).waitFor()
  const linked=by('activity-item').filter({hasText:'2026-12-20 15:51 UTC+00:00'})
  assert.equal(await linked.count(),1)
  assert.doesNotMatch(await linked.innerText(),/ km/)
  await linked.click()
  const source=by('activity-source')
  await source.locator('summary').click()
  assert.match(await source.innerText(),/Watch B/)
  assert.match(await source.innerText(),/900\.000 s · —/)
  assert.equal(await by('curve').count(),0)
  await page.keyboard.press('Escape')
  await source.waitFor({state:'detached'})
  await open()
  await primary('Watch B')
  assert.match(await by('tcx-batch').textContent(),/1000\.030 m/)
  await pick('duplicate.tcx',xml)
  assert.equal(await by('tcx-duplicate').count(),3)
  assert(await by('tcx-confirm').isDisabled())
  await close()
  await open()
  await by('tcx-undo').click()
  await by('tcx-undo-confirm').click()
  await by('tcx-batch').waitFor({state:'detached'})
  await by('tcx-audit').waitFor()
  await close()
  await restart()
  assert.equal(await by('activity-item').count(),0)
  assert.equal(await by('activity-week').innerText(),before)
  await open()
  assert.equal(await by('tcx-batch').count(),0)
  assert.equal(await by('tcx-current').count(),0)
  await by('tcx-audit').waitFor()
  assert.doesNotMatch(await by('tcx-audit').textContent(),/\.fit|\.gpx|Offline Ride/)
  await close()
  console.log('SD02 restart, duplicate block, undo and second restart OK',key)
 }
}
