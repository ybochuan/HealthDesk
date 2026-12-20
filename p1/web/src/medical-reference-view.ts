import { fieldState } from './reports.ts'
import type { ComparisonRule } from './medical-compare.ts'

/** Ephemeral input from an unlocked confirmed reading. Never send it to online services. */
export type ReferenceReading = {indicatorId?:string;metric:string;value:string;unit:string;range?:string;flag?:string;date?:string;sourceLabel?:string;context?:Record<string,string>;canOpenOriginal?:boolean}
export type ReferenceSummary = {id:string;category:string;nameZh:string;nameEn:string;aliases:string[];unit:string;summaryZh:string;summaryEn:string}
export type ReferenceSource = {id:string;titleZh:string;titleEn:string;publisher:string;version:string;url:string;locator:string}
export type ReferenceRule = ComparisonRule & {labelZh:string;labelEn:string;noteZh:string;noteEn:string;sourceId:string;locator:string}
export type ReferenceDetail = ReferenceSummary & {sections:{titleZh:string;titleEn:string;bodyZh:string;bodyEn:string}[];sources:ReferenceSource[];rules:ReferenceRule[]}
export type ReferenceInfo = {schemaVersion:number;version:string|number;indicatorCount:number;sourceCount:number;categories:string[]}
export type ReferenceResults = {items:ReferenceSummary[];total:number}
const fold=(s:string)=>s.normalize('NFC').trim().toLowerCase()
export function canLinkReading(r:Pick<ReferenceReading,'metric'|'indicatorId'>,d:Pick<ReferenceSummary,'id'|'nameZh'|'nameEn'|'aliases'>):boolean{
  if(r.indicatorId)return r.indicatorId===d.id
  const exact=fold(r.metric)
  return !!exact&&[d.nameZh,d.nameEn,...d.aliases].some(v=>fold(v)===exact)
}
export function sourceUrl(raw:string):string|null{
  try{const u=new URL(raw);return u.protocol==='https:'&&!u.username&&!u.password?u.href:null}catch{return null}
}
export function referenceField(raw:string|undefined,language:string):string{
  const status=fieldState(raw),en=language.startsWith('en')
  return status==='recorded'?raw!:status==='notProvided'?(en?'Not provided in original report':'原报告未提供'):(en?'Not recorded':'未记录')
}
type Bound={value:string,inclusive:boolean}
export function formatBound(rule:{lower?:Bound|null,upper?:Bound|null},unit:string):string{
  const {lower,upper}=rule
  if(!lower&&!upper)return ''
  return [(lower?lower.value+(lower.inclusive?' ≤ ':' < '):'')+'x'+(upper?(upper.inclusive?' ≤ ':' < ')+upper.value:''),unit].filter(Boolean).join(' ')
}
