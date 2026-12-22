import test from 'node:test'
import assert from 'node:assert/strict'
import {nameIssue, memberDisplayName, transitionArgs, editArgs, sameMenu, originKey} from '../src/family-members.ts'
const me={id:'one',name:'Lin',label:'Home',role:'selfRole',revision:1,state:'active',profileAvailable:true,creationOrigin:'registration'}
const second={...me,id:'two',name:'LIN',label:'Away',role:'child',revision:7,profileAvailable:true,creationOrigin:'manual'}
const retired={...second,id:'three',label:'Old',state:'archived'}
const family={accountId:'house',selfMemberId:'one',token:'menu',members:[me,second,retired]}
test('names are display-only; same-name tags are explicit, including archived members',()=>{
 assert.equal(nameIssue(family.members,' lin ','','two'),'memberSameNameHint')
 assert.equal(nameIssue(family.members,'Lin',' oLd ','two'),'memberSameNameHint')
 assert.equal(nameIssue(family.members,'Lin','School','two'),null)
 assert.equal(nameIssue([{...me,label:''}],'LIN','School'),'memberSameNameHint')
 assert.equal(nameIssue(family.members,'Li\nn','School'),'errMemberNameInvalid')
 assert.equal(memberDisplayName(second),'LIN · Away')
 assert.equal(memberDisplayName({...second,label:''}),'LIN')
})
test('edit and transition bind stable ID and explicit revision; archived/self are guarded',()=>{
 assert.deepEqual(editArgs(family,second,{name:' LIN ',label:'School',role:'child'}),{token:'menu',id:'two',expectedRevision:7,name:'LIN',label:'School',role:'child'})
 assert.equal(editArgs(family,retired,{name:'LIN',label:'Old',role:'otherRole'}),null)
 assert.equal(editArgs(family,me,{name:'Other',label:'Home',role:'child'}),null)
 assert.equal(editArgs(family,second,{name:'LIN',label:'Away',role:'selfRole'}),null)
 assert.equal(transitionArgs(family,me,true),null)
 assert.equal(transitionArgs(family,retired,true),null)
 assert.deepEqual(transitionArgs(family,retired,false),{token:'menu',id:'three',expectedRevision:7,archived:false})
 assert.equal(transitionArgs(family,{...second,state:'broken'},true),null)
})
test('UI contexts distinguish account and rotating menu token; origin is not a relationship',()=>{
 assert.equal(sameMenu(family,{...family}),true)
 assert.equal(sameMenu(family,{...family,accountId:'another'}),false)
 assert.equal(sameMenu(family,{...family,token:'next'}),false)
 assert.equal(sameMenu(family,null),false)
 assert.equal(originKey('restore'),'restoreCopy')
 assert.equal(originKey('registration'),'memberRegistered')
})
test('confirming a report or spreadsheet shows the exact same-name target; Visit export keeps the ordinary name',async()=>{
 const {readFile}=await import('node:fs/promises')
 const desk=await readFile(new URL('../src/Desk.vue',import.meta.url),'utf8')
 for(const [type,attr] of [['Reports','profile'],['SheetImport','member'],['FollowUps','member'],['MemberRecordsPage','member'],['SleepPage','member'],['ActivityPage','member']]){
  const nodes=desk.match(new RegExp('<'+type+'\\b[^>]*','g'))??[]
  assert(nodes.length>0)
  for(const tag of nodes)assert(tag.includes(':'+attr+'="memberDisplayName(member)"'),type+' confirmation must distinguish names')
 }
 assert.match(desk,/<Visit\b[^>]+:member="member.name"/)
})
test('only current, matching native member can open/reopen a profile; stale labels never enter the desk',async()=>{
 const {sessionMember}=await import('../src/family-members.ts')
 const current={...second,name:'Renamed',revision:8}
 assert.equal(sessionMember({profile:'two',member:current},second.id),current)
 for(const s of [{profile:'two'},{profile:'two',member:me},{profile:'one',member:current},{profile:'two',member:{...current,state:'archived'}},{profile:'two',member:{...current,revision:0}}])
  assert.equal(sessionMember(s,'two'),null)
})
