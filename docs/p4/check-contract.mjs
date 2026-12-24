// Checks the E0 design plus explicitly adopted E1a error contracts, not product/transport/provider behavior.
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const read=(name)=>JSON.parse(readFileSync(new URL(name,import.meta.url),'utf8'))
function validateContract(c,a,existing){
 const errors=[]
 const check=(condition,message)=>{if(!condition)errors.push(message)}
 const unique=(items,key,label)=>check(new Set(items.map(key)).size===items.length,label+' duplicate')
 check(c.schemaVersion===1&&a.schemaVersion===1&&a.stage==='E0','schema/stage')
 check(c.quality.noProdRegistrationAtE0===true&&c.quality.noLiveData===true,'E0 must not enable product')
 unique(c.purposes,x=>x.id,'purpose')
 c.purposes.forEach(p=>{check(p.defaultEnabled===false,'purpose default must be disabled: '+p.id);check(c.scopeDomains.includes(p.scope),'unknown scope '+p.id);if(p.implementation==='reserved')check(p.sends.length===0,'reserved purpose has data');if(p.healthData)check(p.scope==='member'&&p.activation.includes('preview'),'health data gate')})
 check(c.pause.defaultPaused===false&&c.pause.semantics.includes('never creates'),'pause grant semantics')
 check(c.location.persistExactCoordinates===false&&c.location.defaultEnabled===false,'location privacy default')
 check(c.weather.products.every(x=>Number.isInteger(c.weather.ttlMinutes[x])&&c.weather.ttlMinutes[x]>0),'weather TTL')
 unique(c.weather.products,x=>x,'weather products')
 check(c.weather.memberLinkScope==='member','weather link scope')
 const states=new Set(c.job.states),terminal=new Set(c.job.terminal)
 unique(c.job.states,x=>x,'state')
 check(Object.keys(c.job.transitions).length===states.size,'transition completeness')
 for(const [from,to] of Object.entries(c.job.transitions)){
  check(states.has(from)&&to.every(x=>states.has(x)),'unknown transition')
  if(terminal.has(from))check(to.length===0,'terminal resurrected')
  unique(to,x=>x,'duplicate transition '+from)
 }
 check(['beforeTransport','beforePublication'].every(x=>c.job.revalidate.includes(x)),'revalidation positions')
 check(c.transport.aiRetries===0&&c.transport.redirects==='deny'&&c.transport.checkDnsAndConnectedPeer===true,'transport defaults')
 unique(c.providers,x=>x.id,'provider')
 for(const p of c.providers){
  check(p.defaultModel===null&&p.implementation==='unverified-preset','provider falsely verified '+p.id)
  if(p.base){
   const https=/^https:\/\/[a-z0-9.-]+(?::[0-9]+)?(?:\/[a-z0-9_./-]*)?$/i.test(p.base)
   const loopback=/^http:\/\/127\.0\.0\.1:[0-9]+(?:\/[a-z0-9_./-]*)?$/i.test(p.base)&&p.localTransportIsNotProofOfLocalInference===true
   check(https||loopback,'unapproved provider origin/format '+p.id)
  }
  check(p.protocols.every(x=>['chatCompletions','responses','messages'].includes(x)),'protocol '+p.id)
 }
 check(c.modelTest.noRealHealthData&&c.modelTest.confirmPotentialCharges&&c.modelTest.wholeStatusRequiresPassedInference&&!c.modelTest.autoFallback,'test boundary')
 check(c.evidence.computeNumbersNative===true&&c.evidence.requiresRevision===true&&c.evidence.failure==='renderNativeFactTableOnly','evidence boundary')
 const registryCodes=new Set(existing.codes.map(x=>x.code))
 const pattern=new RegExp(existing.conventions.codePattern)
 unique(c.proposedErrors,x=>x,'proposed errors')
 const adoptedA=c.registeredAtE1a??[]
 const adoptedC=c.registeredAtE1c??[]
 const permittedE1a=['ai.authorizationChanged','ai.cancelled','ai.permissionDenied','ai.timeout']
 const permittedE1c=['ai.incompatibleResponse','ai.networkUnavailable','ai.tlsInvalid']
 const adoptedE=c.registeredAtE3a1??[]
 const permittedE3a1=["ai.authenticationFailed", "ai.endpointNotFound", "ai.invalidParameters", "ai.modelUnavailable", "ai.quotaExceeded", "ai.rateLimited", "ai.requestRejected", "ai.serviceUnavailable"]
 check(adoptedE.length===0||JSON.stringify([...adoptedE].sort())===JSON.stringify(permittedE3a1),'unexpected E3a-1 registered set')
 const adoptedB=c.registeredAtE3b1??[]
 check(adoptedB.length===0||JSON.stringify(adoptedB)===JSON.stringify(['ai.evidenceRejected']),'unexpected E3b-1 registered set')
 const adopted=[...adoptedA,...adoptedC,...adoptedE,...adoptedB]
 unique(adopted,x=>x,'adopted errors')
 check(adoptedA.length===0||JSON.stringify([...adoptedA].sort())===JSON.stringify(permittedE1a),'unexpected E1a registered set')
 check(adoptedC.length===0||JSON.stringify([...adoptedC].sort())===JSON.stringify(permittedE1c),'unexpected E1c registered set')
 adopted.forEach(x=>check(c.proposedErrors.includes(x)&&registryCodes.has(x),'adopted error missing from registry '+x))
 c.proposedErrors.forEach(x=>{check(pattern.test(x),'invalid error '+x);check(!registryCodes.has(x)||adopted.includes(x),'existing error must not be repurposed '+x)})
 unique(a.cases,x=>x.id,'case ID');unique(a.cases,x=>x.slug,'case slug')
 const counts={N:22,W:14,M:16,A:23,U:6,I:4}
 for(const [prefix,count] of Object.entries(counts))for(let n=1;n<=count;n++){const id=prefix+String(n).padStart(2,'0');check(a.cases.some(x=>x.id===id),'missing '+id)}
 check(a.cases.length===Object.values(counts).reduce((x,y)=>x+y,0),'acceptance count')
 a.cases.forEach(x=>{check(x.status==='notRun','E0 false pass '+x.id);check(x.scenario&&x.expected,'empty acceptance '+x.id)})
 return errors
}
const c=read('p4-contract-v1.json'),a=read('p4-acceptance-v1.json'),registry=read('../error-codes.json')
assert.deepEqual(validateContract(c,a,registry),[])
const bad=structuredClone(c),badCases=structuredClone(a)
bad.purposes[0].defaultEnabled=true
bad.job.transitions.completed=['running']
bad.providers[0].base='http://bad.example/v1'
bad.proposedErrors.push(registry.codes[0].code)
badCases.cases[0].status='passed'
assert.equal(validateContract(bad,badCases,registry).length,5)
console.log('P4 design contract: '+c.purposes.length+' purposes, '+c.providers.length+' providers, '+c.job.states.length+' states, '+c.proposedErrors.length+' proposed codes ('+(c.registeredAtE1a??[]).length+' adopted at E1a, '+(c.registeredAtE1c??[]).length+' at E1c, '+(c.registeredAtE3a1??[]).length+' at E3a-1, '+(c.registeredAtE3b1??[]).length+' at E3b-1), '+a.cases.length+' cases; negative controls rejected: 5; no implementation asserted')
