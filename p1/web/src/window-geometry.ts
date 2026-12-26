import type { WindowSurface } from './window-surface.ts'

export type Size = {width: number; height: number}
export type Position = {x: number; y: number}
export type Rect = Size & Position
/** Physical screen coordinates; origin can be negative. */
export type WorkArea = Rect & {scale: number}
export type Remembered = Rect & {scale?: number}
const between = (v: number, a: number, b: number) => Math.max(a, Math.min(b, Math.round(v)))

export function sameArea(a: WorkArea, b: WorkArea) {
  return a.x===b.x && a.y===b.y && a.width===b.width && a.height===b.height && a.scale===b.scale
}
export function planGeometry(surface: WindowSurface, area: WorkArea, previous?: Remembered | null, authHeight = 482, authFrame:Size={width:0,height:0}) {
  const scale = area.scale
  const pad = Math.round(12 * scale)
  const usable = (span: number) => Math.max(1, span - 2 * pad)
  const workspace = surface !== 'auth'
  // The minimum is logical, while outer position and target dimensions are physical.
  const min = {
    width: Math.min(700, Math.floor(usable(area.width) / scale)),
    height: Math.min(400, Math.floor(usable(area.height) / scale))
  }
  const fit = (value:number, span:number, floor:number) =>
    between(value, workspace ? Math.max(1,Math.round(floor * scale)) : 1, usable(span))
  const old = workspace ? previous : null
  const width = fit(old ? old.width * scale / (old.scale || scale) : (workspace ? 1280*scale : 890*scale+authFrame.width), area.width, min.width)
  const height = fit(old ? old.height * scale / (old.scale || scale) : (workspace ? 810*scale : authHeight*scale+authFrame.height), area.height, min.height)
  // Re-anchor detached displays. Keep a reachable previous desktop placement; don't clamp negative origins to zero.
  const overlaps = old && old.x < area.x+area.width && old.x+old.width > area.x && old.y < area.y+area.height && old.y+old.height > area.y
  const x = between(overlaps ? old.x : area.x + (area.width-width)/2, area.x, area.x+area.width-width)
  const y = between(overlaps ? old.y : area.y + (area.height-height)/2, area.y, area.y+area.height-height)
  return {x,y,width,height,min}
}
