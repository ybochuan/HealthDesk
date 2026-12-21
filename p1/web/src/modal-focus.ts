// Chromium can report layout rectangles for controls in a closed <details>
// even though the browser skips them during sequential keyboard navigation.
function visibleInDisclosure(el:HTMLElement) {
 for(let closed=el.closest('details:not([open])');closed;closed=closed.parentElement?.closest('details:not([open])')??null){
  if(!closed.querySelector(':scope > summary:first-child')?.contains(el))return false
 }
 return true
}

export function keepModalTab(root: HTMLElement, event: KeyboardEvent) {
 if (event.key !== 'Tab' || event.defaultPrevented) return
 const stops = Array.from(root.querySelectorAll<HTMLElement>(
  'button, input, select, textarea, a[href], details > summary:first-child, [tabindex]',
 )).filter(el => el.tabIndex >= 0 && !el.matches(':disabled') &&
  !el.closest('[inert]') && visibleInDisclosure(el) && el.getClientRects().length &&
  getComputedStyle(el).visibility === 'visible')
 const edge = event.shiftKey ? stops[0] : stops.at(-1)
 if (edge && document.activeElement !== edge && document.activeElement !== root) return
 event.preventDefault()
 const target = event.shiftKey ? stops.at(-1) : stops[0]
 ;(target ?? root).focus()
}
