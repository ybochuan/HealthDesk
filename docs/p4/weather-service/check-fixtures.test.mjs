import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';

const here = new URL('./', import.meta.url);
const load = (path) => JSON.parse(fs.readFileSync(new URL(path, here), 'utf8'));
const clone = (value) => structuredClone(value);

async function suite() {
  try {
    return await import('./validate-fixtures.mjs');
  } catch (error) {
    if (error.code === 'ERR_MODULE_NOT_FOUND') assert.fail('W-S0-C fixture validator not implemented');
    throw error;
  }
}

test('checked-in files freeze the complete registry, contract, policy cases and WA ledger', () => {
  for (const path of ['policy-v1.json','fixtures/wire-v1.json','fixtures/policy-v1-cases.json','acceptance-v1.json']) {
    assert.ok(fs.existsSync(new URL(path, here)), 'missing reviewable fixture ' + path);
  }
});

test('strict registry contains five providers x all five products, all production rights pending or denied', async () => {
  const { validateRegistry } = await suite();
  const registry = load('policy-v1.json');
  const result = validateRegistry(registry);
  assert.deepEqual(result, {providers: 5, products: 25, permitted: 0});
});

test('registry rejects wrong version, unknown fields and duplicate source/product IDs', async () => {
  const { validateRegistry } = await suite();
  const registry = load('policy-v1.json');
  const changed = [
    x => x.schemaVersion = 2,
    x => x.providers[0].accountKey = 'fixture-should-not-be-allowed',
    x => x.providers[1].providerId = x.providers[0].providerId,
    x => x.providers[0].products[1].product = x.providers[0].products[0].product,
    x => x.providers[0].products.pop(),
    x => x.providers[0].products[0].scopeAny = true
  ];
  for (const change of changed) {
    const copy = clone(registry);
    change(copy);
    assert.throws(() => validateRegistry(copy), /registry/);
  }
});

test('registry cannot elevate public guidance, unknown cost or family recovery to production permission', async () => {
  const { validateRegistry } = await suite();
  const registry = load('policy-v1.json');
  const changes = [
    x => x.providers[0].products[0].capabilities.display = 'allow',
    x => x.providers[0].products[0].capabilities.archiveNew = 'allow',
    x => x.providers[0].products[0].capabilities.authorizedFamilyRestore = 'allow',
    x => x.providers[0].products[0].capabilities.rawRedistribution = 'pending',
    x => x.providers[0].products[0].cost.hardCapVerified = true,
    x => x.providers[0].products[0].ttl.approvedMaxSeconds = 1800,
    x => x.providers[0].products[0].source.evidenceDigest = 'already-approved',
    x => x.providers[0].products[0].capabilities.privateBackup = 'maybe'
  ];
  for(const change of changes){
    const copy=clone(registry);
    change(copy);
    assert.throws(() => validateRegistry(copy), /registry/);
  }
});

test('wire requests and response fixtures strictly cover positive current, nulls, wrong version, unknown fields, duplicate keys and privacy', async () => {
  const {validateWireSet} = await suite();
  const result = validateWireSet(load('fixtures/wire-v1.json'));
  assert.ok(result.requestAccept >= 2);
  assert.ok(result.requestReject >= 10);
  assert.ok(result.responseAccept >= 2);
  assert.ok(result.responseReject >= 10);
  assert.ok(result.errorAccept >= 2);
  assert.ok(result.errorReject >= 3);
});

test('wire validator detects tampered expectations and fixture identifiers rather than trusting labels', async () => {
  const {validateWireSet} = await suite();
  const wire = load('fixtures/wire-v1.json');
  for(const mutate of [
    x => x.requests[0].expected='reject',
    x => x.responses[0].message.source.expiresAt='2026-01-01T00:01:00Z',
    x => x.requests[1].id=x.requests[0].id,
    x => x.requests[0].message.memberId='synthetic-member-forbidden'
  ]) {
    const altered=clone(wire); mutate(altered);
    assert.throws(()=>validateWireSet(altered), /fixture|wire/);
  }
});

test('policy scenario oracle separates budget, source time, request and member scope, archive and encrypted restore/export', async () => {
  const {validatePolicyCases} = await suite();
  const result = validatePolicyCases(load('fixtures/policy-v1-cases.json'));
  for (const required of ['default-deny','quota','stale','scope','w12','backup','export']) {
    assert.ok(result.groups.includes(required), 'missing policy family ' + required);
  }
  assert.ok(result.accept >= 5);
  assert.ok(result.reject >= 12);
});

test('policy assertions fail for a wrongly accepted stale, scope, quota or one-use W12 case', async () => {
  const {validatePolicyCases} = await suite();
  const cases=load('fixtures/policy-v1-cases.json');
  for(const group of ['quota','stale','scope','w12']) {
    const altered=clone(cases);
    const target=altered.cases.find(x=>x.group===group && x.expected==='reject');
    assert.ok(target,group); target.expected='accept';
    assert.throws(()=>validatePolicyCases(altered), /policy fixture/);
  }
});

test('WA01..WA36 ledger remains all not-run/synthetic-ready, independent actual acceptance never inferred', async () => {
  const {validateLedger, validateWireSet, validatePolicyCases} = await suite();
  const wire=load('fixtures/wire-v1.json'), cases=load('fixtures/policy-v1-cases.json');
  validateWireSet(wire); validatePolicyCases(cases);
  const ledger=load('acceptance-v1.json');
  const result=validateLedger(ledger,wire,cases);
  assert.equal(result.total,36);
  assert.equal(result.executed,0);
  assert.equal(result.notRun + result.syntheticReady,36);
  assert.ok(result.syntheticReady>0 && result.notRun>0);
  for(const mutate of [
    x=>x.items[0].status='passed',
    x=>x.items[0].wa='WA99',
    x=>x.items.pop(),
    x=>x.items[0].fixtures=['nonexistent'],
    x=>x.items.find(y=>y.status==='not-run').fixtures=['valid-current']
  ]){
    const altered=clone(ledger); mutate(altered);
    assert.throws(()=>validateLedger(altered,wire,cases), /ledger/);
  }
});

test('private core-only backup never depends on undefined weather attribution or expired provider contract', async () => {
  const {validatePolicyCases} = await suite();
  const cases=load('fixtures/policy-v1-cases.json');
  const extra=clone(cases);
  extra.cases.push({
    id:'healthonly-no-weather-attribution-required-extra',group:'backup',expected:'accept',
    overrides:{operation:'healthOnlyBackup',rights:{privateBackup:'pending'},policy:{leaseUntil:'2026-01-01T00:04:00Z'},transfer:{scope:'health-only',explicitPartial:true,attributionPreserved:false}}
  });
  assert.equal(validatePolicyCases(extra).accept,validatePolicyCases(cases).accept+1);
});
test('raw request whitespace cannot evade documented 4KiB input bound', async () => {
  const {validateWireSet}=await suite();
  const wire=load('fixtures/wire-v1.json');
  wire.requests.push({id:'raw-request-oversized',expected:'reject',rawJson:' '.repeat(4097)+JSON.stringify(wire.requests[0].message)});
  validateWireSet(wire);
});
test('provider service identity cannot switch to another provider credential mode', async () => {
  const {validateRegistry}=await suite();
  const registry=load('policy-v1.json');
  registry.providers[0].credentialMode='operator-project-key';
  assert.throws(()=>validateRegistry(registry),/registry/);
});
test('ledger phase assignments cannot drift from WA-number ranges', async () => {
  const {validateLedger}=await suite();
  const ledger=load('acceptance-v1.json');
  ledger.items[0].stage='WA5';
  assert.throws(()=>validateLedger(ledger,load('fixtures/wire-v1.json'),load('fixtures/policy-v1-cases.json')),/ledger/);
});

test('S0 integration: nullable temperature with humidity is valid, but two absent values are not', async () => {
  const {validateWireSet}=await suite();
  const wire=load('fixtures/wire-v1.json');
  const positive=clone(wire.responses[0].message);
  positive.values={temperatureC:null,relativeHumidityPct:55};
  const missing=clone(positive);missing.values.relativeHumidityPct=null;
  wire.responses.push({id:'integration-humidity-only',expected:'accept',message:positive},
    {id:'integration-all-null',expected:'reject',message:missing});
  validateWireSet(wire);
});
test('S0 integration: approved observation lifetime is inclusive at sourceAt plus 1800 seconds', async () => {
  const {validateWireSet}=await suite();
  const wire=load('fixtures/wire-v1.json');
  const good=clone(wire.responses[0].message);
  good.source.sourceAt='2025-12-31T23:36:40Z';
  good.source.receivedAt='2026-01-01T00:04:59Z';
  good.source.expiresAt='2026-01-01T00:06:40Z';
  const late=clone(good);late.source.expiresAt='2026-01-01T00:06:41Z';
  wire.responses.push({id:'integration-observation-at-limit',expected:'accept',message:good},
    {id:'integration-observation-past-limit',expected:'reject',message:late});
  validateWireSet(wire);
});
test('S0 integration: reviewed synthetic attribution cannot be replaced by nonempty arbitrary text', async () => {
  const {validateWireSet}=await suite();
  const wire=load('fixtures/wire-v1.json');
  const other=clone(wire.responses[0].message);other.source.attribution='Unreviewed fixture provider';
  wire.responses.push({id:'integration-wrong-attribution',expected:'reject',message:other});
  validateWireSet(wire);
});
test('S0 integration: finite out-of-range temperatures are not reviewed current readings', async () => {
  const {validateWireSet}=await suite();
  const wire=load('fixtures/wire-v1.json');
  for (const [id,expected,value] of [
    ['temperature-low-at-bound','accept',-150],['temperature-high-at-bound','accept',150],
    ['temperature-below-bound','reject',-151],['temperature-above-bound','reject',151],
  ]){
    const message=clone(wire.responses[0].message);message.values.temperatureC=value;
    wire.responses.push({id:'integration-'+id,expected,message});
  }
  validateWireSet(wire);
});
