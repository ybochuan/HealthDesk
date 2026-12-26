// Narrow native desktop regression for session authority, a malformed backup,
// and the current exclusive-root policy. Only hash-verified debug candidates,
// a random test root, and synthetic content are allowed.
const assert=require('node:assert/strict')
const fs=require('node:fs'),path=require('node:path'),os=require('node:os'),net=require('node:net')
const {randomUUID,createHash}=require('node:crypto'),{spawn}=require('node:child_process')
const {stopDesktop}=require('./smoke.cjs')
const {chromium}=require(process.env.HD_PLAYWRIGHT||'playwright-core')
const wait=ms=>new Promise(r=>setTimeout(r,ms))
const id=()=>randomUUID().replaceAll('-','')
const sha=b=>createHash('sha256').update(b).digest('hex')
const digest=file=>sha(fs.readFileSync(file))
const gid=id(),dir=path.join(os.tmpdir(),'healthdesk-e2e-'+gid)
const exe=fs.realpathSync(process.argv[2]||'')
const expected=(process.env.HD_QA_EXE_SHA256||'').toLowerCase()
assert(/^[a-f0-9]{64}$/.test(expected),'HD_QA_EXE_SHA256 is required')
assert.equal(digest(exe),expected,'candidate bytes are not the explicitly selected EXE')
assert.equal(path.basename(exe).toLowerCase(),'healthdesk.exe')
assert(!fs.existsSync(dir),'fresh isolated synthetic root required')
const username='SyntheticScopeQA',password='Synthetic-Qa-Login-2026!',backupPass='Synthetic-Qa-Backup-2026!'
const environ=Object.fromEntries(Object.entries(process.env).filter(([k])=>!k.startsWith('HEALTHDESK_')))
const envFor=(wv,port)=>({...environ,HEALTHDESK_TEST_ID:gid,WEBVIEW2_USER_DATA_FOLDER:wv,
 WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:'--remote-debugging-address=127.0.0.1 --remote-debugging-port='+port+' --disable-background-timer-throttling --disable-renderer-backgrounding'})
async function port(){
 const server=net.createServer()
 await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve))
 const p=server.address().port
 await new Promise(resolve=>server.close(resolve))
 return p
}
function start(wv,p){
 const proc=spawn(exe,[],{windowsHide:true,env:envFor(wv,p)})
 let stderr='',failure
 proc.on('error',e=>failure=e)
 proc.stdout.on('data',()=>{})
 proc.stderr.on('data',b=>{if(stderr.length<8192)stderr+=b.toString().slice(0,8192-stderr.length)})
 return {proc,check:()=>{if(failure)throw failure},stderr:()=>stderr}
}
let main,browser,other
function isInside(root,file){
 const r=fs.realpathSync(root),f=fs.realpathSync(file),rel=path.relative(r,f)
 assert(rel&&!rel.startsWith('..'+path.sep)&&rel!=='..'&&!path.isAbsolute(rel),'refuse outside synthetic root')
 assert(!fs.lstatSync(file).isSymbolicLink(),'refuse symbolic link')
 return f
}
function freshCopyRoot(root,file,id){
 const base=path.dirname(isInside(root,file))
 const target=path.join(base,id+'.hdb')
 assert.equal(path.dirname(target),base)
 assert(!fs.existsSync(target))
 return target
}
async function launch(){
 const p=await port()
 main=start(dir+'-wv',p)
 for(let i=0;i<160;i++){
  main.check();assert.equal(main.proc.exitCode,null,'main desktop exited before CDP')
  try{if((await fetch('http://127.0.0.1:'+p+'/json/version')).ok)break}catch{}
  if(i===159)throw Error('main desktop CDP timeout')
  await wait(250)
 }
 browser=await chromium.connectOverCDP('http://127.0.0.1:'+p,{timeout:15000})
 let page
 for(let i=0;i<100&&!page;i++){
  page=browser.contexts()[0]?.pages().find(p=>/^https?:\/\/tauri\.localhost\//.test(p.url()))
  if(!page)await wait(100)
 }
 assert(page,'main desktop page not found')
 await page.waitForSelector('.gate',{timeout:15000})
 assert(fs.lstatSync(path.join(dir,'accounts')).isDirectory(),'isolated root not created')
 isInside(dir,path.join(dir,'accounts'))
 return page
}
function sample(note,values){
 return {id:id(),kind:'bp',date:'2026-12-18',time:'07:23',zone:'Asia/Shanghai',offset:480,values,note,context:'left'}
}
const aEntry=sample('Synthetic A row',['120','78']),bEntry=sample('Synthetic B row',['108','68'])
const sameFacts=(session,expected)=>{assert.deepEqual(session.entries,[expected]);assert.deepEqual(session.changes,[])}
async function run(){
 const page=await launch()
 const errors=[],external=[]
 page.on('pageerror',e=>errors.push(e.message))
 page.on('request',r=>{
  const u=new URL(r.url())
  if(['http:','https:','ws:','wss:'].includes(u.protocol)&&!['tauri.localhost','ipc.localhost'].includes(u.hostname))external.push(u.origin)
 })
 async function invoke(cmd,args={}){
  const result=await page.evaluate(async({cmd,args})=>{
   try{return {ok:true,value:await window.__TAURI_INTERNALS__.invoke(cmd,args)}}
   catch(e){
    let code=e?.code
    if(!code&&typeof e==='string'){try{code=JSON.parse(e).code}catch{}}
    return {ok:false,code:typeof code==='string'?code:null}
   }
  },{cmd,args})
  if(!result.ok)throw Object.assign(new Error('native reject '+cmd),{code:result.code})
  return result.value
 }
 async function prepareRow(token,entry){
  const span={schemaVersion:1,locale:'en',from:entry.date,to:entry.date}
  const {stamp,rows}=await invoke('ordinary_export_catalog',{token,request:span})
  const row=rows.find(r=>r.rowRef.kind==='daily'&&r.rowRef.id===entry.id)
  assert(row)
  const selection={...span,format:'csv',categories:[row.category],selected:[{ref:row.rowRef,optionalFields:['note']}],includeMemberName:false}
  const {permit,digest}=await invoke('prepare_export',{token,request:{stamp,selection}})
  return {permit,digest}
 }
 const rejected=[]
 async function refuse(cmd,args,want){
  let received
  try{await invoke(cmd,args)}catch(e){
   received=e?.code
   if(!received&&typeof e==='string'){try{received=JSON.parse(e).code}catch{}}
  }
  assert(typeof received==='string'&&received.includes('.'),'expected a structured native refusal: '+cmd)
  if(want)assert.equal(received,want,'wrong native refusal: '+cmd)
  rejected.push({cmd,code:received})
 }
 // Real duplicate process cannot claim the current synthetic root.
 // Observe its exit directly; no process belonging to the user's daily app is accessed.
 const p=await port();other=start(dir+'-wv2',p)
 let outcome
 for(let i=0;i<120;i++){
  other.check()
  if(other.proc.exitCode!==null||other.proc.signalCode!==null){outcome=other.proc.exitCode;break}
  await wait(250)
 }
 assert(outcome!==undefined&&outcome!==null&&outcome!==0,'duplicate process did not actually exit unsuccessfully')
 const refusalMarker=other.stderr().includes('HealthDesk cannot open this data root exclusively')
 console.log('PASS native same-synthetic-root second process exited '+outcome+'; exclusive rejection diagnostic '+(refusalMarker?'observed':'not available (GUI stderr)'))
 let f=await invoke('authenticate',{username,pass:password,register:true})
 f=await invoke('add_member',{token:f.token,name:'Synthetic B',role:'child',source:'',pass:'',label:'B'})
 const aid=f.selfMemberId,bid=f.members.find(m=>m.label==='B').id
 assert.notEqual(aid,bid)
 const identity=()=>f.members.map(m=>m.id).sort()
 const membersBefore=identity()
 let a=await invoke('enter',{token:f.token,member:aid}),aOld=a.token
 await invoke('add',{token:a.token,entry:aEntry})
 sameFacts(await invoke('refresh_session',{token:a.token}),aEntry)
 const aPermit=await prepareRow(a.token,aEntry)
 f=await invoke('leave',{token:a.token})
 let b=await invoke('enter',{token:f.token,member:bid}),bOld=b.token
 assert.deepEqual(b.entries,[])
 await invoke('add',{token:b.token,entry:bEntry})
 const bPermit=await prepareRow(b.token,bEntry)
 await refuse('refresh_session',{token:aOld},'session.locked')
 await refuse('add',{token:aOld,entry:sample('Synthetic rejected old A',['121','79'])},'session.locked')
 await refuse('commit_export',{token:aOld,request:aPermit},'session.locked')
 // A stale token must not consume the current member's legitimate permit.
 for(const key of ['data','headers','rows','scope']){
  await refuse('commit_export',{token:b.token,request:bPermit,[key]:['synthetic-extra']},'input.invalid')
 }
 const bName=await invoke('commit_export',{token:b.token,request:bPermit})
 assert.equal(path.basename(bName),bName)
 const account=path.join(dir,'accounts',sha(Buffer.from(username.toLowerCase())))
 const bExport=isInside(dir,path.join(account,'exports',bid,bName))
 const bBytes=fs.readFileSync(bExport)
 assert(bBytes.includes(Buffer.from(bEntry.note))&&!bBytes.includes(Buffer.from(aEntry.note)))
 sameFacts(await invoke('refresh_session',{token:b.token}),bEntry)
 const bPermit2=await prepareRow(b.token,bEntry)
 f=await invoke('leave',{token:b.token})
 a=await invoke('enter',{token:f.token,member:aid})
 assert.notEqual(a.token,aOld);assert.notEqual(a.token,bOld)
 sameFacts(a,aEntry)
 for(const [token,row,permit] of [[aOld,aEntry,aPermit],[bOld,bEntry,bPermit2]]){
  await refuse('refresh_session',{token},'session.locked')
  await refuse('add',{token,entry:sample('Synthetic refused after ABA',['122','80'])},'session.locked')
  await refuse('commit_export',{token,request:permit},'session.locked')
  await refuse('commit_export',{token:a.token,request:permit},'export.confirmationExpired')
 }
 sameFacts(await invoke('refresh_session',{token:a.token}),aEntry)
 assert.equal(digest(bExport),sha(bBytes))
 const aExportDir=path.join(account,'exports',aid)
 assert(!fs.existsSync(aExportDir)||fs.readdirSync(aExportDir).length===0,'old export permit must not publish a file')
 console.log('PASS A/B/A native read/write and old export permits reject; fresh B export positive and isolated')
 const backup=await invoke('backup',{token:a.token,pass:backupPass})
 assert(/^[a-f0-9]{32}$/.test(backup))
 f=await invoke('leave',{token:a.token})
 const good=isInside(dir,path.join(account,'backups',backup+'.hdb'))
 const profiles=[aid,bid].map(mid=>isInside(dir,path.join(account,'profiles',mid+'.db')))
 const badId=id(),bad=freshCopyRoot(dir,good,badId)
 fs.copyFileSync(good,bad,fs.constants.COPYFILE_EXCL)
 const changed=fs.readFileSync(isInside(dir,bad));assert(changed.length>64);changed[0]^=255
 fs.writeFileSync(bad,changed)
 const baseline=[good,bad,...profiles].map(digest)
 const originalMembers=identity()
 const attempt=async(source,pass,name,code)=>{
  await refuse('add_member',{token:f.token,name,role:'restore',source,pass,label:''},code)
  f=await invoke('refresh_family',{token:f.token})
  assert.deepEqual(identity(),originalMembers)
  assert.deepEqual([good,bad,...profiles].map(digest),baseline,'failed restore changed backup or original profile bytes')
 }
 await attempt(id(),backupPass,'Missing archive','storage.failed')
 await attempt(badId,backupPass,'Corrupt archive','input.invalid')
 await attempt(backup,'Incorrect-synthetic-backup!', 'Wrong secret','input.invalid')
 assert.deepEqual(identity(),membersBefore)
 assert.equal(fs.readdirSync(path.join(account,'profiles')).filter(n=>n.endsWith('.db')).length,2)
 console.log('PASS missing/corrupt/wrong-secret restore rejected; zero new members, four exact source/copy/profile digests unchanged')
 f=await invoke('add_member',{token:f.token,name:'Synthetic restored A',role:'restore',source:backup,pass:backupPass,label:''})
 assert.equal(f.members.length,3)
 const restoredId=f.members.find(m=>!membersBefore.includes(m.id)).id
 assert(restoredId&&restoredId!==aid&&restoredId!==bid)
 assert.deepEqual([good,bad,...profiles].map(digest),baseline,'positive restore changed source archive/profile')
 const restored=await invoke('enter',{token:f.token,member:restoredId})
 sameFacts(restored,aEntry)
 await refuse('commit_export',{token:restored.token,request:aPermit},'export.confirmationExpired')
 f=await invoke('leave',{token:restored.token})
 b=await invoke('enter',{token:f.token,member:bid})
 sameFacts(b,bEntry)
 await invoke('logout')
 assert.deepEqual(external,[]);assert.deepEqual(errors,[])
 console.log('PASS valid backup into new member preserves original A/B/backup bytes at publish; exact restored facts and revoked old permit; unrelated B unchanged')
 console.log('HD_SCOPE_RECOVERY_PASS '+JSON.stringify({exeSha256:expected,assertedRefusals:rejected,rootLeaseExit:outcome,rootLeaseDiagnostic:refusalMarker,sourceDigestChecks:4,restores:{rejected:3,accepted:1}}))
}
run().catch(e=>{console.error('HD_SCOPE_RECOVERY_FAILED',e.stack);process.exitCode=1}).finally(async()=>{
 await stopDesktop(null,other?.proc,300)
 await stopDesktop(browser,main?.proc,500)
})
