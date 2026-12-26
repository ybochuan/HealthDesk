import test from 'node:test'
import assert from 'node:assert/strict'
const api=await import('../src/weather-service-settings.ts').catch(e=>{if(e.code==='ERR_MODULE_NOT_FOUND'&&e.url?.endsWith('/src/weather-service-settings.ts'))return {};throw e})
const missing=()=>assert.fail('weather-service-settings implementation is missing')
const {parseWeatherServicePreview=missing,projectWeatherServiceSettings=missing,requestPreviewAction=missing,beginPreviewConfirmation=missing,confirmPreviewAction=missing,applyPreviewAction=missing}=api
const sample=()=>({
 schemaVersion:1,mode:'synthetic-preview',revision:7,now:'2026-01-01T00:05:00Z',
 preferences:{provider:'visual-crossing',city:'shenzhen',favorites:['beijing'],weatherEnabled:true,autoLocate:false,notifyAlerts:false,refresh:'manual'},
 networkPaused:false,
 service:{provider:'visual-crossing',city:'shenzhen',state:'available',checkedAt:'2026-01-01T00:03:00Z',retryAt:null},
 receipt:{provider:'visual-crossing',city:'shenzhen',sourceAt:'2026-01-01T00:00:00Z',receivedAt:'2026-01-01T00:02:00Z',expiresAt:'2026-01-01T00:17:00Z',attribution:'Fixture provider',licenseRevision:'fixture-license-r1'},
 publicCachePresent:true,legacyWeatherConfig:'recognized'
})
const prefs=()=>sample().preferences

test('only the exact synthetic view contract is accepted; ignored unknown identity/credential fields cannot leak',()=>{
 const parsed=parseWeatherServicePreview(sample())
 assert.deepEqual(parsed,sample())
 for(const alter of [r=>r.mode='production',r=>r.schemaVersion=2,r=>r.revision=-1,r=>r.preferences.provider='unreviewed',r=>r.preferences.city='unknown',r=>r.preferences.favorites=['beijing','beijing'],r=>r.preferences.weatherEnabled='true',r=>r.providerHost='fixture.invalid',r=>r.preferences.apiKey='fixture-only',r=>r.memberId='synthetic-forbidden',r=>r.service.state='connected',r=>r.service.provider='qweather',r=>r.service.quotaRemaining=500,r=>r.receipt.provider='qweather',r=>r.receipt.city='beijing',r=>r.publicCachePresent=false,r=>r.receipt.sourceAt='2026-01-01T00:04:00Z',r=>r.receipt.expiresAt='2026-01-01T00:01:00Z',r=>r.now='2026-02-31T00:00:00Z']){
  const invalid=sample();alter(invalid);assert.equal(parseWeatherServicePreview(invalid),null)
  const projected=projectWeatherServiceSettings(invalid,prefs())
  assert.equal(projected.status,'invalid');assert.equal(projected.receipt,null);assert.equal(projected.canSave,false)
 }
 const original=sample();const copy=parseWeatherServicePreview(original)
 copy.preferences.favorites.push('shenzhen');assert.deepEqual(original.preferences.favorites,['beijing'])
})
test('strict scope and status precedence keep paused, disabled, quota and offline distinct; sample is never live',()=>{
 const ready=projectWeatherServiceSettings(sample(),prefs())
 assert.equal(ready.status,'available');assert.equal(ready.receipt.freshness,'sample-only');assert.equal(ready.actualAuthorization,false)
 for(const state of ['not-connected','awaiting-license','offline','quota-exhausted','rate-limited','circuit-open','source-unavailable','permission-revoked']){
  const v=sample();v.service.state=state
  assert.equal(projectWeatherServiceSettings(v,v.preferences).status,state)
  assert.notEqual(projectWeatherServiceSettings(v,v.preferences).receipt?.freshness,'live')
 }
 const paused=sample();paused.networkPaused=true;assert.equal(projectWeatherServiceSettings(paused,paused.preferences).status,'paused')
 const disabled=sample();disabled.preferences.weatherEnabled=false;assert.equal(projectWeatherServiceSettings(disabled,disabled.preferences).status,'disabled')
 const nocity=sample();nocity.preferences.city=null;nocity.service.city=null;nocity.receipt=null
 assert.equal(projectWeatherServiceSettings(nocity,nocity.preferences).status,'no-city')
 const expired=sample();expired.now=expired.receipt.expiresAt
 assert.equal(projectWeatherServiceSettings(expired,expired.preferences).receipt.freshness,'expired')
})
test('selecting an unsaved provider or city immediately hides old source facts and prohibits check',()=>{
 const model=sample(); const other={...prefs(),provider:'qweather'}
 const projected=projectWeatherServiceSettings(model,other)
 assert.equal(projected.status,'unsaved'); assert.equal(projected.receipt,null);assert.equal(projected.checkedAt,null);assert.equal(projected.retryAt,null)
 assert.equal(projected.canCheck,false);assert.equal(projected.canSave,true)
 assert.equal(requestPreviewAction(model,other,12,'check-service'),null)
 const move={...prefs(),city:'beijing'}
 assert.equal(projectWeatherServiceSettings(model,move).receipt,null)
})
test('save preference only and source change invalidates candidate state; no lookup or automatic fallback',()=>{
 const model=sample(); const draft={...prefs(),provider:'weatherapi',refresh:'m30',autoLocate:true}
 const action=requestPreviewAction(model,draft,12,'save-preferences')
 assert.deepEqual(action,{mode:'synthetic-preview',kind:'save-preferences',expectedRevision:7,contextEpoch:12,preferences:draft})
 const accepted=applyPreviewAction(model,action,12)
 assert.equal(accepted.revision,8);assert.equal(accepted.preferences.provider,'weatherapi')
 assert.equal(accepted.preferences.refresh,'m30');assert.equal(accepted.service.state,'not-connected');assert.equal(accepted.service.provider,'weatherapi');assert.equal(accepted.service.checkedAt,null);assert.equal(accepted.receipt,null)
 assert.equal(accepted.legacyWeatherConfig,'recognized');assert.equal(accepted.publicCachePresent,true)
 assert.equal(applyPreviewAction(model,action,13),null)
 assert.equal(applyPreviewAction(accepted,action,12),null)
 assert.equal(applyPreviewAction(model,{...action,providerKey:'fixture-forbidden'},12),null)
 const original=sample(); assert.equal(requestPreviewAction(original,original.preferences,12,'save-preferences'),null)
})
test('simulated connection check is read-only even if service is blocked or quota exhausted',()=>{
 const model=sample(); model.service.state='quota-exhausted'; model.service.retryAt='2026-01-01T01:00:00Z'
 const action=requestPreviewAction(model,model.preferences,1,'check-service')
 assert.deepEqual(action,{mode:'synthetic-preview',kind:'check-service',expectedRevision:7,contextEpoch:1})
 assert.deepEqual(applyPreviewAction(model,action,1),model)
 assert.equal(projectWeatherServiceSettings(model,model.preferences).retryAt,model.service.retryAt)
 const paused=sample();paused.networkPaused=true
 assert.deepEqual(applyPreviewAction(paused,requestPreviewAction(paused,paused.preferences,1,'check-service'),1),paused)
})
test('public cache and exact known legacy cleanup require fresh scoped confirmation; no history or AI target can be proposed',()=>{
 const model=sample(),epoch=2,draft=model.preferences
 const c=beginPreviewConfirmation(model,draft,epoch,'clear-public-cache')
 assert.equal(c.kind,'clear-public-cache')
 assert.equal(confirmPreviewAction(model,draft,3,c),null)
 assert.equal(confirmPreviewAction({...model,revision:8},draft,epoch,c),null)
 assert.equal(confirmPreviewAction(model,{...draft,city:'beijing'},epoch,c),null)
 assert.equal(requestPreviewAction(model,draft,epoch,'clear-public-cache'),null)
 const action=confirmPreviewAction(model,draft,epoch,c)
 assert.deepEqual(applyPreviewAction(model,action,epoch),{...model,revision:8,publicCachePresent:false,receipt:null})
 assert.equal(applyPreviewAction(model,{...action,kind:'clear-health-archive'},epoch),null)
 const legacy=beginPreviewConfirmation(model,draft,epoch,'clear-known-legacy-weather')
 const result=applyPreviewAction(model,confirmPreviewAction(model,draft,epoch,legacy),epoch)
 assert.deepEqual(result,{...model,revision:8,legacyWeatherConfig:'none'})
 const unknown={...model,legacyWeatherConfig:'unknown'}
 assert.equal(beginPreviewConfirmation(unknown,draft,epoch,'clear-known-legacy-weather'),null)
 assert.equal(beginPreviewConfirmation(model,draft,epoch,'clear-ai-key'),null)
 assert.equal(applyPreviewAction(model,{mode:'synthetic-preview',kind:'clear-known-legacy-weather',expectedRevision:7,contextEpoch:epoch},epoch),null)
})

test('revoked or unknown licence state never presents an old run cache, even while global pause masks the status',()=>{
 for(const state of ['permission-revoked','awaiting-license']){const r=sample();r.service.state=state;assert.equal(projectWeatherServiceSettings(r,r.preferences).receipt,null);r.networkPaused=true;assert.equal(projectWeatherServiceSettings(r,r.preferences).receipt,null)}
})
