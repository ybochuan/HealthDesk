import test from 'node:test'
import assert from 'node:assert/strict'
import {defaultNavigation,decodeNavigation,visibleNavigation} from '../src/navigation-preferences.ts'
import {decodeDevicePreferences,deviceDefaults,decodeWorkspacePreferences,workspaceDefaults} from '../src/device-preferences.ts'
test('navigation exact allowlist, no duplicate or hidden overview, candidate filter and search recovery',()=>{
 const nav=defaultNavigation()
 assert.equal(nav.order.length,18)
 for(const invalid of [{order:nav.order.slice(1),hidden:[]},{order:[...nav.order.slice(0,-1),'overview'],hidden:[]},{...nav,hidden:['overview']},{...nav,hidden:['private']},{...nav,hidden:['sleep','sleep']}])assert.equal(decodeNavigation(invalid),null)
 const custom={order:[...nav.order.slice(1),nav.order[0]],hidden:['sleep','r3Inbox']}
 assert.deepEqual(decodeNavigation(custom),custom)
 assert(!visibleNavigation(custom,false).includes('r3Inbox'))
 assert(!visibleNavigation(custom,true).includes('sleep'))
 assert(visibleNavigation(custom,true,true).includes('sleep'))
 assert.equal(visibleNavigation(custom,true).at(-1),'overview')
})
test('old device settings migrate with window remember off, old workspace responses cannot pretend navigation is saved',()=>{
 const old={v:1,density:'compact',textScale:125,motion:'reduce',startPage:'history'}
 assert.deepEqual(decodeDevicePreferences(JSON.stringify(old)),{...deviceDefaults,density:'compact',textScale:125,motion:'reduce',startPage:'history',restoreWindow:false})
 assert.equal(decodeWorkspacePreferences({...workspaceDefaults,revision:1}).navigation,null)
 const nav=defaultNavigation()
 assert.deepEqual(decodeWorkspacePreferences({...workspaceDefaults,revision:1,navigation:nav}).navigation,nav)
 assert.equal(decodeWorkspacePreferences({...workspaceDefaults,revision:1,navigation:{order:[],hidden:[]}}),null)
})
