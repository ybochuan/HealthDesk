import type {Kind} from './model.ts'
import {cases,type EpisodeEvent} from './episode.ts'
import {currentResults,type Report} from './reports.ts'
import type {EncounterRecord} from './encounter.ts'
export const regions=['head','chest','arm','finger','whole','atlasNeck','atlasAbdomen','atlasBack','atlasPelvis','atlasLeg','atlasFoot']
export const defaults=():Kind[][]=>[['temp'],['pulse'],['bp'],['glucose'],['weight'],[],[],[],[],[],[]]
export type State={revision:number,visible:boolean|null,mapped:Record<number,Kind[]>,links:Record<number,Record<string,boolean>>}
export type Edit={action:'show',visible:boolean}|{action:'map',region:number,metrics:Kind[]}|{action:'link'|'unlink'|'hide',region:number,key:string,hidden?:boolean}
export type Source={key:string,type:string,date:string,name:string}
export function sources(episodes:EpisodeEvent[],visits:EncounterRecord[],reports:Report[],end:string){
 const result:Source[]=[]
 for(const c of cases(episodes)){
  if(c.voided)continue
  result.push({key:'episode:'+c.id,type:'episode',date:c.row.start,name:c.row.name})
  for(const p of c.points)if(!p.voided)result.push({key:'symptom:'+p.id,type:'meal_symptom',date:p.row.date,name:p.row.time+' · '+p.row.name})
 }
 for(const v of visits)if(!v.voided)result.push({key:'encounter:'+v.id,type:'encounter',date:v.row.date,name:v.row.hospital+' · '+v.row.reason})
 for(const report of reports)for(const {row,index,skip,voided} of currentResults(report)){
  if(!skip&&!voided)result.push({key:'report:'+report.id+':'+index,type:'reports',date:row.date,name:report.name+' · '+row.metric+' '+row.value+' '+row.unit+' · '+(index+1)})
 }
 return result.filter(r=>r.date<=end).sort((a,b)=>b.date.localeCompare(a.date))
}
