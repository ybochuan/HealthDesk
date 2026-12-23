// D5 actual desktop views. Only smoke.cjs may invoke this against an isolated synthetic WebView2.
const assert=require('node:assert/strict')
const week=Array.from({length:7},(_,i)=>'2026-12-'+(14+i))
const [,tue,wed,thu,,sat,sun]=week
const by=(p,id)=>p.locator('[data-test="'+id+'"]')
const monthNumber=s=>Number(s.slice(0,4))*12+Number(s.slice(5,7))
const row=(p,kind)=>p.locator('.agenda .cal-event[data-kind="'+kind+'"]')
async function selectWeek(p,date=sun){
 await by(p,'calendar').click()
 await by(p,'cal-month').click()
 const chosen=p.locator('.calendar-page.month .grid button.chosen')
 await chosen.waitFor()
 // Move the real calendar without using the host date as a fixture or changing the system clock.
 const start=await chosen.getAttribute('data-date')
 const delta=monthNumber(date)-monthNumber(start)
 assert(Math.abs(delta)<=360,'host date must be within 30 years of the synthetic week')
 for(let i=0;i<Math.abs(delta);i++){
  const old=await chosen.getAttribute('data-date')
  await by(p,delta<0?'cal-prev':'cal-next').click()
  await p.waitForFunction(old=>document.querySelector('.calendar-page.month .grid button.chosen')?.dataset.date!==old,old)
 }
 await p.locator('.calendar-page.month .grid button[data-date="'+date+'"]').click()
 await by(p,'cal-week').click()
 await p.locator('.calendar-page.week').waitFor()
 await by(p,'cal-kind').selectOption('all')
 await by(p,'cal-source').selectOption('all')
}
const closeSettings=async p=>{if(await by(p,'sc-back').isVisible())await by(p,'sc-back').click();else await p.locator('.t-dialog:visible .primary').last().click()}
async function returnToToday(p){
 await p.locator('aside nav button').first().click()
 await by(p,'today-calendar').click()
 await by(p,'cal-overview').click()
 await by(p,'today-calendar').waitFor()
}
async function exactCount(p,selector,n){
 await p.waitForFunction(({selector,n})=>document.querySelectorAll(selector).length===n,{selector,n})
}
async function perDay(p,kind){
 // Verify date using the ISO value of the selected week grid instead of locale-formatted labels.
 const dates=await p.locator('.calendar-page.week .grid button[data-date]').evaluateAll(els=>els.map(e=>e.dataset.date))
 assert.deepEqual(dates,week)
 const matrix=[]
 for(const date of dates){
  await p.locator('.grid button[data-date="'+date+'"]').click()
  await by(p,'cal-day').click()
  await p.locator('.calendar-page.day').waitFor()
  matrix.push(await row(p,kind).allTextContents())
  await by(p,'cal-week').click()
 }
 return matrix
}
async function visitSnapshot(p){
 await by(p,'visit').click()
 // Visit initially opens on a 90-day range; narrow it to the same seven actual dates as the calendar.
 const from=p.locator('.visit-page .dates .t-date-picker input').first()
 await from.click()
 const picker=p.locator('.t-date-picker__panel:visible').first()
 // The cutoff is 2026-12-20. Its default 89-days-prior date is 2026-09-22.
 for(let i=0;i<3;i++)await picker.locator('button[class*="__next"]').click()
 await picker.locator('.t-date-picker__cell:not(.t-date-picker__cell--additional)').filter({hasText:/^14$/}).click()
 await picker.waitFor({state:'hidden'})
 assert.match(await from.inputValue(),/^(2026\D+12\D+14\D*|12\/14\/2026)$/)

 await by(p,'format-json').click()
 const rows=p.locator('.visit-page .detail-grid tbody tr')
 await rows.first().waitFor()
 for(const name of ['sleep','activity','routine','episode','encounter','medication','reaction'])await by(p,'scope-'+name).check()
 await exactCount(p,'.visit-page .detail-grid tbody tr',32)
 const out=await rows.evaluateAll(trs=>trs.map(tr=>Array.from(tr.cells,c=>c.textContent.trim())))
 assert.equal(await by(p,'visit-name').isChecked(),false)
 assert(!JSON.stringify(out).match(/PRIVATE-|Watch [AB]|week\.csv|run\.tcx/))
 assert.deepEqual(out.filter(r=>r[4]==='Synthetic lab').map(r=>[r[1],r[5],r[6]]),[[sat,'5.30','mmol/L']])
 assert.deepEqual(out.filter(r=>r[6]==='mmHg').map(r=>[r[1],r[5]]).sort(),week.map((d,i)=>[d,(120+i)+' / 78']))
 assert(out.some(r=>r[1]===wed&&r[5]==='30'&&r[8]==='TCX'),'one TCX session, not two calendar fragments')
 assert.equal(out.filter(r=>r[8]==='TCX').length,1)
 await by(p,'scope-encounter').uncheck()
 await exactCount(p,'.visit-page .detail-grid tbody tr',31)
 assert.equal(await p.locator('.visit-page .detail-grid').getByText('Synthetic clinic',{exact:true}).count(),0)
 return out
}
async function locateReminder(p){
 // Existing weekly rule is in the past on most hosts. Add only a temporary in-app synthetic rule
 // so navigation is exercised against a native agenda row on any date, without awaiting a banner.
 const name='D5 read-only source check'
 const settings=by(p,'workspace-settings')
 if(!await settings.isVisible())await by(p,'chrome-more').click()
 await settings.click()
 await by(p,'sc-legacy').click()
 assert.equal(await by(p,'alert-private').isChecked(),true)
 assert.equal(await by(p,'alert-medication').isChecked(),true)
 await by(p,'dose-add').click()
 await by(p,'dose-name').fill(name);await by(p,'dose-time').fill('12:00')
 await by(p,'dose-save').click()
 await by(p,'dose-rule').filter({hasText:name}).waitFor()
 await closeSettings(p)
 const bell=by(p,'center-toggle')
 if(await bell.getAttribute('aria-expanded')!=='true')await bell.click()
 await by(p,'period-agendaTomorrow').click()
 await by(p,'filter-medication').click()
 await by(p,'agenda-row').filter({hasText:name}).click()
 const located=p.locator('.rule.located').filter({hasText:name})
 await located.waitFor()
 await located.locator('[data-test=dose-remove]').click()
 await located.locator('[data-test=dose-confirm]').click()
 await located.waitFor({state:'detached'})
 await closeSettings(p)
 if(await bell.getAttribute('aria-expanded')==='true')await bell.click()
}
async function run(p){
 await selectWeek(p)
 await by(p,'cal-kind').selectOption('activity');await by(p,'cal-source').selectOption('TCX')
 assert.deepEqual((await perDay(p,'activity')).map(a=>a.length),[0,0,1,1,0,0,0])
 for(const [date,minutes] of [[wed,10],[thu,20]]){
  await p.locator('.grid button[data-date="'+date+'"]').click()
  await by(p,'cal-day').click()
  assert.match(await row(p,'activity').innerText(),new RegExp('\\b'+minutes+'\\b'))
  await by(p,'cal-week').click()
 }
 await by(p,'cal-kind').selectOption('sleep');await by(p,'cal-source').selectOption('CSV')
 const nights=await perDay(p,'sleep')
 assert.deepEqual(nights.map(a=>a.length),[1,1,1,1,1,1,1])
 for(const [i,a] of nights.entries())assert.match(a[0],i===6?/\b450\b/:/\b480\b/)
 await by(p,'cal-kind').selectOption('labs');await by(p,'cal-source').selectOption('PDF')
 await row(p,'lab').waitFor()
 assert.equal(await row(p,'lab').count(),1)
 assert.match(await row(p,'lab').innerText(),/Synthetic lab[\s\S]*5\.30/)
 const id=await row(p,'lab').getAttribute('data-report-id')
 await row(p,'lab').click()
 await p.waitForSelector('.paper .anchor',{timeout:30000})
 await by(p,'cal-return').click()
 await p.waitForFunction(id=>document.activeElement?.getAttribute('data-report-id')===id,id)
 await p.locator('.grid button[data-date="'+sun+'"]').click()
 await by(p,'cal-overview').click()
 await by(p,'lab-detail').waitFor()
 assert.match(await by(p,'lab-detail').innerText(),/Synthetic lab[\s\S]*5\.30[\s\S]*2026-12-19/)
 assert.equal(await p.locator('.lab-point').getAttribute('data-lab-id'),id)
 const before=await visitSnapshot(p)
 await p.locator('aside nav button').first().click()
 await locateReminder(p)
 const after=await visitSnapshot(p)
 assert.deepEqual(after,before,'opening a scheduled reminder must not change the seven-day dossier')
 await returnToToday(p)
 console.log('PASS D5 WebView2: seven wake dates, TCX split 10/20, revised lab source and focus, 32 scoped facts unaffected by reminder navigation (no OS banner claimed)')
}
async function verifyBusinessCalendar(p){
 await selectWeek(p)
 await by(p,'cal-kind').selectOption('lifestyle')
 await row(p,'lifestyle').filter({hasText:'D5 water'}).first().waitFor()
 const water=await perDay(p,'lifestyle')
 const ours=water.map(day=>day.filter(text=>text.includes('D5 water')))
 assert.deepEqual(ours.map(a=>a.length),[1,1,1,0,1,1,1])
 for(const [i,value] of [[0,'0'],[2,'100.25'],[4,'200'],[5,'50.00'],[6,'70.5']])assert(ours[i][0].trim().endsWith(value+' mL'),week[i]+': wrong value/unit')
 assert(!ours[1][0].includes('mL'),'explicitly unmeasured is not a displayed numeric zero')
 await by(p,'cal-kind').selectOption('oralHealth')
 assert.deepEqual((await perDay(p,'oralHealth')).map(a=>a.length),[1,0,0,0,1,0,0])
 await by(p,'cal-kind').selectOption('meals')
 assert.deepEqual((await perDay(p,'meals')).map(a=>a.length),[0,0,0,1,0,0,0])
 await p.locator('.grid button[data-date="'+thu+'"]').click()
 await by(p,'cal-day').click()
 await row(p,'meals').click()
 const meal=by(p,'meal-row').filter({hasText:'D5-FOOD-NAME'})
 await meal.locator('details[open]').first().waitFor()
 const symptom=meal.locator('[data-test=meal-inspect]').filter({hasText:'D5 ordinary point'})
 await symptom.click()
 const point=p.locator('[data-test=ep-point].highlight')
 assert.match(await point.innerText(),/D5 ordinary point/)

 await returnToToday(p)
 console.log('PASS D5 WebView2: real C1 zero/unmeasured/absent and revision, C2 brushing days, C3 cross-midnight meal owned only by Thursday')
}
module.exports=run
module.exports.verifyBusinessCalendar=verifyBusinessCalendar