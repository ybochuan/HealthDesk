export function keepModalTab(root: HTMLElement, event: KeyboardEvent) {
 if (event.key !== 'Tab' || event.defaultPrevented) return
 const stops = Array.from(root.querySelectorAll<HTMLElement>(
  'button, input, select, textarea, a[href], [tabindex]',
 )).filter(el => el.tabIndex >= 0 && !el.matches(':disabled') &&
  !el.closest('[inert]') && el.getClientRects().length &&
  getComputedStyle(el).visibility === 'visible')
 const edge = event.shiftKey ? stops[0] : stops.at(-1)
 if (edge && document.activeElement !== edge && document.activeElement !== root) return
 event.preventDefault()
 const target = event.shiftKey ? stops.at(-1) : stops[0]
 ;(target ?? root).focus()
}
