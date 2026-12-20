// Synthetic measurements are independent inputs, never inferred as actual girths.
const dimensions=[
 {male:false,height:165,girth:[86,68,92]},
 {male:true,height:178,girth:[98,82,96]}
]
let measuring=true
const measureLabels=()=>[t('胸围','Chest'),t('腰围','Waist'),t('臀围','Hips'),t('身高','Height'),t('体重','Weight')]
const measureColors=['#1683ff','#00ab91','#9260e6','#64748b','#e94979']
const limit=(n,min,max)=>Math.max(min,Math.min(max,n))
function proportions(){
 const {male,height,girth}=dimensions[who]
 const weight=series(4,30).at(-1).v[0]
 const base=male?178:165
 const size=limit(height/178,.73,1.012)
 const mass=limit(Math.pow(weight/(male?71.2:54.8)*(base/height)**2,.36),.76,1.38)
 const levels=[136,191,245]
 // Convert the circumference of each ellipse to model units using Ramanujan's approximation.
 const axes=girth.map((cm,i)=>{
 const q=(male?[.74,.78,.79]:[.78,.76,.72])[i]*mass**.25
 const a=cm*522/height/(Math.PI*(3*(1+q)-Math.sqrt((3+q)*(1+3*q))))
 const radius=limit(a,[35,25,37][i],[68,62,67][i])
 return [radius,radius*q]
 })
 return {male,height,weight,girth,mass,size,levels,axes}
}
function editDimensions(){
 const {height,weight,girth}=proportions()
 popup(t('编辑演示尺寸','Edit sample dimensions'),
 '<small>'+names()[who]+' · '+t('围度为独立演示数据，体型仅供示意。修改体重会更新本页演示记录。','Sample girths are independent. Weight updates the sample log. Shape is illustrative.')+'</small>'+
 '<form id="sizes">'+[...girth,height,weight].map((v,i)=>`<label class="sizeRow">${measureLabels()[i]}<input type="number" required min="${i===3?120:20}" max="${i===3?220:250}" step="0.1" value="${v}"><small>${i===4?'kg':'cm'}</small></label>`).join('')+
 button('',''+t('应用到模型','Apply'),'Check','primary').replace('data-do=""','type="submit"')+'</form>')
 $('#sizes').onsubmit=e=>{
 e.preventDefault()
 const vals=Array.from(e.target.querySelectorAll('input'),el=>el.valueAsNumber)
 dimensions[who].girth=vals.slice(0,3)
 dimensions[who].height=vals[3]
 if(vals[4]!==weight){
 const rows=people[who].rows
 const last=rows.filter(r=>r[0]===20&&r[1]===2&&!user().voids.has(r)).sort((a,b)=>b[4].localeCompare(a[4]))[0]
 if(last)last[3]=String(vals[4])
 else rows.unshift([20,2,1,String(vals[4]),'09:00'])
 }
 modal.close();render()
 }
}
function annotationView(){
 const p=proportions(),values=[...p.girth,p.height,p.weight]
 return `<svg class="guides" viewBox="0 0 500 550" aria-hidden="true">
 ${Array.from({length:5},(_,i)=>`<path id="lead${i}" stroke="${measuring?measureColors[i]:'currentColor'}" stroke-width="1.3" fill="none"/>`).join('')}
 <g id="bands"></g></svg>`+
 (measuring?measureLabels():regionNames()).map((l,i)=>{
 const k=user().links[i]
 const data=measuring?values[i]+' '+(i===4?'kg':'cm'):reading(series(k,30).at(-1))+' '+uom[k]
 const action=measuring?(i===4?'bodyMetric4':'sizes'):'zone'+i
 return (measuring?'':`<button class="pinpoint" data-do="${action}" aria-pressed="${zone===i}" aria-label="${l}"></button>`)+
 `<button class="maplabel" data-do="${action}" style="--accent:${measuring?measureColors[i]:'var(--blue)'}" aria-pressed="${!measuring&&zone===i}">${measuring?l:l+' · '+metrics()[k]}<small>${data}</small></button>`
 }).join('')
}
function layoutIndicators(p,parts,c,s){
 const {male,size,levels}=p
 const X=(x,z)=>250+(x*c+z*s)*size,Y=y=>534-(534-y)*size
 const labels=document.querySelectorAll('.maplabel'),pins=document.querySelectorAll('.pinpoint')
 const side=c>=0?1:-1
 const place=(i,right,y)=>{
 const x=right?439-4*Math.abs(s):61+4*Math.abs(s)
 labels[i].style.left=x/5+'%';labels[i].style.top=y/5.5+'%'
 return x
 }
 const line=(i,d)=>$('#lead'+i).setAttribute('d',d)
 if(!measuring){
 const arm=(male?8:0)+Math.max(0,p.axes[2][0]-54)*.65
 const anchors=[[0,34,24],[12,132,34],[-61-arm-(p.mass-1)*25,151,11],[-98-arm-(p.mass-1)*28,288,12],[0,223,31]]
 anchors.forEach(([x,y,z],i)=>{
 const px=X(x,z),py=Y(y)
 const right=[true,side>0,side<0,side<0,false][i]
 const ty=[49,135,182,354,266][i]+(1-size)*80+5*s
 const tx=place(i,right,ty)
 pins[i].style.cssText='left:'+px/5+'%;top:'+py/5.5+'%'
 line(i,`M${px} ${py} L${tx+(right?-78:78)} ${ty} H${tx}`)
 })
 return
 }
 let svg=''
 levels.forEach((y,i)=>{
 const [,x,z,a,b]=parts.torso.find(row=>row[0]===2*y)
 const py=Y(y),rx=Math.hypot(a*c,b*s)*size,cx=X(x,z)
 const right=i!==1,edge=cx+(right?rx:-rx),ty=py+[ -35,0,38 ][i]+11*s
 const tx=place(i,right,ty),color=measureColors[i]
 const path=`M${cx-rx} ${py}a${rx} 8 0 0 0 ${rx*2} 0`
 svg+=`<path d="${path}" stroke="white" stroke-width="4" fill="none"/><path d="${path}" stroke="${color}" stroke-width="2.5" fill="none"/><circle cx="${edge}" cy="${py}" r="3.6" fill="${color}" stroke="white"/>`
 line(i,`M${edge} ${py} L${tx+(right?-79:79)} ${ty} H${tx}`)
 })
 const top=Y(12),bottom=Y(534),ruler=122-8*Math.abs(s)
 place(3,false,top+37)
 line(3,`M${ruler} ${top}V${bottom} M${ruler-7} ${top}H250 M${ruler-7} ${bottom}H250 M61 ${top+37}H${ruler}`)
 const foot=X(40,12)
 place(4,true,460)
 line(4,`M${foot} 534H374L402 460H439`)
 svg+=`<path d="M${ruler-4} ${top+8}l4 -8 4 8M${ruler-4} 526l4 8 4 -8" fill="none" stroke="#64748b" stroke-width="1.5"/>`
 $('#bands').innerHTML=svg
}

