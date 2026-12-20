const smooth=(lo,hi,y)=>{
 const f=limit((y-lo)/(hi-lo),0,1)
 return f*f*(3-2*f)
}
const mix=(a,b,f)=>a+(b-a)*f
function shapeBand(v,y,part,p){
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
function renderWireframe(ctx,parts,c,s){
 ctx.clearRect(0,0,ctx.canvas.width,ctx.canvas.height)
 ctx.save()
 ctx.scale(2,2)
 ctx.lineJoin='round'
 ctx.lineCap='round'
 ctx.strokeStyle=dark?'#8ecaff':'#206bd0'
 function stroke(path,width,alpha,dash){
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
