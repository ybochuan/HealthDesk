import test from 'node:test'
import assert from 'node:assert/strict'
import {plans,daysUntil} from '../src/follow.ts'
const event=(action,due='',link='',plan='a')=>({edit:{plan,action,due,link,reason:'check'}})
test('deadlines use calendar days across leap days and DST',()=>{
 assert.equal(daysUntil('2024-02-28','2024-03-01'),2)
 assert.equal(daysUntil('2026-03-09','2026-03-08'),-1)
})
test('postpone, dismiss, restore, completion and loss of linked revision',()=>{
 const events=[event('create','2026-01-01'),event('postpone','2026-02-01'),event('dismiss')]
 assert.equal(plans(events,new Set())[0].state,'dismiss')
 events.push(event('restore'))
 assert.equal(plans(events,new Set())[0].due,'2026-02-01')
 events.push(event('finish','','r:0@1'))
 assert.equal(plans(events,new Set(['r:0@1']))[0].state,'finish')
 for(const links of [[],['r:0@3']])assert.equal(plans(events,new Set(links))[0].state,'review')
 events.push(event('restore'),event('create','2026-01-03','','b'))
 assert.deepEqual(plans(events,new Set()).map(p=>p.id),['b','a'])
})
