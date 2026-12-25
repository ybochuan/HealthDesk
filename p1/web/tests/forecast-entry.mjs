import {createApp,ref,h} from 'vue'
import {createI18n} from 'vue-i18n'
import {messages} from '../src/messages'
import Workbench from '../src/P4WeatherWorkbench.vue'
import {sample} from './forecast-fixture.mjs'
import '../src/base.css'
import '../src/app.css'
import '../src/v2.css'

const generation=ref(0)
window.lock=()=>generation.value++
const device=window.device={revision:0,weatherEnabled:true,networkPaused:false,autoLocate:false,notifyAlerts:false,
 city:'shenzhen',favorites:['beijing'],refresh:'manual',weatherRuntimeAvailable:false,locationRuntimeAvailable:false,alertRuntimeAvailable:false}
window.__TAURI_INTERNALS__={invoke:async(cmd,{change})=>{
 if(cmd!=='p4_device_settings')throw Error()
 if(change){
  const {expectedRevision,...values}=change
  if(expectedRevision!==device.revision)throw Error()
  Object.assign(device,values);device.revision++
 }
 return structuredClone(device)
}}
async function readForecast(city,rev){
 const f=window.nativePacket?structuredClone(window.nativePacket):sample(city,rev,Date.now())
 if(!window.nativePacket){
  const time=Math.floor(Date.now()/1000)
  f.alerts={source:'synthetic',scope:'city-point',receivedAt:time*1000,feed:{status:'reported',items:[
   {id:'demo',issuer:'Demo',description:'Drill',issued_at:time,starts_at:time,ends_at:time+40*86400,withdrawn:false,supersedes:null}
  ]}}
 }
 if(window.mismatch)f.city='shenzhen'
 if(window.hold)await new Promise(resolve=>window.release=resolve)
 return f
}
const compact=ref(false)
window.showSummary=()=>compact.value=true
createApp({render:()=>h(Workbench,{compact:compact.value,visible:true,token:'fixture',readGeneration:()=>generation.value,readForecast})})
 .use(createI18n({legacy:false,messages,locale:document.documentElement.lang})).mount('#root')
