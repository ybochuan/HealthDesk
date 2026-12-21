<script setup lang="ts">
import { nextTick, ref, useId, watch } from 'vue'
import Dialog from 'tdesign-vue-next/es/dialog'
import { useI18n } from 'vue-i18n'
import {keepModalTab} from './modal-focus'

defineOptions({ inheritAttrs: false })
const props = defineProps<{visible:boolean}>()
const { t } = useI18n()
const id = 'p2-dialog-' + useId()
const captionId = id + '-title'
const anchor = ref<HTMLElement>()
let endOpeningTab: (() => void) | undefined

function opened() {
  if (!props.visible) return
  const dialog = anchor.value?.closest<HTMLElement>('.t-dialog')
  if (!dialog?.getClientRects().length) return
  const header = dialog.querySelector<HTMLElement>('.t-dialog__header-content') ??
    dialog.querySelector<HTMLElement>('.t-dialog__header')
  dialog.setAttribute('role', 'dialog')
  dialog.setAttribute('aria-modal', 'true')
  if (header) {
    header.id = captionId
    dialog.setAttribute('aria-labelledby', captionId)
  }
  dialog.tabIndex = -1
  const close = dialog.querySelector<HTMLElement>('.t-dialog__close')
  if (close) {
    close.tabIndex = 0
    close.setAttribute('role', 'button')
    close.setAttribute('aria-label', t('close'))
    close.onkeydown = (event) => {
      if (event.key === 'Enter' || event.key === ' ') {
        event.preventDefault()
        close.click()
      }
    }
  }
  const initial = dialog.querySelector<HTMLElement>('[data-dialog-initial-focus], [data-dialog-initial-field] input')
  if (!dialog.contains(document.activeElement)) {
    if (initial) initial.focus()
    else dialog.focus({ preventScroll: true })
  }
  dialog.onkeydown = (event) => keepModalTab(dialog,event)
  if (dialog.contains(document.activeElement)) endOpeningTab?.()
}
// TDesign may mount its card a tick after changing visible. Guard Tab until it owns focus.
watch(() => props.visible, (visible, _, cleanup) => {
  if (!visible) return
  const openingTab = (event: KeyboardEvent) => {
    if (event.key !== 'Tab' || event.defaultPrevented) return
    const dialog = anchor.value?.closest<HTMLElement>('.t-dialog')
    if (dialog?.contains(document.activeElement)) return
    opened()
    event.preventDefault()
  }
  document.addEventListener('keydown', openingTab, true)
  endOpeningTab = () => document.removeEventListener('keydown', openingTab, true)
  cleanup(endOpeningTab)
}, {immediate:true, flush:'sync'})
watch([() => props.visible, anchor], () => void nextTick(opened), {flush:'post'})
</script>

<template>
  <Dialog v-bind="$attrs" :visible="visible" :dialog-class-name="'p2-form-dialog ' + id" placement="center" @opened="opened">
    <span ref="anchor" hidden aria-hidden="true" />
    <slot />
  </Dialog>
</template>
