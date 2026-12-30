import test from 'node:test'
import assert from 'node:assert/strict'
import {spawn,spawnSync} from 'node:child_process'
import {createRequire} from 'node:module'
import {once} from 'node:events'
import {fileURLToPath} from 'node:url'

const script=fileURLToPath(new URL('../../smoke.cjs',import.meta.url))
const load=()=>createRequire(import.meta.url)(script)
test('typo fails before loading desktop dependencies or starting any smoke',()=>{
 const r=spawnSync(process.execPath,[script],{encoding:'utf8',env:{...process.env,HEALTHDESK_SMOKE_MODE:'d5_week',HD_PLAYWRIGHT:'healthdesk-do-not-load-in-this-test'}})
 assert.equal(r.status,1)
 assert.match(r.stderr,/Unknown HEALTHDESK_SMOKE_MODE/)
 assert.doesNotMatch(r.stderr,/Cannot find module|healthdesk-do-not-load-in-this-test/)
 assert.doesNotMatch(r.stdout,/HD_SMOKE_PASS/)
})
test('integration modes, ordinary default and aliases dispatch without launching a desktop',()=>{
 const {selectSmokeFlow}=load()
 const cases={'q8-default-closure':'q8DefaultClosureFlow','w12-pressure':'w12PressureFlow',w12:'w12Flow',
  'd5-week':'d5WeekFlow','p2-week':'weekFlow','settings-center':'settingsCenterNativeFlow','ocr-coverage':'ocrCoverageFlow',
  'b-line':'bLineFlow','p4-forecast-smoke':'p4ForecastFlow','family-backup':'familyBackupFlow','reminder':'reminderFlow','privacy':'privacyFlow',
  'reference-display':'referenceDisplayFlow','conflict-native':'conflictNativeFlow','visit-privacy-native':'visitPrivacyFlow','calendar-legend-native':'calendarLegendFlow','p4-settings-default':'p4SettingsNativeFlow','p4-settings-candidate':'p4SettingsNativeFlow',
  'calendar-agenda':'doseFlow',center:'doseFlow',dose:'doseFlow',snooze:'doseFlow',activity:'activityFlow',tcx:'activityFlow','sd02-native':'sd02NativeFlow',
 }
 assert.equal(selectSmokeFlow(undefined).name,'run')
 assert.equal(selectSmokeFlow('').name,'run')
 for(const [mode,name] of Object.entries(cases))assert.equal(selectSmokeFlow(mode).name,name,mode)
 for(const mode of ['ocr_coverge','program-update','constructor','__proto__',' ','D5-week','d5-week ','conflict_native','visit_privacy_native','calendar_legend_native'])assert.throws(()=>selectSmokeFlow(mode),/Unknown HEALTHDESK_SMOKE_MODE/)
 assert.throws(()=>selectSmokeFlow('private-v15'),/retired/)
})
test('I01 settings desktop acceptance enters through the delayed-window-safe shared helper',()=>{
 const src=load().selectSmokeFlow('settings-center').toString()
 assert.match(src,/settingsUi\.openSettings\(page[,)]/)
 assert.doesNotMatch(src,/chrome-more/)
})


test('desktop cleanup completes twice after a real signal-terminated process',async()=>{
 const {stopDesktop}=load()
 const child=spawn(process.execPath,['-e','setInterval(()=>{},1000)'],{stdio:'ignore'})
 await once(child,'spawn')
 let timer
 try{
  await stopDesktop(null,child,0)
  assert(child.exitCode!==null||child.signalCode!==null)
  // The explicit flow cleanup and the final harness cleanup must both settle.
  await Promise.race([stopDesktop(null,child,0),new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error('repeated cleanup did not settle')),1000)})])
 }finally{
  clearTimeout(timer)
  if(child.exitCode===null&&child.signalCode===null)child.kill()
 }
})

test('TCX malformed-file smoke checks the exact localized content error',async()=>{
 const {messages}=await import('../src/messages.ts')
 const {tcxInvalidNotice}=load()
 for(const lang of ['zh','en']){
  const text=messages[lang].errImportTcxInvalid
  assert.ok(text)
  assert.equal(await tcxInvalidNotice?.(lang),text)
  assert.notEqual(text,messages[lang].tcxFileError)
 }
})

test('TCX review requests native lock during modal and exercises the title button after unlock',async()=>{
 const {readFileSync}=await import('node:fs')
 const review=readFileSync(script,'utf8').split('async function tcxReview(){')[1].split('async function activityFlow()')[0]
 assert.match(review,/new Event\('hd-session-lock'\)[\s\S]*locked-password[\s\S]*resume-locked[\s\S]*clickChrome\('workspace-lock'\)/)
 assert.doesNotMatch(review,/nativeLocked:true/)
})
