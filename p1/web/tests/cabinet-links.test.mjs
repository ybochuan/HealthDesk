import test from 'node:test'
import assert from 'node:assert/strict'
import {parseLinkBook,visiblePairs,pairState} from '../src/cabinet-links.ts'
const catalog={choices:[{id:'lot',label:'Batch'}],doses:[{id:'dose',label:'Dose A'}],links:[
 {doseId:'dose',lotId:'lot',linked:false,revision:2}, {doseId:'unauthorized',lotId:'lot',linked:true,revision:1},
 {doseId:'dose',lotId:'missing',linked:true,revision:3}]}
test('reverse navigation requires both live endpoints, and never renders a tombstone',()=>{
 const b=parseLinkBook(catalog)
 assert.deepEqual(visiblePairs(b),[])
 assert.deepEqual(pairState(b,'dose','lot'),{linked:false,expected:2})
 assert.equal(pairState(b,'unauthorized','lot'),null)
})
test('unlinked visible endpoints start at revision zero; malformed transport does not invent a link',()=>{
 assert.deepEqual(pairState(parseLinkBook({...catalog,links:[] }),'dose','lot'),{linked:false,expected:0})
 assert.equal(parseLinkBook(true),null)
 assert.equal(parseLinkBook({...catalog,links:[{doseId:'dose',lotId:'lot',linked:'true',revision:1}]}),null)
 assert.equal(parseLinkBook({...catalog,choices:[...catalog.choices,...catalog.choices]}),null)
})
