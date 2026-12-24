import test from 'node:test'
import assert from 'node:assert/strict'
import {chartHostSize} from '../src/chart-host.ts'
test('chart host uses actual positive current dimensions, not previous SVG size',()=>{
 const host={clientWidth:791,clientHeight:195}
 assert.deepEqual(chartHostSize(host),{width:791,height:195})
 host.clientWidth=611
 assert.deepEqual(chartHostSize(host),{width:611,height:195})
})
test('hidden settings workbench cannot initialize a zero-sized chart',()=>{
 assert.equal(chartHostSize(null),null)
 assert.equal(chartHostSize({clientWidth:0,clientHeight:195}),null)
 assert.equal(chartHostSize({clientWidth:611,clientHeight:0}),null)
 assert.equal(chartHostSize({clientWidth:NaN,clientHeight:195}),null)
})
