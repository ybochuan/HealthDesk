// No free-form IPC strings or private detail may enter support preview/export.
export type BackupKind='member'|'family'|'cabinet'
export type BackupUsage={bytes:number,count:number,latestMs:number|null}
export type StorageUsage={archiveBytes:number,memberBackups:BackupUsage,familyBackups:BackupUsage,cabinetBackups:BackupUsage}
export type Diagnostics={version:string,architecture:'x86_64'|'aarch64'|'x86',database:'passed',ocr:'ready'|'notLoaded',webviewVersion:string|null}
function object(v:unknown,keys:string[]):v is Record<string,unknown>{return !!v&&typeof v==='object'&&!Array.isArray(v)&&Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k))}
function integer(n:unknown):n is number{return typeof n==='number'&&Number.isSafeInteger(n)&&n>=0}
function usage(v:unknown):BackupUsage|null{
 if(!object(v,['bytes','count','latestMs'])||!integer(v.bytes)||!integer(v.count)||(v.latestMs!==null&&(!integer(v.latestMs)||v.latestMs>8640000000000000)))return null
 return {bytes:v.bytes,count:v.count,latestMs:v.latestMs as number|null}
}
export function parseStorage(v:unknown):StorageUsage|null{
 if(!object(v,['archiveBytes','memberBackups','familyBackups','cabinetBackups'])||!integer(v.archiveBytes))return null
 const memberBackups=usage(v.memberBackups),familyBackups=usage(v.familyBackups),cabinetBackups=usage(v.cabinetBackups)
 return memberBackups&&familyBackups&&cabinetBackups?{archiveBytes:v.archiveBytes,memberBackups,familyBackups,cabinetBackups}:null
}
export function parseOcrState(v:unknown):{loaded:boolean}|null{
 return object(v,['loaded'])&&typeof v.loaded==='boolean'?{loaded:v.loaded}:null
}
export function parseDiagnostics(v:unknown):Diagnostics|null{
 if(!object(v,['version','architecture','database','ocr','webviewVersion'])||typeof v.version!=='string'||v.version.length>32||!/^\d+\.\d+\.\d+(?:-[a-zA-Z0-9.-]+)?$/.test(v.version)||typeof v.architecture!=='string'||!['x86_64','aarch64','x86'].includes(v.architecture)||v.database!=='passed'||(v.ocr!=='ready'&&v.ocr!=='notLoaded')||(v.webviewVersion!==null&&(typeof v.webviewVersion!=='string'||v.webviewVersion.length>32||!/^\d+(?:\.\d+)+$/.test(v.webviewVersion))))return null
 return {version:v.version,architecture:v.architecture as Diagnostics['architecture'],database:v.database,ocr:v.ocr,webviewVersion:v.webviewVersion as string|null}
}
export function diagnosticText(v:unknown):string|null{const report=parseDiagnostics(v);return report?JSON.stringify(report,null,2):null}
export function parseBackupIds(v:unknown):string[]|null{
 return Array.isArray(v)&&v.length<=100000&&v.every(x=>typeof x==='string'&&/^[0-9a-fA-F]{32}$/.test(x))&&new Set(v).size===v.length?[...v]:null
}
