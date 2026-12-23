import test from 'node:test'
import assert from 'node:assert/strict'
import {deviceDefaults,decodeDevicePreferences,writeDevicePreferences,devicePreferenceKey,decodeWorkspacePreferences,workspaceDefaults} from '../src/device-preferences.ts'
test('device preferences use a strict version and enumerated values, not record data',()=>{
 assert.deepEqual(decodeDevicePreferences(null),deviceDefaults)
 const prefs={...deviceDefaults,density:'compact',textScale:125,motion:'reduce',startPage:'calendar'}
 assert.deepEqual(decodeDevicePreferences(JSON.stringify(prefs)),prefs)
 for(const bad of [{...prefs,v:3},{...prefs,textScale:1000},{...prefs,startPage:'private'},{...prefs,memberId:'secret'}])assert.deepEqual(decodeDevicePreferences(JSON.stringify(bad)),deviceDefaults)
})
test('failed local persistence is not a confirmed preference',()=>{
 let raw=null
 const storage={setItem(key,value){assert.equal(key,devicePreferenceKey);raw=value},getItem(){return raw}}
 assert(writeDevicePreferences(storage,{...deviceDefaults,density:'compact'}))
 assert.equal(decodeDevicePreferences(raw).density,'compact')
 storage.setItem=()=>{throw Error('blocked')}
 assert.equal(writeDevicePreferences(storage,{...deviceDefaults,density:'compact'}),false)
})
test('member workspace state cannot accept cross-field or unknown card identifiers',()=>{
 assert.deepEqual(decodeWorkspacePreferences({...workspaceDefaults,revision:0}),{...workspaceDefaults,revision:0,navigation:null})
 for(const value of [{...workspaceDefaults,revision:1,view:'unknown'},{...workspaceDefaults,revision:1,cards:['bp','bp','temp','weight']},{...workspaceDefaults,revision:1,cards:['bp','pulse','weight','private']},{...workspaceDefaults,revision:-1}])assert.equal(decodeWorkspacePreferences(value),null)
})
