import type {MealDay} from './meals.ts'
import type {OralDay} from './oral.ts'
import {calendarRows,type Book,type LifeDay} from './lifestyle.ts'
import type {TimelineRow} from './p4-timeline.ts'

export type LocalRows={
 meals:MealDay[]
 oralHealth:OralDay[]
 lifestyle:Omit<LifeDay,'note'>[]
}

// Do not retain the member ledger, notes or revision history on the timeline.
export function lifestyleRows(book:Book):LocalRows['lifestyle']{
 return calendarRows(book).map(({id,date,time,value,template,source})=>({id,date,time,value,template,source}))
}
export function localRows(data:Partial<LocalRows>,t:(s:string)=>string):TimelineRow[]{
 const result:TimelineRow[]=[]
 const base={zone:'',links:[],context:'',unit:''}
 for(const k of ['meals','oralHealth'] as const){
  for(const r of data[k]??[]){
   result.push({...base,id:r.id,date:r.date,time:r.time,category:k,metric:t((k==='meals'?'meal_':'oral_')+r.kind),value:'',source:t(k)})
  }
 }
 for(const r of data.lifestyle??[]){
  result.push({...base,id:r.id,date:r.date,time:r.time,category:'lifestyle',metric:r.template.name,
   value:r.value??t('life_unknown'),unit:r.value===null?'':r.template.kind==='duration'?t('life_min'):r.template.unit,
   source:r.source==='manual'?t('manual'):r.source})
 }
 return result
}
