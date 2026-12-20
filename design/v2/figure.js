// Orthographic 3D mannequin. Each section is a smooth stack of elliptical
// cross-sections [height, centre X, front offset, radius X, radius Z].
// Render the projected wireframe without surface fills.
let angle=0,turnFrame=0
function bodyPanel(){
 const model=dimensions[who].male?t('男性模型','Male model'):t('女性模型','Female model')
 return card(segment('annotate',[t('体型标距','Dimensions'),t('健康指标','Health')],measuring?0:1),
 `<div class="modelBox"><div class="row between modelName">${button('people',names()[who]+' · '+model,'ChevronsUpDown','outlineText')}<small id="degrees"></small></div>
 <div class="stage3d">
 <canvas width="800" height="1100" tabindex="0" aria-label="${model+t('，左右方向键旋转',' · Use arrow keys to rotate')}"></canvas>
 ${annotationView()}</div>
 <div class="modelControls">${segment('rotate',[t('正面','Front'),t('侧面','Side'),t('背面','Back')],-1)}
 <small>${t('模拟体型 · 拖动或按 ← → 旋转','Illustration · Drag or use ← →')}</small></div></div>`,
 measuring?button('sizes',t('编辑尺寸','Edit'),'Ruler'):button('mapping',t('编辑关联','Edit links'),'Pencil'),'modelCard')
}
function bodyStats(){
 const pulse=series(1,periodDays)
 const mean=Math.round(pulse.reduce((s,r)=>s+r.v[0],0)/pulse.length)
 return '<div class="statstrip">'+[4,1,3].map((k,i)=>{
 const r=series(k,30).at(-1)
 return `<button class="tile" data-do="bodyMetric${k}" aria-pressed="${metricId===k}"><div class="row">${dot(palette[k])}${k===1?t('平均心率','Avg. heart rate'):metrics()[k]}</div><strong>${k===1?mean:reading(r)} <small>${uom[k]}</small></strong><small>${k===1?periodDays+t(' 天 · ',' days · ')+pulse.length+t(' 次',' samples'):t('最近 · ','Latest · ')+stamp(r.age)}</small></button>`
 }).join('')+'</div>'
}
function anatomy(p){
 const {male}=p
 let part="head"
 const parts=[]
 function section(keys,side=1){
 const bands=[]
 for(let y=keys[0][0]*2;y<keys.at(-1)[0]*2;y++){
 const j=keys.findIndex(r=>r[0]>y/2)-1
 const a=keys[Math.max(0,j-1)],b=keys[j],c=keys[j+1],d=keys[Math.min(keys.length-1,j+2)]
 const f=(y/2-b[0])/(c[0]-b[0])
 const v=[1,2,3,4].map(k=>b[k]+.5*f*((c[k]-a[k])+f*((2*a[k]-5*b[k]+4*c[k]-d[k])+f*(3*b[k]-3*c[k]+d[k]-a[k]))))
 shapeBand(v,y/2,part,p)
 bands.push([y,v[0]*side,v[1],Math.max(.2,v[2]),Math.max(.2,v[3])])
 }
 bands.kind=part
 if(part==="torso")parts.torso=bands
 parts.push(bands)
 }
 const h=male?1.05:1
 section([[12,0,-2,.6,1],[15,0,-2,13,15],[23,0,-1,21*h,23],[37,0,0,23*h,26],[48,0,1,22*h,25],[60,0,5,18*h,20],[69,0,10,male?14:11,14],[74,0,14,7,8],[75,0,15,1,2]])
 section([[38,0,24,1,.5],[50,0,26,3,4],[54,0,26,4,4],[56,0,24,2,2]])
 section([[52,0,-3,12,14],[78,0,-3,male?17:13,16],[90,0,-3,male?23:18,20],[105,0,-3,37,24]])
 if(!male)section([[13,0,-22,1,2],[19,0,-24,12,11],[27,0,-26,15,13],[36,0,-27,11,10],[41,0,-25,1,2]])
 part="torso"
 section(male?[[83,0,-5,16,15],[94,0,-5,43,24],[103,0,-4,59,32],[120,0,-1,58,38],[140,0,0,54,39],[162,0,0,49,34],[197,0,1,43,31],[222,0,0,46,34],[246,0,-2,49,35],[261,0,-2,42,32],[276,0,0,18,17],[280,0,1,3,6]]:
 [[84,0,-4,13,15],[94,0,-4,36,23],[104,0,-4,50,28],[126,0,0,47,34],[144,0,1,45,36],[161,0,0,40,29],[190,0,0,34,26],[211,0,1,40,30],[239,0,-3,52,36],[252,0,-4,53,37],[264,0,-4,46,32],[275,0,0,18,18],[279,0,0,4,5]])
 for(const s of [-1,1]){
 part="ear"
 section([[37,22,0,1,1],[46,22,0,4,5],[55,21,0,2,2]],s)
 part="arm"
 const w=male?1.17:1,x=male?8:0
 section([[96,44+x,-3,4,6],[101,51+x,-3,14*w,17],[118,55+x,-2,17*w,20],[143,60+x,0,14*w,16],[163,65+x,1,13*w,15],[186,71+x,-1,10*w,11],[201,75+x,2,12*w,13],[220,80+x,6,10*w,11],[249,88+x,10,7,8],[259,91+x,11,8,8],[273,95+x,12,9,7],[280,97+x,12,7,6],[285,98+x,12,2,3]],s)
 part="hand"
 for(let j=0;j<4;j++){
 const tip=301-Math.abs(j-1)*4
 section([[273,88+x+4*j,14-j,2.5,3],[284,91+x+4*j,14-j,2.2,2.8],[tip-2,94+x+4*j,16-j,1.7,2],[tip,94+x+4*j,16-j,.3,.3]],s)
 }
 section([[256,89+x,15,3,4],[270,85+x,19,3,4],[280,84+x,21,1,1]],s)
 part="leg"
 const thigh=male?26:27
 section([[220,23,-1,9,16],[239,25,-3,thigh-1,31],[259,27,-4,thigh,36],[284,28,-2,thigh-1,33],[320,29,0,22,26],[350,30,4,16,19],[365,30,4,15,18],[379,31,1,14,16],[404,33,-5,17,19],[425,34,-6,16,17],[464,36,-3,10,12],[489,37,-1,8,11],[503,37,-1,10,12],[514,38,4,10,16],[523,40,12,13,26],[530,41,13,14,28],[534,41,13,12,25]],s)
 }
 return parts
}
function drawBody(){
 cancelAnimationFrame(turnFrame)
 const canvas=$('.stage3d canvas'),ctx=canvas.getContext('2d')
 const p=proportions(),parts=anatomy(p)
 canvas.style.transform="scale("+p.size+")"
 function draw(){
 const rad=angle*Math.PI/180,c=Math.cos(rad),s=Math.sin(rad)
 renderWireframe(ctx,parts,c,s)
 const deg=Math.round((angle%360+360)%360)%360
 $('#degrees').textContent=deg+'°'
 document.querySelectorAll('.modelControls button').forEach((b,i)=>b.setAttribute('aria-pressed',deg===i*90))
 layoutIndicators(p,parts,c,s)
 }
 let start
 canvas.onpointerdown=e=>{cancelAnimationFrame(turnFrame);start=[e.clientX,angle];canvas.setPointerCapture(e.pointerId)}
 canvas.onpointermove=e=>{if(canvas.hasPointerCapture(e.pointerId)){angle=start[1]+(e.clientX-start[0])*1.35;draw()}}
 canvas.onkeydown=e=>{if(['ArrowLeft','ArrowRight','Home'].includes(e.key)){e.preventDefault();cancelAnimationFrame(turnFrame);angle=e.key==='Home'?0:angle+(e.key==='ArrowLeft'?-15:15);draw()}}
 canvas.redraw=draw
 draw()
}
function turnTo(i){
 const canvas=$('.stage3d canvas'),start=performance.now(),from=angle
 const delta=((i*90-from)%360+540)%360-180
 cancelAnimationFrame(turnFrame)
 function step(now){
 if(!canvas.isConnected)return
 const p=matchMedia('(prefers-reduced-motion: reduce)').matches?1:Math.min(1,(now-start)/390)
 angle=from+delta*(1-(1-p)**3);canvas.redraw()
 if(p<1)turnFrame=requestAnimationFrame(step)
 }
 turnFrame=requestAnimationFrame(step)
}




