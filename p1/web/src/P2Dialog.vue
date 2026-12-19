<script setup lang="ts">
import { useId } from 'vue'
import Dialog from 'tdesign-vue-next/es/dialog'

defineOptions({ inheritAttrs: false })
const id = 'p2-dialog-' + useId()
const captionId = id + '-title'

function opened() {
  const dialog = document.querySelector<HTMLElement>('.' + CSS.escape(id))
  if (!dialog) return
  const header = dialog.querySelector<HTMLElement>('.t-dialog__header-content') ??
    dialog.querySelector<HTMLElement>('.t-dialog__header')
  dialog.setAttribute('role', 'dialog')
  dialog.setAttribute('aria-modal', 'true')
  if (header) {
    header.id = captionId
    dialog.setAttribute('aria-labelledby', captionId)
  }
  dialog.tabIndex = -1
  dialog.focus({ preventScroll: true })
  dialog.onkeydown = (event) => {
    if (event.key !== 'Tab' || event.defaultPrevented) return
    const stops = Array.from(dialog.querySelectorAll<HTMLElement>(
      'button, input, select, textarea, a[href], [tabindex]',
    )).filter(el => el.tabIndex >= 0 && !el.matches(':disabled') &&
      !el.closest('[inert]') && el.getClientRects().length &&
      getComputedStyle(el).visibility === 'visible')
    const edge = event.shiftKey ? stops[0] : stops.at(-1)
    if (document.activeElement !== edge && document.activeElement !== dialog) return
    event.preventDefault()
    const target = event.shiftKey ? stops.at(-1) : stops[0]
    ;(target ?? dialog).focus()
  }
}
</script>

<template>
  <Dialog v-bind="$attrs" :dialog-class-name="'p2-form-dialog ' + id" placement="center" @opened="opened">
    <slot />
  </Dialog>
</template>
