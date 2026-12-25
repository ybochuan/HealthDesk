// Shared E4 simulated CSS-pixel matrix. This never asserts native Windows DPI or network behavior.
const assert = require('node:assert/strict')
const matrix720 = ['zh', 'en'].flatMap(lang => ['light', 'dark'].map(theme => [lang, theme, 1280, 720]))

async function checkView(page, lang, theme, width, height) {
  const state = await page.evaluate(() => {
    const el = document.documentElement
    return [el.lang, el.getAttribute('theme-mode'), el.classList.contains('dark'), innerWidth, innerHeight,
      matchMedia('(prefers-reduced-motion: reduce)').matches]
  })
  assert.deepEqual(state, [lang === 'zh' ? 'zh-CN' : 'en-US', theme, theme === 'dark', width, height, true])
}

// Permit static build assets from this one ephemeral origin only (not model loopback URLs).
async function loopbackAssetsOnly(page, origin, attempted) {
  await page.route('**/*', route => {
    const url = route.request().url()
    if (route.request().method() === 'GET' && new URL(url).origin === origin) return route.continue()
    attempted.push('http:' + route.request().method())
    return route.abort()
  })
  await page.routeWebSocket(/.*/, route => {
    attempted.push('websocket')
    route.close()
  })
}

// Verify a real localized action (not just its parent card) can scroll into view and be hit.
async function checkAction(locator) {
  await locator.scrollIntoViewIfNeeded()
  const result = await locator.evaluate(el => {
    const rect = el.getBoundingClientRect(), style = getComputedStyle(el)
    const hit = document.elementFromPoint(rect.x + rect.width / 2, rect.y + rect.height / 2)
    return {
      reachable: Boolean(hit && el.contains(hit)) && rect.left >= -1 && rect.right <= innerWidth + 1 &&
        rect.top >= -1 && rect.bottom <= innerHeight + 1,
      fits: el.scrollWidth <= el.clientWidth + 1 && el.scrollHeight <= el.clientHeight + 1,
      reduced: style.animationName === 'none' && style.transitionDuration === '0s',
    }
  })
  assert.deepEqual(result, {reachable: true, fits: true, reduced: true}, await locator.innerText())
}
// Programmatic focus may be outside a clipped scroll pane even though activeElement is right.
// Do not use Playwright scrollIntoView here: it would repair precisely the regression we test.
async function checkFocusedAction(locator) {
  const result = await locator.evaluate(el => {
    const r = el.getBoundingClientRect()
    const hit = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)
    return {focused: document.activeElement === el, visible: Boolean(hit && el.contains(hit))}
  })
  assert.deepEqual(result, {focused: true, visible: true}, await locator.innerText())
}
module.exports = {matrix720, checkView, checkAction, checkFocusedAction, loopbackAssetsOnly}
