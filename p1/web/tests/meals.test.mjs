import test from 'node:test'
import assert from 'node:assert/strict'
import {timing,copyRow,parseTags,validRow,similar,statistics,project,useTemplate,kinds} from '../src/meals.ts'
import messages from '../src/meal-messages.ts'
import {calendarIndex} from '../src/calendar.ts'
const now='2026-01-02T12:00'
const row=()=>({kind:'dinner',name:null,meal:{...timing('2025-12-31T23:45'),end:'2026-01-01T00:30'},foods:[{name:'Synthetic',drink:false,amount:null,unit:''},{name:'Water',drink:true,amount:'0.00',unit:'mL'}],source:'Home',note:'',tags:[]})
const rev=(id,action,r=null)=>({food:{id,action,row:r}})
test('C3 midnight is counted once and assignment can move the entry',()=>{
 const r=row()
 assert.ok(validRow(r,now))
 const events=[rev('m','create',r)]
 const stats=()=>statistics(project(events),'2026-01-01',7)
 assert.equal(stats().days.at(-2).times[0],'23:45')
 assert.equal(stats().days.at(-1).times.length,0)
 const changed=copyRow(r)
 changed.meal.day='2026-01-01'
 events.push(rev('m','edit',changed))
 assert.equal(stats().logged,1)
 assert.equal(stats().drinks,1)
 assert.equal(stats().days.at(-1).times[0],'23:45')
 events.push(rev('m','void'))
 assert.equal(stats().count,0)
 events.push(rev('m','restore'))
 assert.equal(stats().count,1)
})
test('C3 blank portions, zero, precision, dates and tag separators',()=>{
 const r=row()
 assert.ok(validRow(r,now))
 assert.equal(r.foods[0].amount,null)
 for(const amount of ['-1','2e2','0.1234567','1.','']){r.foods[1].amount=amount;assert.ok(!validRow(r,now))}
 r.foods[1].amount='1.250000'
 assert.ok(validRow(r,now))
 r.meal.end='2025-12-31T22:00'
 assert.ok(!validRow(r,now))
 assert.deepEqual(parseTags(' A, B，A,  '),['A','B'])
 for(const k of kinds)assert.equal(messages['meal_'+k].length,2)
})
test('C3 versioned template values stay independent and duplicate warning uses time, meal and names',()=>{
 const source={...row(),meal:null,name:'Lunch set'}
 const template=project([rev('t','create',source)])[0]
 const entry=useTemplate(template,now)
 assert.deepEqual(entry.meal.origin,{id:'t',revision:1})
 assert.deepEqual(entry.meal.links,[])
 source.foods[0].name='Updated'
 assert.equal(entry.foods[0].name,'Synthetic')
 const items=project([rev('a','create',entry)])
 const copy=copyRow(entry)
 copy.foods.reverse()
 assert.ok(similar(items,copy))
 copy.kind='snack'
 assert.ok(!similar(items,copy))
 assert.equal(statistics([template],now.slice(0,10),7).count,0)
})
test('C3 calendar filters by assigned day and source',()=>{
 const data={entries:[],changes:[],events:[],reports:[],meals:[{id:'a',date:'2026-01-01',time:'23:45',kind:'dinner'}]}
 assert.equal(calendarIndex(data,'meals','manual').get('2026-01-01')[0].meal.id,'a')
 assert.equal(calendarIndex(data,'meals','CSV').size,0)
 assert.equal(calendarIndex(data,'oralHealth','manual').size,0)
})
