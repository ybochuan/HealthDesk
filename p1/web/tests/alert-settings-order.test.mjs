import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {stripTypeScriptTypes} from 'node:module'
import test from 'node:test'
import {presentError} from '../src/errors.ts'

const source=readFileSync(new URL('../src/Desk.vue',import.meta.url),'utf8')
const logic=stripTypeScriptTypes(source.slice(source.indexOf('const alertSettings='),source.indexOf('async function retryAlertSync')))
const setup=new Function('ref','invoke','props','emit','presentError',logic+'\nreturn {alertSettings,alertError,alertLoadFailed,loadAlerts,saveAlerts}')
function harness(){
 const base={enabled:true,inAppOnly:false,version:3}
 let live={...base}
 const reads=[],writes=[]
 const view=setup(value=>({value}),async(name,{value})=>{
  if(name==='read_alerts'){
   const snapshot={...live}
   return new Promise((resolve,reject)=>reads.push({snapshot,resolve,reject}))
  }
  if(name==='save_alerts'){
   writes.push(value.version)
   if(value.version!==live.version)throw 'record.revisionConflict'
   live={...value,version:live.version+1}
   return {settings:{...live},remindersSynced:true}
  }
  throw new Error(name)
 },{session:{token:'synthetic'}},()=>{},presentError)
 view.alertSettings.value={...base}
 return {view,base,reads,writes}
}

test('an old reminder read cannot overwrite a save or cause the next save to conflict',async()=>{
 const {view,reads,writes}=harness()
 const pending=view.loadAlerts()
 assert.equal(await view.saveAlerts({inAppOnly:true}),true)
 reads[0].resolve(reads[0].snapshot)
 await pending
 assert.equal(view.alertSettings.value.inAppOnly,true)
 assert.equal(view.alertSettings.value.version,4)
 assert.equal(await view.saveAlerts({enabled:false}),true)
 assert.deepEqual(writes,[3,4])
})

test('a stale read failure cannot show an error after reminder settings are saved',async()=>{
 const {view,reads}=harness()
 const pending=view.loadAlerts()
 assert.equal(await view.saveAlerts({inAppOnly:true}),true)
  reads[0].reject('storage.failed')
 await pending
 assert.equal(view.alertLoadFailed.value,false)
 assert.equal(view.alertError.value,'')
})

test('the newer reminder read wins when two reads complete in reverse order',async()=>{
 const {view,base,reads}=harness()
 const first=view.loadAlerts()
 const second=view.loadAlerts()
 reads[1].resolve({...base,version:4,inAppOnly:true})
 await second
 reads[0].resolve(reads[0].snapshot)
 await first
 assert.equal(view.alertSettings.value.version,4)
 assert.equal(view.alertSettings.value.inAppOnly,true)
})

test('a current read cannot publish a revision older than the last confirmed setting',async()=>{
 const {view,base,reads}=harness()
 assert.equal(await view.saveAlerts({inAppOnly:true}),true)
 const pending=view.loadAlerts()
 reads[0].resolve(base)
 await pending
 assert.equal(view.alertSettings.value.version,4)
 assert.equal(view.alertSettings.value.inAppOnly,true)
})
