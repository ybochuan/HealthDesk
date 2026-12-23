export const navigationPages=['overview','history','externalHistory','r3Inbox','reports','calendar','sleep','routine','episode','encounter','medLog','familyCabinet','womenHealth','lifestyle','oralHealth','meals','activity','visit'] as const
export type NavigationPage=typeof navigationPages[number]
export type NavigationPreferences={order:NavigationPage[];hidden:NavigationPage[]}
export function defaultNavigation():NavigationPreferences{return {order:[...navigationPages],hidden:[]}}
export function decodeNavigation(value:unknown):NavigationPreferences|null{
 if(!value||typeof value!=='object'||Array.isArray(value)||Object.keys(value).length!==2)return null
 const n=value as NavigationPreferences
 const allowed=(v:unknown):v is NavigationPage=>typeof v==='string'&&navigationPages.includes(v as NavigationPage)
 if(!Array.isArray(n.order)||!Array.isArray(n.hidden)||n.order.length!==navigationPages.length||!n.order.every(allowed)||new Set(n.order).size!==navigationPages.length||
  !n.hidden.every(allowed)||new Set(n.hidden).size!==n.hidden.length||n.hidden.includes('overview'))return null
 return {order:[...n.order],hidden:[...n.hidden]}
}
export function visibleNavigation(n:NavigationPreferences,r3:boolean,all=false):NavigationPage[]{
 return n.order.filter(p=>(r3||p!=='r3Inbox')&&(all||!n.hidden.includes(p)))
}
export function moveNavPage(n:NavigationPreferences,page:NavigationPage,delta:-1|1,r3:boolean):NavigationPreferences{
 const rows=visibleNavigation(n,r3,true),idx=rows.indexOf(page),other=rows[idx+delta]
 if(idx<0||!other)return n
 const order=[...n.order],a=order.indexOf(page),b=order.indexOf(other)
 ;[order[a],order[b]]=[order[b],order[a]]
 return {order,hidden:[...n.hidden]}
}
export function setNavVisible(n:NavigationPreferences,page:NavigationPage,visible:boolean):NavigationPreferences{
 if(page==='overview'||!navigationPages.includes(page))return n
 return {order:[...n.order],hidden:visible?n.hidden.filter(p=>p!==page):[...n.hidden.filter(p=>p!==page),page]}
}
