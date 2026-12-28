const test=require('node:test'), assert=require('node:assert/strict'),fs=require('node:fs'),os=require('node:os'),path=require('node:path')
const {execFileSync}=require('node:child_process')
let api={}
try{api=require('./ci-tier-policy.cjs')}catch(e){if(e.code!=='MODULE_NOT_FOUND')throw e}
test('policy entry points exist',()=>{for(const k of ['rawTier','eventTier','expected'])assert.equal(typeof api[k],'function',k)})
const z='\0', a='1'.repeat(40), b='2'.repeat(40), raw=(n,h=':100644 100644 '+a+' '+b+' M')=>Buffer.from(h+z+n+z)
test('only modified existing regular README and stand-alone prototype styles can preview',()=>{
 for(const p of ['README.md','README.en.md']) assert.equal(api.rawTier(raw(p)),'docs')
 for(const p of ['design/v2/style.css','design/v2/pages.css']) assert.equal(api.rawTier(raw(p)),'design')
 assert.equal(api.rawTier(Buffer.concat([raw('README.md'),raw('design/v2/pages.css')])),'design')
 for(const p of ['../README.md','readme.md','README.md\n','p1/web/src/app.css','p1/web/src/App.vue','docs/error-codes.json','p1/core/src/main.rs','p1/web/package-lock.json','mobile/app','p1/ci-tier-policy.cjs','.github/workflows/main-regression.yml','docs/a.md','design/v2/style.css.js'])assert.equal(api.rawTier(raw(p)),'full',p)
})
test('malformed, over-limit, mixed, rename, deletion, add, chmod, symlink and submodules escalate to full',()=>{
 for(const h of [':100644 100644 '+a+' '+b+' R100',':100644 100644 '+a+' '+b+' C80',':100644 100755 '+a+' '+b+' M',':120000 120000 '+a+' '+b+' M',':160000 160000 '+a+' '+b+' M',':000000 100644 '+a+' '+b+' A',':100644 000000 '+a+' '+b+' D','malformed'])assert.equal(api.rawTier(raw('README.md',h)),'full')
 for(const buf of [Buffer.alloc(0),Buffer.from('no termination'),Buffer.concat([raw('README.md'),Buffer.from('trailing')]),Buffer.concat([raw('README.md'),raw('p1/core/unknown')]),Buffer.concat(Array(129).fill(raw('README.md')))])assert.equal(api.rawTier(buf),'full')
})
test('full required set and draft preview cannot be substituted for full; fail closed on unknown tier',()=>{
 assert.deepEqual(api.expected('full'),['web-contract','rust-default','candidate-isolated','candidate-p4','release-verify'])
 assert.deepEqual(api.expected('docs'),[]);assert.deepEqual(api.expected('design'),['web-contract'])
 for(const s of [null,'','FULL','unknown'])assert.throws(()=>api.expected(s))
})
test('uses both checked PR merge parents and both raw diffs; trust only exact draft payload on main',t=>{
 const dir=fs.mkdtempSync(path.join(os.tmpdir(),'hd-tier-policy-'))
 t.after(()=>fs.rmSync(dir,{recursive:true,force:true}))
 const g=(...args)=>execFileSync('git',args,{cwd:dir,encoding:'utf8',stdio:['ignore','pipe','pipe']}).trim()
 const file=(p,v)=>{fs.mkdirSync(path.dirname(path.join(dir,p)),{recursive:true});fs.writeFileSync(path.join(dir,p),v)}
 g('init','-q','-b','main');g('config','user.name','Fixture');g('config','user.email','fixture@example.invalid')
 file('README.md','base\n');file('design/v2/style.css','a{}\n');g('add','.');g('commit','-qm','base')
 const base=g('rev-parse','HEAD')
 g('checkout','-qb','pr');file('README.md','preview\n');g('commit','-qam','docs');const head=g('rev-parse','HEAD')
 g('checkout','-q','main');g('merge','--no-ff','-qm','simulated PR merge',head);const merge=g('rev-parse','HEAD')
 const e={action:'synchronize',number:50,pull_request:{draft:true,base:{ref:'main',sha:base},head:{sha:head}}}
 const check=(event=e,sha=merge,kind='pull_request')=>api.eventTier(kind,event,sha,dir)
 assert.equal(check(),'docs')
 for(const kind of ['push','merge_group','workflow_dispatch','schedule','release','other'])assert.equal(check(e,merge,kind),'full')
 for(const draft of [false,'true',null])assert.equal(check({...e,pull_request:{...e.pull_request,draft}}),'full')
 for(const action of ['ready_for_review','edited','unused'])assert.equal(check({...e,action}),'full')
 assert.equal(check({...e,pull_request:{...e.pull_request,base:{ref:'elsewhere',sha:base}}}),'full')
 assert.equal(check(e,head),'full');assert.equal(check(e,'not-a-sha'),'full')
 assert.equal(check({...e,pull_request:{...e.pull_request,head:{sha:'f'.repeat(40)}}}),'full')
 // A rename counts as full even when only allowlisted names appear.
 g('checkout','-q','pr');g('mv','README.md','README.en.md');g('commit','-qm','rename');const h2=g('rev-parse','HEAD')
 g('checkout','-q','main');const b2=g('rev-parse','HEAD');g('merge','--no-ff','-qm','merge renamed',h2)
 assert.equal(check({...e,pull_request:{...e.pull_request,base:{ref:'main',sha:b2},head:{sha:h2}}},g('rev-parse','HEAD')),'full')
})
