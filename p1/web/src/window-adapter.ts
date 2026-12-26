import { invoke, isTauri } from '@tauri-apps/api/core'
import { LogicalSize, PhysicalPosition, PhysicalSize } from '@tauri-apps/api/dpi'
import { currentMonitor, getCurrentWindow, primaryMonitor } from '@tauri-apps/api/window'
import type { Position, Rect, Size, WorkArea } from './window-geometry.ts'
import type { WindowSurface } from './window-surface.ts'

export type ResizeDirection = 'North'|'NorthEast'|'East'|'SouthEast'|'South'|'SouthWest'|'West'|'NorthWest'
export type WindowAppearance = 'system-rounded'|'custom-rounded'|'rectangular'|'system-default'
export type WindowSnapshot = {
  monitor:WorkArea; rect:Rect; inner:Size; scale:number; maximized:boolean; minimized:boolean; visible:boolean
}
export interface WindowAdapter {
  read():Promise<WindowSnapshot>
  listen(changed:()=>void):Promise<()=>void>
  appearance(surface:Exclude<WindowSurface,'reference'>):Promise<WindowAppearance>
  setResizable(value:boolean):Promise<void>
  setMaximizable(value:boolean):Promise<void>
  setMinimum(size:Size|null):Promise<void>
  setSize(size:Size):Promise<void>
  setPosition(position:Position):Promise<void>
  unmaximize():Promise<void>
  minimize():Promise<void>
  toggleMaximize():Promise<void>
  close():Promise<void>
  startDragging():Promise<void>
  startResizeDragging(direction:ResizeDirection):Promise<void>
}

/** A browser preview has no HWND; inject a synthetic adapter explicitly in tests. */
export function nativeWindowAdapter():WindowAdapter|null {
  if (!isTauri()) return null
  const win = getCurrentWindow()
  return {
    async read() {
      const [display, pos, size, inner, scale, maximized, minimized, visible] = await Promise.all([
        currentMonitor().then(m=>m ?? primaryMonitor()),win.outerPosition(),win.outerSize(),win.innerSize(),
        win.scaleFactor(),win.isMaximized(),win.isMinimized(),win.isVisible()
      ])
      if (!display || !display.workArea || !(display.scaleFactor>0) || !(display.workArea.size.width>0) || !(display.workArea.size.height>0)) {
        throw new Error('noWorkArea')
      }
      const a=display.workArea
      return {monitor:{x:a.position.x,y:a.position.y,width:a.size.width,height:a.size.height,scale:display.scaleFactor},
        rect:{x:pos.x,y:pos.y,width:size.width,height:size.height},inner:{width:inner.width,height:inner.height},scale,maximized,minimized,visible}
    },
    async listen(notify) {
      // Hooks are acquired sequentially so an ACL/OS error cannot leave partially registered listeners behind.
      const stops:(()=>void)[]=[]
      const dispose=()=>{for(const off of stops.splice(0)) off()}
      try {
        stops.push(await win.onResized(notify)); stops.push(await win.onMoved(notify))
        stops.push(await win.onScaleChanged(notify)); stops.push(await win.onFocusChanged(notify))
        return dispose
      } catch(e) {dispose(); throw e}
    },
    appearance:surface=>invoke('set_window_surface',{surface}),
    setResizable:value=>win.setResizable(value),setMaximizable:value=>win.setMaximizable(value),
    setMinimum:size=>win.setMinSize(size ? new LogicalSize(size.width,size.height) : null),
    setSize:size=>win.setSize(new PhysicalSize(size.width,size.height)),
    setPosition:pos=>win.setPosition(new PhysicalPosition(pos.x,pos.y)),
    unmaximize:()=>win.unmaximize(), minimize:()=>win.minimize(),toggleMaximize:()=>win.toggleMaximize(),
    close:()=>win.close(),startDragging:()=>win.startDragging(),startResizeDragging:d=>win.startResizeDragging(d)
  }
}
