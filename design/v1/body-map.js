// Front view. The links are user-editable shortcuts, not clinical interpretations.
icons['person-standing']='<circle cx="12" cy="5" r="1"/><path d="m9 20 3-6 3 6M6 8l6 2 6-2M12 10v4"/>'
const bodyTitle=()=>t('人体总览','Body map')
const bodyRegions=()=>[t('头部','Head'),t('胸部','Chest'),t('上臂','Upper arm'),t('指尖','Fingertip'),t('全身','Whole body')]
const bodyAnchors=[[200,66,298,54],[214,168,298,146],[136,181,94,154],[99,331,84,291],[200,264,302,260]]
let region=2,editingLinks=false
const defaultLinks=[[5],[1],[0],[3],[2,4]]
let links=defaultLinks.slice(),bodyVisible=true
function loadBodySettings(){
bodyVisible=read('body','show')==='show'
try{
 const stored=JSON.parse(read('links','null'))
 if(Array.isArray(stored)&&stored.length===5&&stored.every(row=>Array.isArray(row)&&row.every(i=>Number.isInteger(i)&&i>=0&&i<6)))links=stored
}catch{}
}
function atlas(){
 const half='M200 34C180 34 171 48 173 68Q169 65 171 74Q172 80 176 81Q178 90 185 97L185 106C182 113 167 118 151 122C136 124 130 135 128 153L122 193L116 216C108 235 106 255 101 273L98 286C91 294 84 300 81 308Q80 313 85 309L92 301L86 322Q85 329 89 326L96 311L92 332Q93 337 96 333L101 313L99 336Q101 340 104 333L107 314L107 329Q110 333 112 326L116 303L115 287C122 266 137 243 139 224L146 205L155 177C163 208 165 218 158 241C151 266 148 282 150 311C150 335 160 375 161 397C154 425 161 447 165 470L171 507L168 524L157 537Q150 545 161 546L180 546Q192 546 188 531L185 509L188 464Q194 442 190 409L192 390L200 302'
 const contours='M185 97Q193 103 200 104M184 105L198 139Q176 126 150 133M147 136Q136 145 136 163L123 217L107 282M151 128Q157 146 155 177M156 172Q173 191 198 178M158 183Q183 211 200 195M158 243Q174 258 200 271M153 262Q182 268 195 301M155 290Q167 356 176 387Q190 338 182 292M161 399Q174 412 190 402M174 413Q165 432 178 488M164 524Q179 517 188 531'
 const mirror='translate(400 0) scale(-1 1)'
 let lines=''
 for(let y=35;y<544;y+=9)lines+=`M70 ${y}q65 ${9*Math.cos(y/41)} 130 0t130 0`
 for(let x=85;x<=315;x+=9)lines+=`M${x} 29q${(x-200)*.34} 65 0 150t0 130t0 112t0 130`
 const figure=`<svg class="figure" viewBox="0 0 400 580" aria-hidden="true">
 <defs>
 <linearGradient id="volume"><stop stop-color="currentColor" stop-opacity=".54"/><stop offset=".34" stop-color="currentColor" stop-opacity=".20"/><stop offset=".52" stop-color="currentColor" stop-opacity=".08"/><stop offset=".74" stop-color="currentColor" stop-opacity=".28"/><stop offset="1" stop-color="currentColor" stop-opacity=".58"/></linearGradient>
 <clipPath id="form"><path d="${half}Z"/><path transform="${mirror}" d="${half}Z"/></clipPath>
 </defs>
 <g fill="none" stroke="currentColor" opacity=".14"><circle cx="200" cy="256" r="145"/><circle cx="200" cy="256" r="181" stroke-dasharray="3 6"/><path d="M200 12V566 M22 256H378" stroke-dasharray="3 5"/></g>
 <ellipse cx="200" cy="550" rx="66" ry="6" fill="currentColor" opacity=".09"/>
 <g clip-path="url(#form)"><rect width="400" height="580" fill="var(--card)"/><rect width="400" height="580" fill="url(#volume)"/><path d="${lines}" fill="none" stroke="currentColor" stroke-width=".6" opacity=".17"/></g>
 <g fill="none" stroke="currentColor"><g opacity=".8"><path d="${half}"/><path transform="${mirror}" d="${half}"/></g>
 <g opacity=".26"><path d="${contours}"/><path transform="${mirror}" d="${contours}"/></g></g>
 ${bodyAnchors.map(([x,y,u,v],i)=>`<path d="M${x} ${y} L${(x+u)/2} ${v} H${u}" fill="none" stroke="currentColor" opacity="${region===i?1:.55}" stroke-width="${region===i?1.8:1}"/>`).join('')}
 <g class="hit-regions" clip-path="url(#form)" fill="transparent">
  <rect data-a="zone:4" width="400" height="580"/>
  <rect data-a="zone:0" x="162" y="30" width="76" height="79"/>
  <rect data-a="zone:1" x="155" y="110" width="90" height="97"/>
  <path data-a="zone:2" d="M115 120H155V227H115ZM245 120H285V227H245Z"/>
  <path data-a="zone:3" d="M72 278H122V344H72ZM278 278H328V344H278Z"/>
 </g>
 </svg>`
 const labels=bodyAnchors.map(([x,y,u,v],i)=>{
 const style=`style="left:${x/4}%;top:${y/5.8}%"`
 const state=`aria-label="${bodyRegions()[i]}" aria-pressed="${region===i}"`
 return btn('zone:'+i,'','<i></i>','pin',style+' '+state)+btn('zone:'+i,'',mapLabel(i),'part '+(u<200?'left':'right'),`style="left:${u/4}%;top:${v/5.8}%" tabindex="-1" aria-hidden="true" aria-pressed="${region===i}"`)
 }).join('')
 return `<div class="atlas">${figure}${labels}</div>`
}

let overview='trend'
function initOverview(){
 const state=query.get('state')
 const requested=state?(['body','compact-body'].includes(state)?'body':'trend'):read('overview','trend')
 if(requested==='body'&&bodyVisible){
  overview='body'
  if(!state){
   const previous=Number(read('region','2'))
   if(links[previous])region=previous
  }
  chosen=links[region][0]??chosen
 }
}
function viewControl(){
 if(!bodyVisible)return ''
 const options=[['trend','chart-spline',t('趋势总览','Trends')],['body','person-standing',bodyTitle()]]
 return `<div class="views segment" role="group" aria-label="${t('总览视图','Overview mode')}">${options.map(([id,icon,title])=>btn('view:'+id,icon,title,overview===id?'on':'',`aria-pressed="${overview===id}"`)).join('')}</div>`
}
function matchRegion(){
 if(links[region].includes(chosen))return
 const index=links.findIndex(row=>row.includes(chosen))
 if(index>=0)region=index
 else chosen=links[region][0]??chosen
 remember('region',String(region))
}
function switchView(id){
 if(id===overview&&!full)return
 editingLinks=false;full=false
 if(id==='body')matchRegion()
 overview=id
 remember('overview',id)
 window.scrollTo(0,0)
 segmentChange('view:'+id)
 tween($('.canvas-map'),{opacity:[.2,1],transform:['translateX(-10px)','translateX(0px)']},205)
 tween($('.map-side'),{opacity:[.5,1],transform:['translateX(8px)','translateX(0px)']},195)
}
function mapLabel(i){
 const metric=links[i].includes(chosen)&&i===region?chosen:links[i][0]
 const r=metric==null?null:lastRow(metric)
 return `<span>${bodyRegions()[i]}</span>${r?`<b>${r.v.map(number).join('/')} <small>${units[metric]}</small></b>`:''}`
}
function regionContent(){
 const title=`<div class="spread region-title"><h2>${bodyRegions()[region]}</h2>${editingLinks?'':btn('editLinks','sliders-horizontal',t('编辑关联','Edit links'),'link')}</div>`
 if(editingLinks)return title+`<div class="map-checks">${names().map((s,i)=>`<label class="row item"><input type="checkbox" value="${i}" ${links[region].includes(i)?'checked':''}>${s}</label>`).join('')}</div>
 <div class="row wrap">${btn('cancelLinks','',t('取消','Cancel'),'outline')}${btn('storeLinks','check',t('完成','Done'),'primary')}</div>`
 if(!links[region].length)return title+`<div class="empty">${t('还没有关联指标，点击「编辑关联」添加。','Choose Edit links to add metrics.')}</div>`
 const row=lastRow(chosen)
 const tabs=links[region].length<2?'':`<div class="map-metrics row wrap">${links[region].map(i=>btn('selectMetric:'+i,marks[i],names()[i],i===chosen?'on':'',`aria-pressed="${chosen===i}"`)).join('')}</div>`
 return title+tabs+trendPanel()+`<div class="map-actions spread">${row?btn('mapDetail:'+chosen,'file-text',t('查看原记录','View record'),'outline'):'<span></span>'}${btn('mapTrend:'+chosen,'',t('在趋势总览中查看','Open in Trends')+svg('arrow-right',17),'link')}</div>`
}
function bodyMap(){
 return `<section class="map-grid">
 <div class="card canvas-map">${atlas()}</div>
 <div class="card map-side">
 <div class="zones">${bodyRegions().map((s,i)=>btn('chooseZone:'+i,'',s,region===i?'on':'',`aria-pressed="${i===region}"`)).join('')}</div>
 <div class="linked">${regionContent()}</div>
 </div></section>${activity()}`
}
function selectZone(i,focus){
 region=i;editingLinks=false
 remember('region',String(region))
 if(!links[i].includes(chosen))chosen=links[i][0]??chosen
 render()
 const pin=$('.pin[aria-pressed=true]')
 tween(pin.querySelector('i'),{transform:['scale(.75)','scale(1.19)','scale(1)']},200)
 tween($('.linked'),{opacity:[.35,1],transform:['translateX(7px)','translateX(0px)']},180)
 ;(focus==='zone'?pin:$('.zones .on')).focus({preventScroll:true})
 if(matchMedia('(max-width:719px)').matches&&focus==='zone')$('.map-side').scrollIntoView({block:'nearest'})
}
function mapAction(k,n){
 switch(k){
 case 'zone':case 'chooseZone':selectZone(n,k);break
 case 'editLinks':case 'cancelLinks':case 'storeLinks':
 if(k==='storeLinks'){
  links[region]=$$('.map-checks input:checked').map(b=>Number(b.value))
  if(!links[region].includes(chosen))chosen=links[region][0]??chosen
  remember('links',JSON.stringify(links))
 }
 editingLinks=k==='editLinks'
 render()
 $('.linked input,.linked button')?.focus({preventScroll:true})
 break
 case 'mapDetail':detail(lastRow(n));break
 case 'selectMetric':chosen=n;render('selectMetric:'+n);revealPlot();break
 case 'mapTrend':switchView('trend');break
 case 'visibility':
 bodyVisible=!bodyVisible;remember('body',bodyVisible?'show':'hide')
 if(!bodyVisible){overview='trend';editingLinks=false;remember('overview',overview)}
 render();preferences();$('[data-a=visibility]').focus();break
 }
}
