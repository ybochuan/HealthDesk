import type {Lot,Movement} from './cabinet'
export type CabinetAction='create'|'edit'|'stock'|'void'|'restore'|'attach'|'detach'
export type Change={operation:string;id:string;expected:number;action:CabinetAction;reason:string;lot?:Lot;movement?:Movement;target?:string;name?:string}
export type Attachment={id:string;name:string;digest:string}
export type CabinetEntry={id:string;lot:Lot;voided:boolean;files:Attachment[];history:{
 edit:Change;at:string;actor:{principalId:string;memberContextId:string|null;memberContextName:string|null};
 before:string;delta:string;after:string
}[]}
export type CabinetBook={items:CabinetEntry[]}
export type Filters={search:string;category:string;location:string;owner:string;expiry:string;voided:boolean;sort:'expiryAsc'|'expiryDesc'|'name'}
export function expiryBand(expires:string,today:string){
 // Local civil dates, interpreted as UTC solely to count calendar-day boundaries.
 const days=(Date.parse(expires+'T00:00:00Z')-Date.parse(today+'T00:00:00Z'))/86400000
 return days<0?'expired':days<=30?'soon':'later'
}
export function filterCabinet<T extends Pick<CabinetEntry,'id'|'lot'|'voided'>>(entries:T[],q:Filters,today:string){
 const term=q.search.trim().toLowerCase()
 return entries.filter(({lot:l,voided})=>voided===q.voided&&(!q.category||l.category===q.category)
 &&(!q.owner||l.owner===q.owner)&&(!q.location||l.location===q.location)&&(!q.expiry||q.expiry===expiryBand(l.expires,today))
 &&(!term||[l.name,l.owner,l.location,l.batch].some(s=>s.toLowerCase().includes(term)))).sort((a,b)=>{
  const n=q.sort==='name'?a.lot.name.localeCompare(b.lot.name):a.lot.expires.localeCompare(b.lot.expires)*(q.sort==='expiryDesc'?-1:1)
  return n||a.id.localeCompare(b.id)
 })
}
