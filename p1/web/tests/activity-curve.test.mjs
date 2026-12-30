import test from 'node:test'
import assert from 'node:assert/strict'
import * as curves from '../src/activity-files.ts'
const points=[0,1,2,4,5].map((second,i)=>({
 time:'2026-01-01T00:00:0'+second+'Z',segment:i===4?1:0,
 speed:[2.5,0,undefined,4,5][i],hr:[100,110,undefined,90,120][i]
}))
test('pace uses positive m/s only, in min/km',()=>{
 assert.deepEqual(points.map(p=>curves.readMetric?.(p,'pace')),[1000/150,undefined,undefined,1000/240,1000/300])
})
test('time plot keeps isolated samples, separates gaps and segments',()=>{
 const plot=curves.plotMetric?.(points,'hr')
 assert.deepEqual(plot?.runs.map(run=>run.map(p=>[p.x,p.value])),[[[0,100],[0.2,110]],[[0.8,90]],[[1,120]]])
 assert.deepEqual(curves.plotMetric(points,'power').runs,[])
 assert.equal(curves.plotMetric([{...points[0],time:''}],'hr').runs.length,0)
 assert.equal(curves.plotMetric([points[0]],'hr').runs[0][0].x,0.5)
})
