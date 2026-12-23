import {createApp,defineComponent,h,nextTick,ref} from 'vue'
import {createI18n} from 'vue-i18n'
import {messages} from '../../src/messages'
import SettingsCenter from '../../src/SettingsCenter.vue'
import type {SettingCapability,SettingSectionId} from '../../src/settings-registry'
import '../../src/base.css'
import '../../src/v2.css'
const qs=new URLSearchParams(location.search)
const lang=ref(qs.get('lang')==='en'?'en':'zh')
const dark=qs.get('theme')==='dark'
document.documentElement.classList.toggle('dark',dark)
document.documentElement.setAttribute('theme-mode',dark?'dark':'light')
document.documentElement.lang=lang.value==='zh'?'zh-CN':'en'
const defaultCaps:SettingCapability={signedIn:true,familyReady:false,privateEntry:false,r3Candidate:false,programUpdates:false,referenceConfigured:false}
const Test=defineComponent({
 setup(){
  const capabilities=ref({...defaultCaps}),epoch=ref(0),open=ref(true),initialSection=ref<SettingSectionId>('appearance'),calls=ref<string[]>([]),back=ref<HTMLButtonElement>()
  const reOpen=()=>{open.value=true;epoch.value++}
  const close=()=>{open.value=false;nextTick(()=>back.value?.focus())}
  return ()=>h('div',{style:'height:100dvh;display:flex;flex-direction:column;min-width:0;overflow:hidden'},[
    h('div',{style:'flex:none;display:flex;gap:5px;flex-wrap:wrap;align-items:center;padding:3px 8px',class:'fixture-controls'},[
      h('button',{ref:back,'data-test':'fixture-open',onClick:reOpen},'Open fixture'),
      h('button',{'data-test':'fixture-epoch',onClick:()=>epoch.value++},'Change session'),
      h('button',{'data-test':'fixture-capability',onClick:()=>{capabilities.value={...capabilities.value,programUpdates:!capabilities.value.programUpdates,privateEntry:!capabilities.value.privateEntry}}},'Toggle capability'),
      h('button',{'data-test':'fixture-signout',onClick:()=>{capabilities.value={...defaultCaps,signedIn:false};epoch.value++}},'Sign out'),
      h('output',{'data-test':'fixture-calls'},calls.value.join(','))
    ]),
    open.value?h('div',{style:'min-height:0;flex:1;overflow:hidden'},[h(SettingsCenter,{
     capabilities:capabilities.value,contextEpoch:epoch.value,initialSection:initialSection.value,
     theme:dark?'dark':'light',connectedTargets:['reference.browse','notifications.preview','update.check'],
     onBack:close,onOpenExisting:(id:string)=>calls.value.push(id)
    })]):h('p','Closed')
  ])
 }
})
createApp(Test).use(createI18n({legacy:false,locale:lang.value,fallbackLocale:'zh',messages})).mount('#root')
