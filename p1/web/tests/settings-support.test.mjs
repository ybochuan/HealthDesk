import test from 'node:test'
import assert from 'node:assert/strict'
import {parseDiagnostics,parseStorage,parseOcrState,diagnosticText} from '../src/settings-support.ts'
import {familyDestination} from '../src/settings-destinations.ts'
test('account-only support enters family with existing token exchange',()=>{
 assert.equal(familyDestination('data.storage',false),'storagePanel')
 assert.equal(familyDestination('data.verifyBackup',false),'storagePanel')
})
test('diagnostics exact fixed fields, reject credentials paths names and arbitrary values',()=>{
 const d={version:'0.1.0',architecture:'x86_64',database:'passed',ocr:'ready',webviewVersion:'145.0.1.2'}
 assert.deepEqual(parseDiagnostics(d),d)
 for(const extra of [{token:'secret'},{path:'D:/personal'},{memberId:'x'},{records:[5]}]) assert.equal(parseDiagnostics({...d,...extra}),null)
 for(const [k,v] of [['version','0.1.0 /secret'],['architecture','username'],['database','my report'],['ocr','token=secret'],['webviewVersion','D:/secret']]) assert.equal(parseDiagnostics({...d,[k]:v}),null)
 assert.equal(diagnosticText(d),JSON.stringify(d,null,2))
 assert.equal(diagnosticText({...d,token:'secret'}),null)
})
test('native storage and OCR metadata are strictly decoded',()=>{
 const b={bytes:0,count:0,latestMs:null}
 const s={archiveBytes:123,memberBackups:{...b},familyBackups:{...b},cabinetBackups:{...b}}
 assert.deepEqual(parseStorage(s),s)
 assert.equal(parseStorage({...s,archiveBytes:-1}),null)
 assert.equal(parseStorage({...s,memberBackups:{...b,files:['secret']}}),null)
 assert.deepEqual(parseOcrState({loaded:false}),{loaded:false})
 assert.equal(parseOcrState({loaded:true,modelPath:'private'}),null)
})
