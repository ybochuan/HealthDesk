import { computed, onBeforeUnmount, onMounted, readonly, ref, shallowRef, watch, type Ref } from 'vue'
import { nativeWindowAdapter, type ResizeDirection, type WindowAdapter, type WindowAppearance, type WindowSnapshot } from './window-adapter.ts'
import { planGeometry, sameArea, type Remembered, type WorkArea } from './window-geometry.ts'
import type { WindowSurface } from './window-surface.ts'
import {validNormalBounds,type WindowMemory} from './window-memory.ts'

/** This controller only manages display. Never derive an archive/session grant from appliedSurface. */
export function createWindowController(adapter: WindowAdapter|null,memory?:WindowMemory) {
  const desired = ref<WindowSurface|null>(null), applied = ref<WindowSurface|null>(null)
  const actual = shallowRef<WindowSnapshot|null>(null), appearanceMode=ref<WindowAppearance|null>(null)
  const actionError=ref<null|'unavailable'>(null), listenerFailed=ref(false)
  const error=computed(()=>listenerFailed.value ? 'unavailable' : actionError.value)
  const maximized=computed(()=>actual.value?.maximized ?? false)
  let dead=false, epoch=0, subscribing:Promise<void>|null=null, stop:(()=>void)|null=null
  let remembering=false,memoryTimer:ReturnType<typeof setTimeout>|undefined,lastSaved='',memoryError=ref(false)
  let lastNormal:Remembered|null=null, knownArea:WorkArea|null=null, failedArea:WorkArea|null=null
  let authShape=''
  function flushMemory(){
    if(memoryTimer!==undefined){clearTimeout(memoryTimer);memoryTimer=undefined}
    if(!remembering||!memory||!lastNormal)return
    const next=validNormalBounds(lastNormal)
    if(!next)return
    const key=JSON.stringify(next)
    if(key===lastSaved)return
    memoryError.value=!memory.write(next)
    if(!memoryError.value)lastSaved=key
  }
  function rememberNormal(s:WindowSnapshot){
    if(s.maximized||s.minimized||!s.visible)return
    const r=validNormalBounds({...s.rect,scale:s.scale})
    if(!r)return
    lastNormal=r
    if(remembering&&memory){if(memoryTimer!==undefined)clearTimeout(memoryTimer);memoryTimer=setTimeout(flushMemory,180)}
  }
  function setRemembering(on:boolean){
    if(on===remembering)return
    remembering=on;lastSaved='';memoryError.value=false
    if(on){
      if(!lastNormal&&memory){const stored=validNormalBounds(memory.read());if(stored)lastNormal=stored}
      if(applied.value==='workspace'&&actual.value)rememberNormal(actual.value)
    }else{
      if(memoryTimer!==undefined){clearTimeout(memoryTimer);memoryTimer=undefined}
      if(memory)memoryError.value=!memory.clear()
    }
  }
  const shape=(s:WindowSnapshot)=>[s.rect.width,s.rect.height,s.scale].join(':')
  let authHeight=482, measurement=0, refreshing=false, refreshAgain=false
  let timer:ReturnType<typeof setTimeout>|undefined
  let jobs:Promise<void>=Promise.resolve()
  const valid=(id:number)=>!dead && id===epoch
  function queue(id:number, job:()=>Promise<void>) {
    jobs=jobs.then(async()=>{
      if(!valid(id) || !adapter) return
      try {await job()} catch { if(valid(id)) actionError.value='unavailable' }
    })
    return jobs
  }
  async function read(id:number) {
    const value=await adapter!.read()
    if(valid(id)) actual.value=value
    return value
  }
  async function appearance(id:number,surface:Exclude<WindowSurface,'reference'>) {
    const mode=await adapter!.appearance(surface)
    if(valid(id)) appearanceMode.value=mode
  }
  async function geometry(id:number, current:WindowSnapshot, surface:WindowSurface, previous:Remembered|null, keepPosition=false) {
    // Auth's intrinsic dimensions are client pixels. Keep all screen positioning
    // and remembered workspace bounds in physical outer-window coordinates.
    const frame=surface==='auth'?{
      width:Math.max(0,current.rect.width-current.inner.width),
      height:Math.max(0,current.rect.height-current.inner.height)
    }:{width:0,height:0}
    const box=planGeometry(surface,current.monitor,previous,authHeight,frame)
    const size={width:box.width-frame.width,height:box.height-frame.height}
    if(size.width<1||size.height<1) throw new Error('noWorkArea')
    if(keepPosition) {
      const m=current.monitor,r=current.rect
      box.x=Math.max(m.x,Math.min(r.x,m.x+m.width-box.width)); box.y=Math.max(m.y,Math.min(r.y,m.y+m.height-box.height))
    }
    if(!valid(id)) return
    if(surface!=='auth') await adapter!.setMinimum(box.min)
    // Tolerate sub-logical-pixel roundoff. Normal move/resize events never reset geometry.
    if(!valid(id)) return
    const measured=surface==='auth'?current.inner:current.rect
    const resized=Math.abs(measured.width-size.width)>current.monitor.scale || Math.abs(measured.height-size.height)>current.monitor.scale
    const moved=Math.abs(current.rect.x-box.x)>1 || Math.abs(current.rect.y-box.y)>1
    if(resized) await adapter!.setSize(size)
    if(!valid(id)) return
    if(moved) await adapter!.setPosition({x:box.x,y:box.y})
    return resized||moved
  }
  async function apply(id:number, surface:WindowSurface) {
    const a=adapter!
    let current=await read(id)
    let settled:WindowSnapshot|undefined
    if(!valid(id)) return
    if (applied.value==='workspace' && !current.maximized && !current.minimized && current.visible)
      {rememberNormal(current);flushMemory()}
    // Even if superseded halfway through, a new transition will replay all constraints and converge.
    applied.value=null
    if(surface!=='auth') {
      await appearance(id,'workspace'); if(!valid(id)) return
      await a.setResizable(true); if(!valid(id)) return
      await a.setMaximizable(true); if(!valid(id)) return
      await geometry(id,current,surface,surface==='workspace'?lastNormal:null)
    } else {
      if(current.maximized) {
        await a.unmaximize(); if(!valid(id)) return
        current=await read(id); if(!valid(id)) return
      }
      await a.setMaximizable(false); if(!valid(id)) return
      await a.setResizable(false); if(!valid(id)) return
      await a.setMinimum(null); if(!valid(id)) return
      // Resizability and native shadow can each alter the non-client frame.
      current=await read(id); if(!valid(id)) return
      await geometry(id,current,surface,null); if(!valid(id)) return
      await appearance(id,'auth'); if(!valid(id)) return
      const rounded=await read(id); if(!valid(id)) return
      // One bounded reconciliation after DWM changes frame insets. The region
      // candidate must be applied last on the corrected outer bounds.
      // A hidden (tray) window can be sized without showing or unlocking it.
      if(!rounded.minimized && await geometry(id,rounded,surface,null)){
        if(!valid(id)) return
        await appearance(id,'auth')
      }else{
        // No native write followed this measured rounded state. Reuse it rather
        // than dispatching another full snapshot; resize/DPI events still refresh.
        settled=rounded
      }
    }
    if(!valid(id)) return
    const final=settled??await read(id); if(!valid(id)) return
    knownArea=final.monitor; failedArea=null; authShape=surface==='auth' ? shape(final) : ''; applied.value=surface; actionError.value=null
    if(surface==='workspace')rememberNormal(final)
  }
  function setSurface(surface:WindowSurface, force=false) {
    if(dead || (desired.value===surface && !force)) return jobs
    desired.value=surface
    const id=++epoch
    return queue(id,()=>apply(id,surface))
  }
  // A control/query failure is not a surface transition. Replaying apply() here would
  // transiently clear appliedSurface, unmount the live workbench and lose unsaved edits.
  async function retry() {
    const id=epoch
    if(listenerFailed.value || subscribing) await mount()
    if(!valid(id) || !desired.value) return
    await (applied.value===desired.value ? refresh(true) : setSurface(desired.value,true))
  }
  function refresh(recover=false) {
    const id=epoch
    return queue(id, async()=>{
      const current=await read(id)
      if(!valid(id) || !applied.value) return
      if(current.minimized || !current.visible) {
        if(recover && !failedArea) actionError.value=null
        return
      }
      const areaChanged=knownArea && !sameArea(knownArea,current.monitor)
      // A failed write can itself emit a resize. Don't spin; an explicit retry or a different monitor unblocks it.
      if(areaChanged && !recover && failedArea && sameArea(failedArea,current.monitor)) return
      // Only reflow on a real work-area/DPI change; do not fight a user dragging or resizing on the same monitor.
      if(areaChanged) {
        failedArea=current.monitor
        if(!current.maximized) {
          if(applied.value==='auth') {
            await geometry(id,current,'auth',null,true)
          } else {
            // Leave partially spanning user-dragged windows alone if the monitor can contain their current size.
            const m=current.monitor,r=current.rect
            const fits=r.width<=m.width && r.height<=m.height && r.x<m.x+m.width && r.x+r.width>m.x && r.y<m.y+m.height && r.y+r.height>m.y
            if(fits) await adapter!.setMinimum(planGeometry('workspace',m).min)
            else await geometry(id,current,'workspace',{...r,scale:current.scale})
          }
        } else if(applied.value!=='auth') await adapter!.setMinimum(planGeometry('workspace',current.monitor).min)
      }
      if(valid(id) && applied.value==='auth') {
        const settled=areaChanged ? await read(id) : current
        await synchronizeAuthShape(id,settled)
      }
      if(!valid(id)) return
      knownArea=current.monitor; failedArea=null
      if(recover) actionError.value=null
      if(applied.value==='workspace' && !current.maximized && !areaChanged)
        rememberNormal(current)
    })
  }
  async function synchronizeAuthShape(id:number,snapshot:WindowSnapshot) {
    const stamp=shape(snapshot)
    if(!valid(id) || applied.value!=='auth' || snapshot.minimized || !snapshot.visible || authShape===stamp) return
    await appearance(id,'auth')
    if(valid(id)) authShape=stamp
  }
  function changed() {
    if(dead) return
    if(refreshing) {refreshAgain=true;return}
    if(timer!==undefined) return
    timer=setTimeout(()=>{
      timer=undefined; refreshing=true
      void refresh().finally(()=>{
        refreshing=false
        if(refreshAgain) {refreshAgain=false; changed()}
      })
    },32)
  }
  /** Optional intrinsic content height INCLUDING title bar and padding, never viewport height. */
  function setAuthContentHeight(height:number|null) {
    if(height!==null && !Number.isFinite(height)) return Promise.resolve()
    const next=Math.max(482,Math.round(height ?? 482))
    if(next===authHeight) return jobs
    authHeight=next
    const rev=++measurement,id=epoch
    if(desired.value!=='auth') return jobs
    return queue(id,async()=>{
      if(rev!==measurement || applied.value!=='auth') return
      const current=await read(id)
      if(!valid(id) || rev!==measurement || current.minimized) return
      await geometry(id,current,'auth',null,true)
      if(valid(id)) await synchronizeAuthShape(id,await read(id))
    })
  }
  function mount():Promise<void> {
    if(dead || !adapter || stop) return Promise.resolve()
    // Concurrent mounts/retries share one subscription; geometry success alone cannot clear its failure.
    if(subscribing) return subscribing
    subscribing=Promise.resolve().then(async()=>{
      if(dead) return
      try {
        const release=await adapter.listen(changed)
        if(dead) release()
        else {stop=release; listenerFailed.value=false}
      } catch {if(!dead) listenerFailed.value=true}
    }).finally(()=>{subscribing=null})
    return subscribing
  }
  function dispose() {
    flushMemory();dead=true; ++epoch; if(timer!==undefined) clearTimeout(timer)
    if(stop) {stop(); stop=null}
  }
  async function immediate(action:()=>Promise<void>) {
    if(dead || !adapter) return
    const id=epoch
    try {await action()} catch {if(valid(id)) actionError.value='unavailable'}
  }
  const workReady=()=>!!desired.value && desired.value!=='auth' && applied.value===desired.value
  return {
    actual:readonly(actual), appearanceMode:readonly(appearanceMode), appliedSurface:readonly(applied), desiredSurface:readonly(desired), maximized, error:readonly(error),
    available:adapter!==null,memoryError:readonly(memoryError),setRemembering,setSurface,setAuthContentHeight,retry,refresh,mount,dispose,
    minimize:()=>immediate(()=>adapter!.minimize()),close:()=>{flushMemory();return immediate(()=>adapter!.close())},
    startDragging:()=>immediate(()=>adapter!.startDragging()),
    startResizeDragging:(direction:ResizeDirection)=>workReady()&&!maximized.value
      ? immediate(()=>adapter!.startResizeDragging(direction)) : Promise.resolve(),
    toggleMaximize:()=>{
      const id=epoch
      return queue(id,async()=>{ if(!workReady()) return; await adapter!.toggleMaximize(); if(valid(id)) await read(id) })
    }
  }
}

export function useWindowController(surface:Readonly<Ref<WindowSurface>>,adapter:WindowAdapter|null=nativeWindowAdapter(),memory?:WindowMemory) {
  const c=createWindowController(adapter,memory)
  let stopWatch:(()=>void)|undefined
  onMounted(()=>{void c.mount(); stopWatch=watch(surface,s=>void c.setSurface(s),{immediate:true,flush:'sync'})})
  onBeforeUnmount(()=>{stopWatch?.(); c.dispose()})
  return c
}
