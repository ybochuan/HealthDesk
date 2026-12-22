import type {CreationOrigin,Family,Member,MemberRole,Session} from './model.ts'
export const editableRoles=['parent','partner','child','relative','otherRole','unspecified'] as const
export const memberDisplayName=(m:Pick<Member,'name'|'label'>)=>m.label?m.name+' · '+m.label:m.name
export const originKey=(origin:CreationOrigin)=>({registration:'memberRegistered',manual:'memberManual',restore:'restoreCopy',legacy:'legacy',oldBackup:'oldBackup'})[origin]
export const sameMenu=(f:Family|null,g:Family|null)=>!!f&&!!g&&f.token===g.token&&f.accountId===g.accountId
const key=(s:string)=>s.trim().toLowerCase()
const control=(s:string)=>/\p{Cc}/u.test(s)
export function nameIssue(members:Member[],name:string,label:string,id?:string):string|null{
 const n=name.trim(),l=label.trim()
 if(!n||Array.from(n).length>32||control(n))return 'errMemberNameInvalid'
 if(Array.from(l).length>32||control(l))return 'memberLabelInvalid'
 if(members.some(m=>m.id!==id&&key(m.name)===key(n)&&(!l||!m.label||key(m.label)===key(l))))return 'memberSameNameHint'
 return null
}
export function editArgs(f:Family,m:Member,draft:{name:string,label:string,role:MemberRole}){
 if(m.state!=='active'||!Number.isSafeInteger(m.revision)||nameIssue(f.members,draft.name,draft.label,m.id))return null
 if(m.id===f.selfMemberId?draft.role!=='selfRole':!editableRoles.some(r=>r===draft.role))return null
 return {token:f.token,id:m.id,expectedRevision:m.revision,name:draft.name.trim(),role:draft.role,label:draft.label.trim()}
}
export function transitionArgs(f:Family,m:Member,archived:boolean){
 if(m.id===f.selfMemberId||m.state!==(archived?'active':'archived')||!Number.isSafeInteger(m.revision))return null
 return {token:f.token,id:m.id,expectedRevision:m.revision,archived}
}

// Only the profile open/resume response is authoritative. An ordinary refresh may omit member.
export function sessionMember(s:Pick<Session,'profile'|'member'>,expectedId:string):Member|null{
 const m=s?.member
 return !!m&&!!expectedId&&m.id===expectedId&&s.profile===m.id&&m.state==='active'&&m.profileAvailable===true
  &&Number.isSafeInteger(m.revision)&&m.revision>=1&&typeof m.name==='string'&&typeof m.label==='string'?m:null
}
