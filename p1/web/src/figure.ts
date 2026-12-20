// Local projection only. Shape limits affect the drawing, never the measurements.
export type BodyProfile={revision:number,sex:''|'female'|'male',height:string,chest:string,waist:string,hips:string}
type Section=number[][] & {kind:string}
type Parts=Section[] & {torso:Section}
const limit=(n:number,min:number,max:number)=>Math.max(min,Math.min(max,n))
export function proportions(profile:BodyProfile,weight?:string){
 const male=profile.sex==='male'
 const height=Number(profile.height)||170
 const size=limit(height/178,.73,1.012)
 const mass=weight&&profile.height?limit((Number(weight)/((height/100)**2*22))**.36,.76,1.38):1
 const levels=[136,191,245]
 const axes=[profile.chest,profile.waist,profile.hips].map((cm,i)=>{
  const q=(male?[.74,.78,.79]:[.78,.76,.72])[i]*mass**.25
  const a=cm?Number(cm)*522/height/(Math.PI*(3*(1+q)-Math.sqrt((3+q)*(1+3*q)))):[48,38,51][i]*mass
  const radius=limit(a,[35,25,37][i],[68,62,67][i])
  return [radius,radius*q]
 })
 return {male,size,mass,levels,axes}
}
type Shape=ReturnType<typeof proportions>
export function anatomy(p:Shape){
 const {male}=p
 let part="head"
 const parts=[] as unknown as Parts
 function section(keys:number[][],side=1){
 const bands=[] as unknown as Section
 for(let y=keys[0][0]*2;y<keys.at(-1)![0]*2;y++){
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
const smooth=(lo:number,hi:number,y:number)=>{
 const f=limit((y-lo)/(hi-lo),0,1)
 return f*f*(3-2*f)
}
const mix=(a:number,b:number,f:number)=>a+(b-a)*f
function shapeBand(v:number[],y:number,part:string,p:Shape){
 const {mass,axes,levels,male}=p
 if(part==='torso'){
 const j=y<=levels[1]?0:1
 const f=smooth(levels[j],levels[j+1],y)
 const blend=smooth(100,135,y)*(1-smooth(245,277,y))
 for(let k=0;k<2;k++){
 const radius=mix(axes[j][k],axes[j+1][k],f)
 v[k+2]=mix(v[k+2]*(1+.24*(mass-1)),radius,blend)
 }
 v[1]+=smooth(140,185,y)*(1-smooth(210,245,y))*(mass-1)*8
 }else if(part==='leg'){
 const hip=axes[2][0]/(male?50:53)
 const f=smooth(230,265,y)*(1-smooth(285,369,y))
 const width=1+(mass-1)*(.18+.61*(1-smooth(410,482,y)))
 v[0]+=f*limit(hip-1,-.15,.18)*20+Math.max(mass-1,0)*18
 v[2]*=mix(width,hip,.65*f)
 v[3]*=mix(width,hip,.44*f)
 if(y<255){v[2]*=smooth(220,258,y);v[3]*=smooth(220,258,y)}
 }else if(part==='arm'||part==='hand'){
 v[0]+=smooth(99,160,y)*((mass-1)*28+Math.max(0,axes[2][0]-54)*.65)
 const w=1+(mass-1)*(.8-.65*smooth(200,270,y))
 v[2]*=w;v[3]*=w
 }
}
// Project elliptical sections into a transparent drafting view. The
// silhouette follows the tangents, while meridians rotate with the model.
export function renderWireframe(ctx:CanvasRenderingContext2D,parts:Parts,c:number,s:number,dark:boolean){
 ctx.clearRect(0,0,ctx.canvas.width,ctx.canvas.height)
 ctx.save()
 ctx.scale(2,2)
 ctx.lineJoin='round'
 ctx.lineCap='round'
 ctx.strokeStyle=dark?'#8ecaff':'#206bd0'
 function stroke(path:Path2D,width:number,alpha:number,dash:number[]){
  ctx.lineWidth=width
  ctx.globalAlpha=alpha
  ctx.setLineDash(dash)
  ctx.stroke(path)
 }
 const outline=new Path2D(),near=new Path2D(),far=new Path2D(),rings=new Path2D()
 for(const section of parts){
  const fine=section.kind==='hand'||section.kind==='ear'
  const large=section.kind==='torso'||section.kind==='leg'
  if(section.length<1)continue
  for(const sign of [-1,1]){
   for(let i=0;i<section.length;i+=2){
    const [row,x,z,a,b]=section[i]
    const u=200+x*c+z*s+sign*Math.hypot(a*c,b*s)
    if(i===0)outline.moveTo(u,row/2)
    else outline.lineTo(u,row/2)
   }
  }
  if(fine||section.length<40)continue
  for(let i=0;i<section.length;i++){
   const [row,x,z,a,b]=section[i]
   if(row%22!==0||a<6)continue
   const cx=200+x*c+z*s,r=Math.hypot(a*c,b*s)
   rings.moveTo(cx-r,row/2)
   rings.bezierCurveTo(cx-r*.6,row/2+b*.15,cx+r*.6,row/2+b*.15,cx+r,row/2)
   far.moveTo(cx-r,row/2)
   far.bezierCurveTo(cx-r*.6,row/2-b*.15,cx+r*.6,row/2-b*.15,cx+r,row/2)
  }
  const count=large?10:6
  for(let j=0;j<count;j++){
   const t=j*Math.PI*2/count,dx=Math.sin(t),dz=Math.cos(t)
   const path=dz*c-dx*s>=0?near:far
   for(let i=0;i<section.length;i+=3){
    const [row,x,z,a,b]=section[i]
    const u=200+(x+dx*a)*c+(z+dz*b)*s
    if(i===0)path.moveTo(u,row/2)
    else path.lineTo(u,row/2)
   }
  }
 }
 stroke(far,.8,.18,[1,3])
 stroke(near,.95,.46,[2,3])
 stroke(rings,1,.55,[2.5,2.3])
 stroke(outline,1.65,.94,[4,3])
 ctx.restore()
}
