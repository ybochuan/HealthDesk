import {createApp,defineComponent,h,ref} from 'vue'
import {createI18n} from 'vue-i18n'
import SettingsCenter from '../../src/SettingsCenter.vue'
import P4WeatherServiceSettings from '../../src/P4WeatherServiceSettings.vue'
import {messages} from '../../src/messages'
import {applyPreviewAction,type WeatherPreviewAction,type WeatherServicePreview} from '../../src/weather-service-settings'
import '../../src/base.css'
import '../../src/v2.css'

// All objects are synthetic-only. No production IPC/health data is provided.
type Scenario='ready'|'quota'|'paused'|'disabled'|'expired'|'offline'|'license'|'unknown-legacy'|'revoked'|'no-city'|'invalid'
const scenarios:Scenario[]=['ready','quota','paused','disabled','expired','offline','license','unknown-legacy','revoked','no-city','invalid']
function makeFixture(s:Scenario,revision:number):WeatherServicePreview|unknown{
 const sample:WeatherServicePreview={
  schemaVersion:1,mode:'synthetic-preview',revision,now:'2026-01-01T00:05:00Z',
  preferences:{provider:'visual-crossing',city:'shenzhen',favorites:['beijing'],weatherEnabled:true,autoLocate:false,notifyAlerts:false,refresh:'manual'},
  networkPaused:false,service:{provider:'visual-crossing',city:'shenzhen',state:'available',checkedAt:'2026-01-01T00:03:00Z',retryAt:null},
  receipt:{provider:'visual-crossing',city:'shenzhen',sourceAt:'2026-01-01T00:00:00Z',receivedAt:'2026-01-01T00:02:00Z',expiresAt:'2026-01-01T00:17:00Z',attribution:'Fixture provider',licenseRevision:'fixture-license-r1'},
  publicCachePresent:true,legacyWeatherConfig:'recognized'
 }
 if(s==='quota'){sample.service.state='quota-exhausted';sample.service.retryAt='2026-01-01T01:00:00Z'}
 if(s==='paused')sample.networkPaused=true
 if(s==='disabled')sample.preferences.weatherEnabled=false
 if(s==='expired')sample.now='2026-01-01T00:17:00Z'
 if(s==='offline')sample.service.state='offline'
 if(s==='license')sample.service.state='awaiting-license'
 if(s==='unknown-legacy')sample.legacyWeatherConfig='unknown'
 if(s==='revoked')sample.service.state='permission-revoked'
 if(s==='no-city'){sample.preferences.city=null;sample.service.city=null;sample.receipt=null}
 if(s==='invalid')return {...sample,mode:'production'}
 return sample
}
const lang=document.documentElement.lang==='en'?'en':'zh',dark=document.documentElement.classList.contains('dark')
const Test=defineComponent({
 setup(){
  const model=ref<unknown>(makeFixture('ready',7)),scenario=ref<Scenario>('ready'),epoch=ref(1),events=ref<WeatherPreviewAction[]>([]),blocked=ref(0)
  let revision=7
  const caps={signedIn:true,familyReady:true,privateEntry:false,r3Candidate:false,programUpdates:false,referenceConfigured:false,p4SettingsCandidate:true}
  const change=(s:Scenario)=>{scenario.value=s;epoch.value++;model.value=makeFixture(s,++revision)}
  function accept(action:WeatherPreviewAction){
   events.value.push(action)
   const next=applyPreviewAction(model.value,action,epoch.value)
   if(next){model.value=next;revision=Math.max(revision,next.revision)}
   else blocked.value++
  }
  return ()=>h('div',{style:'height:100dvh;display:flex;flex-direction:column;overflow:hidden;min-width:0'},[
   h('div',{style:'display:flex;gap:8px;flex-wrap:wrap;align-items:center;padding:4px 8px;background:var(--sub)',class:'fixture-controls'},[
    h('label',{style:'display:flex;gap:5px;align-items:center'},[lang==='zh'?'合成场景':'Synthetic scenario',h('select',{'data-test':'fixture-scenario',value:scenario.value,onChange:(e:Event)=>change((e.target as HTMLSelectElement).value as Scenario)},scenarios.map(x=>h('option',{value:x},x)))]),
    h('button',{'data-test':'fixture-epoch',onClick:()=>epoch.value++},lang==='zh'?'模拟会话变更':'Simulate context change'),
    h('output',{'data-test':'fixture-events',hidden:true},JSON.stringify(events.value)),
    h('output',{'data-test':'fixture-blocked',hidden:true},String(blocked.value)),
    h('output',{'data-test':'fixture-model',hidden:true},JSON.stringify(model.value))
   ]),
   h('div',{style:'min-height:0;flex:1;overflow:hidden'},[h(SettingsCenter,{
    capabilities:caps,contextEpoch:epoch.value,initialSection:'weather',theme:dark?'dark':'light',compact:true
   },{
    'row-extra':({row}:{row:{id:string}})=>row.id==='weather.preferences'?h(P4WeatherServiceSettings,{preview:model.value,lang,contextEpoch:epoch.value,onPreviewAction:accept}):undefined
   })])
  ])
 }
})
createApp(Test).use(createI18n({legacy:false,locale:lang,fallbackLocale:'zh',messages})).mount('#root')
