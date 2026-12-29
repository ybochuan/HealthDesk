import type {ReferenceSource} from '../src/medical-reference-view.ts'
type Label = {id:string; zh:string; en:string}
type Section = {titleZh:string;titleEn:string;bodyZh:string;bodyEn:string}
export type Entry = Label & {
  state:'hold'|'pending'|'demo';domain:string;kind:'metric'|'faq';terms:string;category:string;unit:string
  aliases:string[];sections:Section[];refs:string[]
}
export type Library = {
  domains:Label[];entries:Entry[];sources:(ReferenceSource & {stage:string})[];hash:string
}

export function match(rows:Entry[],query:string,domain=''){
  const term=query.normalize('NFKC').trim().toLowerCase()
  if(query.length>128 || term.length>128 || /\p{C}/u.test(query) || (query!==''&&!/[\p{L}\p{N}]/u.test(term))) return []
  return rows.filter(row=>(!domain||row.domain===domain)&&row.terms.includes(term))
}

export function reader(data:Library){
  let epoch=0,withdrawn=false
  return {
    clear(){epoch++},
    withdraw(){withdrawn=true;epoch++},
    async read(id:string){
      const token=++epoch
      await Promise.resolve()
      if(token!==epoch)return null
      const row=data.entries.find(x=>x.id===id)
      if(withdrawn||!row)throw new Error('Unavailable')
      return row
    }
  }
}
