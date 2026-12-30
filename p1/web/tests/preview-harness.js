import 'tdesign-vue-next/es/style/index.css'
import '/src/base.css'
import '/src/app.css'
import '/src/v2.css'
import ActivityPage from '/src/ActivityPage.vue'
import ActivityOverview from '/src/ActivityOverview.vue'
import {messages} from '/src/messages.ts'
import {createApp} from 'vue'
import {createI18n} from 'vue-i18n'
document.documentElement.className=location.hash.slice(1)
document.documentElement.setAttribute('theme-mode',location.hash.slice(1)||'light')
const date='2026-11-01'
const wall={date,time:'01:30',zone:'America/New_York'}
const row={kind:'run',intensity:'unknown',distance:'1.2',steps:'',note:'',midnights:[],
 start:{...wall,offset:-240},end:{...wall,offset:-300}}
const events=[{at:'2026-11-01T06:31:00Z',edit:{id:'example',operation:'one',expected:0,action:'tcxImport',reason:'batch',row},
 tcx:{file:'sample.tcx',index:1,sport:'Running',device:'Synthetic',id:'A',
 laps:[{start:'2026-11-01T01:30:00-04:00',seconds:'3600',metres:'1200',steps:''}]}}]
function mount(component,props,id){
 createApp(component,props).use(createI18n({legacy:false,locale:location.search.slice(1),messages})).mount(id)
}
mount(ActivityPage,{date,events,member:'Synthetic',fromCalendar:false,token:'fixture',refresh:async()=>true},'#root')
mount(ActivityOverview,{date,events:[],sleeps:[],name:'Synthetic',role:'self'},'#overview')
