export type WindowSurface = 'auth' | 'workspace' | 'reference'

export interface SurfaceFacts {
  publicReader?: boolean
  locked: boolean
  locking: boolean
  memberOpen: boolean
  familyPanelOpen: boolean
  transitioning: boolean
}

/** Projection of App's visible branch, never an authentication or authorization decision. */
export function resolveWindowSurface(facts: SurfaceFacts, previous: WindowSurface = 'auth'): WindowSurface {
  if (facts.locking) return 'auth'
  if (facts.publicReader && !facts.memberOpen && !facts.familyPanelOpen && !facts.transitioning) return 'reference'
  if (facts.locked) return 'auth'
  if (facts.transitioning) return previous
  return facts.memberOpen || facts.familyPanelOpen ? 'workspace' : 'auth'
}
