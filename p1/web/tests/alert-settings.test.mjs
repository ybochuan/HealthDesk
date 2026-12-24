import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
import {stripTypeScriptTypes} from 'node:module'
import test from 'node:test'
import * as Vue from 'vue'
import {compile} from '@vue/compiler-dom'
import {presentError} from '../src/errors.ts'

const src=readFileSync(new URL('../src/Desk.vue',import.meta.url),'utf8')
const logic=stripTypeScriptTypes(src.slice(src.indexOf('const alertSettings='),src.indexOf('async function retryAlertSync'))+'\n'+src.slice(src.search(/(?:async )?function setAlert\(/),src.indexOf('async function previewAlert')))
const initial={enabled:true,inAppOnly:false,follow:true,routine:false,routineMode:'both',clock:'09:00',version:3}
function element(type,text=''){return {type,text,checked:false,children:[],parent:null}}
const view=Vue.createRenderer({
 createElement:element,createText:t=>element('#text',t),createComment:t=>element('#comment',t),
 patchProp(node,key,old,value){node[key]=value},insert(node,parent){node.parent=parent;parent.children.push(node)},
 remove(node){if(node.parent)node.parent.children=node.parent.children.filter(n=>n!==node)},
 setText(node,text){node.text=text},setElementText(node,text){node.text=text},parentNode:n=>n.parent,nextSibling:()=>null,
})
function mount(testId,mode){
 const controls=stripTypeScriptTypes(src.slice(src.indexOf('const alertControlFields='),src.indexOf('function saveSettingsDose')))
 const {alertControlFields,alertControlTests}=new Function(controls+';return {alertControlFields,alertControlTests}')()
 const rowId=Object.keys(alertControlTests).find(id=>alertControlTests[id]===testId)
 const markup=src.match(rowId?/<input[^>]+:data-test="alertControlTests\[row.id\]"[^>]*>/:testId==='mode'?/<input[^>]+name="routineMode"[^>]*>/:new RegExp('<input[^>]+data-test="'+testId+'"[^>]*>'))?.[0]
 assert.ok(markup)
 const render=new Function('Vue',compile(markup.replace('v-else-if=','v-if='),{mode:'function',prefixIdentifiers:true}).code)(Vue)
 let stored={...initial},requested=null
 async function invoke(name,{value}){
  if(name==='save_alerts'){
   requested=value
   if(mode==='reject')throw 'storage.failed'
   stored={...value,version:4}
   if(mode==='lost-reply')throw 'storage.failed'
   return {settings:{...stored},remindersSynced:true}
  }
  if(name==='read_alerts')return {...stored}
  throw new Error(name)
 }
 const setup=new Function('ref','invoke','props','emit','presentError','rowId','controls',logic+'\nalertSettings.value='+JSON.stringify(initial)+';return {t:key=>key,row:{id:rowId,labelKey:"time"},...controls,doseEditing:false,alertSettings,alertSaving,alertError,saveAlerts,setAlert,setClock,mode:\"wake\", ...(typeof setRoutineMode===\"function\"?{setRoutineMode}:{})}')
 const root=element('root')
 const app=view.createApp({setup:()=>setup(Vue.ref,invoke,{session:{token:'synthetic'}},()=>{},presentError,rowId,{alertControlFields,alertControlTests,isAlertToggle:id=>Object.hasOwn(alertControlFields,id)}),render})
 const vm=app.mount(root)
 const input=root.children[0]
 return {vm,input,get requested(){return requested},close:()=>app.unmount()}
}
async function change(input){
 input.checked=!input.checked
 await input.onChange({target:input,currentTarget:input})
 await new Promise(setImmediate)
 await Vue.nextTick()
}
for(const [testId,field] of [['alert-private','inAppOnly'],['alert-enabled','enabled'],['alert-follow','follow'],['alert-routine','routine']]){
 test(testId+' displays the confirmed state after a failed write',async()=>{
  const h=mount(testId,'reject')
  try{
   await change(h.input)
   assert.equal(h.requested[field],!initial[field])
   assert.equal(h.vm.alertSettings[field],initial[field])
   assert.equal(h.input.checked,initial[field])
   assert.notEqual(h.vm.alertError,'')
  }finally{h.close()}
 })
}
test('a successful write displays the saved privacy choice',async()=>{
 const h=mount('alert-private','success')
 try{await change(h.input);assert.equal(h.input.checked,true);assert.equal(h.vm.alertError,'')}
 finally{h.close()}
})
test('readback displays the stored choice if the write committed but its reply was lost',async()=>{
 const h=mount('alert-private','lost-reply')
 try{await change(h.input);assert.equal(h.vm.alertSettings.inAppOnly,true);assert.equal(h.input.checked,true)}
 finally{h.close()}
})

for(const [testId,rule] of [['alert-medication',null],['dose-toggle',{id:'mock',enabled:true}]])test(testId+' keeps its saved value after a rejected update',async()=>{
 const dose=readFileSync(new URL('../src/DoseReminders.vue',import.meta.url),'utf8')
 const helpers=stripTypeScriptTypes(dose.slice(dose.indexOf('async function remove('),dose.indexOf('</script>')))
 const markup=dose.match(new RegExp('<input[^>]+data-test="'+testId+'"[^>]*>'))[0]
 const render=new Function('Vue',compile(markup,{mode:'function',prefixIdentifiers:true}).code)(Vue)
 const root=element('root')
 const settings={medication:true,rules:rule?[rule]:[]}
 async function save(){return false}
 const setup=new Function('props','nextTick','r',helpers+'\nreturn {settings:props.settings,save:props.save,busy:false,draft:null,r,'+
  (helpers.includes('function setMedication(')?'setMedication,':'')+'}')
 const app=view.createApp({setup:()=>setup({settings,save},Vue.nextTick,rule),render})
 app.mount(root)
 try{
  await change(root.children[0])
  assert.equal(root.children[0].checked,true)
 }finally{app.unmount()}
})


test('a rejected time edit restores the saved time',async()=>{
 const h=mount('alert-clock','reject')
 try{
  h.input.value='12:10'
  await h.input.onChange({target:h.input,currentTarget:h.input})
  await new Promise(setImmediate)
  assert.equal(h.input.value,'09:00')
 }finally{h.close()}
})
test('a rejected reminder mode change restores the original radio',async()=>{
 const h=mount('mode','reject')
 try{
  const old={value:'both',checked:false}
  h.input.value='wake'
  h.input.checked=true
  h.input.closest=()=>({querySelectorAll:()=>[old,h.input]})
  await h.input.onChange({target:h.input,currentTarget:h.input})
  await new Promise(setImmediate)
  assert.equal(h.input.checked,false)
  assert.equal(old.checked,true)
 }finally{h.close()}
})
