const {chromium}=require(process.env.HD_PLAYWRIGHT||'playwright-core')
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path')
const out=fs.mkdtempSync(path.join(require('node:os').tmpdir(),'healthdesk-v2-'))
console.log(out)
;(async()=>{
 const b=await chromium.launch({channel:'msedge',headless:true})
 try{
 for(const width of process.env.HD_NARROW_ONLY?[853]:[853,1440]){
 const p=await b.newPage({viewport:{width,height:width===1440?900:480},reducedMotion:width===853?'reduce':'no-preference'})
 const errors=[]
 p.on('pageerror',e=>errors.push(e.message))
 p.on('request',r=>{if(!r.url().startsWith('file:'))errors.push(r.url())})
 p.setDefaultTimeout(2500)
 const click=a=>p.locator('[data-do="'+a+'"]:visible').first().click()
 const side=async a=>{if(width===853)await click('menu');await click(a)}
 await p.goto(require('node:url').pathToFileURL(__dirname+'/index.html').href)
 const snap=async name=>{await p.evaluate(()=>Promise.all(document.getAnimations().map(a=>a.finished.catch(()=>{}))))
 await p.screenshot({path:path.join(out,width+name+'.png')})
 assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))}
 await snap('home');if(width===1440){await click('menu');await snap('compact');await click('menu')}
 const first=async a=>p.locator('[data-do="'+a+'"]:visible').first().click()
 await click('range0');await click('metric1');await click('scene1');await click('point0');await click('close')
 await click('tab1')
 const checkLabels=async()=>assert(await p.locator('.maplabel').evaluateAll(labels=>{
  const box=document.querySelector('.stage3d').getBoundingClientRect()
  return labels.length===5&&labels.every((label,i)=>{
   const a=label.getBoundingClientRect()
   return a.left>=box.left&&a.right<=box.right&&labels.slice(i+1).every(el=>{
    const b=el.getBoundingClientRect()
    return a.right<=b.left||a.left>=b.right||a.bottom<=b.top||a.top>=b.bottom
   })
  })
 }))
 await checkLabels()
 const sizeBefore=await p.locator('canvas').evaluate(el=>el.style.transform)
 const shapeBefore=await p.locator('#bands').innerHTML()
 await first('sizes')
 for(const [i,v] of ['91','75','96','172','64.3'].entries())await p.locator('#sizes input').nth(i).fill(v)
 await p.click('#sizes button')
 assert.match(await p.innerText('.statstrip'),/64.3/)
 assert.notEqual(sizeBefore,await p.locator('canvas').evaluate(el=>el.style.transform))
 assert.notEqual(shapeBefore,await p.locator('#bands').innerHTML())
 await click('rotate1');await p.waitForFunction(()=>document.querySelector('#degrees').innerText==='90°');await checkLabels();await snap('sizingSide')
 await first('people');await click('person1')
 assert.match(await p.innerText('.stage3d'),/71.2/)
 await first('people');await click('person0')
 assert.match(await p.innerText('.stage3d'),/64.3/)
 await p.reload();await click('tab1')
 await snap('measure');await click('annotate1');await p.locator('.maplabel').nth(2).click();await p.evaluate(()=>scrollTo(0,0));await snap('body')
  assert.equal(await p.locator('.avatar,.crumb').count(),0)
 const box=await p.locator('canvas').boundingBox()
 await p.mouse.move(box.x+box.width/2,box.y+box.height/2);await p.mouse.down()
 await p.mouse.move(box.x+box.width/2+40,box.y+box.height/2);await p.mouse.up()
 assert.equal(await p.innerText('#degrees'),'54°')
 await click('rotate1');await p.waitForFunction(()=>document.querySelector('#degrees').innerText==='90°')
 await checkLabels();await snap('side')
 await p.locator('canvas').press('ArrowRight')
 assert.equal(await p.innerText('#degrees'),'105°')
 await click('bodyMetric1');await click('range1')
 assert.match(await p.innerText('.statstrip'),/30 天/)
 await first('people');await click('person1');await snap('male');await click('annotate0');await snap('manMeasure')
 await click('rotate2');await p.waitForFunction(()=>document.querySelector('#degrees').innerText==='180°');await checkLabels();await snap('back')
 await first('people');await click('person0');await snap('dimensions');await click('annotate1');await snap('body')
 await click('tab2');await snap('overview');await click('tab1')
 await click('mapping');await click('saveLinks');await click('tab0');await click('custom');await click('saveTiles')
 for(let n=1;n<=12;n++){
  await side('go'+n);await snap('page'+n)
  if(n===1){await click('archive0');await click('changeRow0');await click('archiveMode1');await click('archive0');await click('changeRow0')}
  if(n===2){await click('confirmLab');await click('verified');assert.match(await p.innerText('#workspace'),/已确认/)}
  if(n===3){await click('date18');await click('event700');await side('go3');await click('date24');await click('calendarFilter3');await first('follow');await click('toggleFollow')}
  if(n===4){await click('select3');await first('switchSource1')}
  if(n===5){await click('plan');await p.click('#plan button')}
  if(n>=6&&n<=9){await click('newLog');await click('saveLog');await first('select1')}
  if(n===10){await p.click('[data-section="0"]');await click('preview');await click('close')}
  if(n===11){await click('backup');await click('restore');await click('close')}
 }
 await click('theme');await click('lang')
 for(let n=0;n<=13;n++){
  if(n===13)await click('alerts');else await side('go'+n)
  await snap('enDark'+n)
  if(!n){await click('tab1');await snap('enBody')
  assert(await p.locator('.maplabel').evaluateAll(labels=>labels.every((label,i)=>{
   const a=label.getBoundingClientRect()
   return labels.slice(i+1).every(el=>{const b=el.getBoundingClientRect();return a.right<=b.left||a.left>=b.right||a.bottom<=b.top||a.top>=b.bottom})
  })))}
 }
 await side('go12');await click('theme');await click('lang');await side('go0')
 await click('tab2');assert.equal(await p.locator('article').count(),6)
 assert(await p.locator('.track').evaluateAll(tracks=>tracks.length===7&&tracks.every(track=>track.clientWidth===track.firstElementChild.clientWidth)))
 await p.hover('.bar:nth-child(4)');assert.match(await p.innerText('#steps'),/6,900/)
 await click('day17');assert.match(await p.innerText('#activity'),/17日/)
 await click('prev3');await click('prev0');await click('prev1');await click('next1')
 await click('note0');await click('close');assert.equal(await p.innerText('#count'),'4')
 await side('go12');await click('theme');await side('go0');await click('tab2');await snap('darkCN');await side('go12');await click('theme');await side('go0');await click('tab2');await side('go12');await click('lang');await side('go0');await click('tab2');await snap('lightEN');await side('go12');await click('theme');await side('go0');await click('tab2');await p.evaluate(()=>scrollTo(0,0));await snap('dark')
 await click('filter');await p.selectOption('dialog #f-kind','1');await click('apply');assert.equal(await p.locator('tbody tr').count(),2)
 await click('add');await p.fill('#values input:first-of-type >> nth=0','125');await p.locator('#values input').last().fill('75');await p.click('form button')
 assert.match(await p.innerText('tbody'),/125\/75/)
 await first('people');await click('person1');await side('go1');assert.doesNotMatch(await p.innerText('tbody'),/125\/75/)
 assert.deepEqual(errors,[]);console.log(width,'OK');await p.close()
 }
 }finally{await b.close()}
})()
