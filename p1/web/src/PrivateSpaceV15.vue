<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useI18n } from 'vue-i18n'
import { FileDown, KeyRound, LockKeyhole, Paperclip, Plus, ShieldCheck } from 'lucide-vue-next'
import { activityTime, elapsedSince } from './inactivity'

type ModuleCode = 'card' | 'cabinet'
type Action = 'create' | 'edit' | 'void' | 'restore' | 'attach' | 'detach' | 'link' | 'unlink'
type Asset = { id: string; name: string; size: number; digest: string }
type Revision = { action: Action; at: string; text: string; reason: string; file?: Asset; target?: string }
type BookRecord = { id: string; revisions: Revision[] }
type Book = {
  legacy: boolean
  format: number
  stamp: string
  records: BookRecord[]
  daily: unknown[]
  links: [string, string][]
  attached: string[]
}
type ModuleStatus = { code: ModuleCode; exists: boolean; enabled: boolean }
type Grant = { nonce: string; book: Book }
type Preview = { url: string; file: Asset; owner: string }
type PendingInit = { module: ModuleCode; code: string; confirm: string; stage: 'key' | 'confirm' }

const props = defineProps<{ token: string; member: string }>()
const emit = defineEmits<{ close: []; lock: [] }>()
const { t } = useI18n()

const modules = ref<ModuleStatus[]>([])
const active = ref<ModuleCode>('card')
const grants = reactive<Partial<Record<ModuleCode, Grant>>>({})
const previews = reactive<Partial<Record<ModuleCode, Preview>>>({})
const errors = reactive<Record<ModuleCode, string>>({ card: '', cabinet: '' })
const exported = reactive<Record<ModuleCode, string>>({ card: '', cabinet: '' })
const newNote = reactive<Record<ModuleCode, string>>({ card: '', cabinet: '' })
const loading = ref(true)
const busy = ref(false)
const activeBusy = ref<ModuleCode | ''>('')
const previewBusy = ref<ModuleCode | ''>('')
const globalError = ref('')
const pendingInit = ref<PendingInit | null>(null)
const auth = reactive({ secret: '', recovery: false })
const setup = reactive({ pass: '', again: '', note: '' })
const attach = reactive<{ owner: string; reason: string; file: File | null }>({
  owner: '',
  reason: '',
  file: null,
})

const versions: Record<ModuleCode, number> = { card: 0, cabinet: 0 }
let alive = true
let timer: ReturnType<typeof setInterval> | undefined
let start = activityTime()
let picker = false

const status = computed(() => modules.value.find((m) => m.code === active.value))
const grant = computed(() => grants[active.value])
const book = computed(() => grant.value?.book)
const preview = computed(() => previews[active.value])
const error = computed(() => errors[active.value])
const exportedName = computed(() => exported[active.value])
const records = computed(() => book.value?.records ?? [])
const activeRecords = computed(() => records.value.filter((r) => latest(r)?.action !== 'void'))
const waiting = computed(() => busy.value || loading.value)

function latest(record: BookRecord): Revision | undefined {
  return record.revisions.at(-1)
}

function files(record: BookRecord): Asset[] {
  const activeAssets = new Set(book.value?.attached ?? [])
  const seen = new Set<string>()
  const result: Asset[] = []
  for (const revision of record.revisions) {
    const file = revision.file
    if (!file || seen.has(file.id) || !activeAssets.has(file.id)) continue
    seen.add(file.id)
    result.push(file)
  }
  return result
}

function statusLabel(m: ModuleStatus): string {
  if (!m.exists) return t('pvNew')
  if (!m.enabled) return t('pvDisabled')
  return grants[m.code] ? t('pvUnlocked') : t('pvExists')
}

function ensureAttachTarget(module: ModuleCode, next: Book) {
  if (module !== active.value) return
  const valid = next.records.some((r) => r.id === attach.owner && latest(r)?.action !== 'void')
  if (!valid) {
    attach.owner = next.records.find((r) => latest(r)?.action !== 'void')?.id ?? ''
  }
}

function clearPreview(module: ModuleCode) {
  const current = previews[module]
  if (!current) return
  if (current.url.startsWith('blob:')) URL.revokeObjectURL(current.url)
  delete previews[module]
}

function clearModule(module: ModuleCode) {
  versions[module] += 1
  clearPreview(module)
  delete grants[module]
  exported[module] = ''
  newNote[module] = ''
  if (module === active.value) {
    auth.secret = ''
    auth.recovery = false
    attach.file = null
    attach.reason = ''
    attach.owner = ''
  }
}

function mapFailure(e: unknown, context: 'auth' | 'write' | 'preview' | 'export'): string {
  const code = typeof e === 'string' ? e : ''
  if (context === 'auth') {
    if (code === 'privateLocked' || code === 'invalid') return 'pvDenied'
  }
  if (code === 'invalid') return 'pvInvalid'
  if (code === 'privateFull') return 'pvFull'
  if (code === 'revisionConflict' || code === 'operationConflict') return 'pvConflict'
  if (code === 'exportUsed') return 'pvExportUsed'
  if (code === 'privateMissing') return 'pvMissing'
  if (code === 'privateFile') return 'privateFile'
  if (code === 'privateDuplicate') return 'privateDuplicate'
  if (code === 'privateLocked') return 'pvExpired'
  if (code === 'storage') return 'pvStorage'
  return 'pvError'
}

function fail(module: ModuleCode, e: unknown, context: 'auth' | 'write' | 'preview' | 'export') {
  const code = typeof e === 'string' ? e : ''
  if (code === 'locked') {
    dismiss()
    emit('lock')
    return
  }
  if (
    code === 'revoked' ||
    code === 'privateExpired' ||
    code === 'privateDisabled' ||
    (context !== 'auth' && code === 'privateLocked')
  ) {
    clearModule(module)
    errors[module] = context === 'export' ? 'pvExportCancelled' : 'pvExpired'
    return
  }
  errors[module] = mapFailure(e, context)
}

async function loadStatus() {
  try {
    const next = await invoke<ModuleStatus[]>('private15_status', { token: props.token })
    if (!alive) return
    modules.value = next
    if (!next.some((m) => m.code === active.value)) active.value = 'card'
  } catch (e) {
    if (!alive) return
    if (e === 'locked') {
      dismiss()
      emit('lock')
      return
    }
    globalError.value = mapFailure(e, 'auth')
  }
}

function resetTransient() {
  auth.secret = ''
  auth.recovery = false
  setup.pass = ''
  setup.again = ''
  setup.note = ''
  attach.owner = ''
  attach.reason = ''
  attach.file = null
}

function switchModule(code: ModuleCode) {
  if (busy.value || pendingInit.value || previewBusy.value) return
  if (code === active.value) return
  active.value = code
  resetTransient()
}

function beginPick() {
  picker = true
  errors[active.value] = ''
}

function picked(event: Event) {
  picker = false
  const input = event.target as HTMLInputElement
  const file = input.files?.[0] ?? null
  if (file && (file.type !== 'image/png' || file.size > 1024 * 1024)) {
    attach.file = null
    errors[active.value] = 'pvInvalid'
  } else {
    attach.file = file
  }
  input.value = ''
}

function pickerCancelled() {
  picker = false
}

function toBase64(bytes: Uint8Array): string {
  let binary = ''
  for (let i = 0; i < bytes.length; i += 8192) {
    binary += String.fromCharCode(...bytes.subarray(i, i + 8192))
  }
  return btoa(binary)
}

function operation(prefix: string): string {
  return `${prefix}-${crypto.randomUUID()}`
}

async function primaryAction() {
  if (busy.value || !alive) return
  if (pendingInit.value) {
    if (pendingInit.value.stage === 'key') {
      pendingInit.value.stage = 'confirm'
      pendingInit.value.confirm = ''
      await nextTick()
      document.querySelector<HTMLInputElement>('[data-test="pv-confirm"]')?.focus()
    } else {
      await confirmInit()
    }
    return
  }
  if (!status.value) return
  if (!status.value.enabled) {
    await enableModule()
    return
  }
  if (grants[active.value]) return
  if (status.value.exists) {
    await unlockModule()
  } else {
    await initModule()
  }
}

async function initModule() {
  const module = active.value
  const pass = setup.pass
  const again = setup.again
  const text = setup.note.trim()
  if ([...pass.trim()].length < 10 || pass !== again || !text) {
    errors[module] = 'psRequired'
    return
  }
  busy.value = true
  activeBusy.value = module
  errors[module] = ''
  globalError.value = ''
  try {
    const code = await invoke<string>('private15_init', { token: props.token, module, pass, text })
    if (!alive) return
    pendingInit.value = { module, code, confirm: '', stage: 'key' }
    setup.pass = ''
    setup.again = ''
    setup.note = ''
    await loadStatus()
  } catch (e) {
    if (alive) fail(module, e, 'auth')
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

async function confirmInit() {
  const pending = pendingInit.value
  if (!pending || busy.value) return
  const { module, code } = pending
  const confirm = pending.confirm.trim()
  if (confirm !== code) {
    errors[module] = 'psMismatch'
    return
  }
  busy.value = true
  activeBusy.value = module
  errors[module] = ''
  let nonce = ''
  try {
    nonce = await invoke<string>('private15_authorize', {
      token: props.token,
      module,
      secret: confirm,
      recovery: true,
    })
    const result = await invoke<Book>('private15_view', { token: props.token, module, nonce })
    if (!alive) return
    grants[module] = { nonce, book: result }
    pendingInit.value = null
    start = activityTime()
    ensureAttachTarget(module, result)
    await loadStatus()
  } catch (e) {
    if (nonce) void invoke('private15_revoke', { token: props.token, module, nonce }).catch(() => {})
    if (alive) fail(module, e, 'auth')
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

function toggleAuth() {
  auth.recovery = !auth.recovery
  auth.secret = ''
  errors[active.value] = ''
}

async function unlockModule() {
  const module = active.value
  if (!status.value?.exists || !status.value.enabled) return
  const secret = auth.recovery ? auth.secret.trim() : auth.secret
  if (!secret) {
    errors[module] = 'pvDenied'
    return
  }
  busy.value = true
  activeBusy.value = module
  errors[module] = ''
  globalError.value = ''
  let nonce = ''
  try {
    nonce = await invoke<string>('private15_authorize', {
      token: props.token,
      module,
      secret,
      recovery: auth.recovery,
    })
    const result = await invoke<Book>('private15_view', { token: props.token, module, nonce })
    if (!alive) return
    grants[module] = { nonce, book: result }
    auth.secret = ''
    auth.recovery = false
    start = activityTime()
    ensureAttachTarget(module, result)
    await loadStatus()
  } catch (e) {
    if (nonce) void invoke('private15_revoke', { token: props.token, module, nonce }).catch(() => {})
    if (alive) fail(module, e, 'auth')
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

async function addNote() {
  const module = active.value
  const current = grants[module]
  if (!current || busy.value) return
  const raw = newNote[module]
  const text = raw.trim()
  if (!text) {
    errors[module] = 'pvInvalid'
    return
  }
  const version = versions[module]
  busy.value = true
  activeBusy.value = module
  errors[module] = ''
  try {
    const ticket = await invoke<string>('private15_prepare_write', {
      token: props.token,
      module,
      nonce: current.nonce,
      operation: operation('pv-write'),
    })
    const result = await invoke<Book>('private15_confirm_write', {
      token: props.token,
      module,
      ticket,
      change: {
        stamp: current.book.stamp,
        action: 'create',
        id: '',
        text: raw,
        reason: '',
        target: '',
        name: '',
        data: '',
      },
    })
    if (!alive || versions[module] !== version) return
    current.book = result
    newNote[module] = ''
    start = activityTime()
    ensureAttachTarget(module, result)
    await loadStatus()
  } catch (e) {
    if (alive && versions[module] === version) fail(module, e, 'write')
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

async function attachOriginal() {
  const module = active.value
  const current = grants[module]
  const file = attach.file
  if (!current || !file || !attach.owner || !attach.reason.trim() || busy.value) {
    errors[module] = 'pvInvalid'
    return
  }
  const version = versions[module]
  busy.value = true
  activeBusy.value = module
  errors[module] = ''
  try {
    const bytes = new Uint8Array(await file.arrayBuffer())
    let data = toBase64(bytes)
    const ticket = await invoke<string>('private15_prepare_write', {
      token: props.token,
      module,
      nonce: current.nonce,
      operation: operation('pv-write'),
    })
    const result = await invoke<Book>('private15_confirm_write', {
      token: props.token,
      module,
      ticket,
      change: {
        stamp: current.book.stamp,
        action: 'attach',
        id: attach.owner,
        text: '',
        reason: attach.reason.trim(),
        target: '',
        name: file.name,
        data,
      },
    })
    data = ''
    if (!alive || versions[module] !== version) return
    current.book = result
    attach.file = null
    attach.reason = ''
    start = activityTime()
    ensureAttachTarget(module, result)
    await loadStatus()
  } catch (e) {
    if (alive && versions[module] === version) fail(module, e, 'write')
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

async function previewOriginal(module: ModuleCode, owner: string, file: Asset) {
  const current = grants[module]
  if (!current || previewBusy.value) return
  const version = versions[module]
  const nonce = current.nonce
  clearPreview(module)
  errors[module] = ''
  previewBusy.value = module
  try {
    const bytes = await invoke<ArrayBuffer>('private15_original', {
      token: props.token,
      module,
      nonce,
      owner,
      file: file.id,
    })
    if (!alive || versions[module] !== version || grants[module]?.nonce !== nonce) return
    const url = `data:image/png;base64,${toBase64(new Uint8Array(bytes))}`
    if (!alive || versions[module] !== version || grants[module]?.nonce !== nonce) return
    previews[module] = { url, file, owner }
  } catch (e) {
    if (alive && versions[module] === version) fail(module, e, 'preview')
  } finally {
    if (previewBusy.value === module) previewBusy.value = ''
  }
}

async function revokeModule(module: ModuleCode = active.value) {
  const current = grants[module]
  if (!current) return
  const nonce = current.nonce
  clearModule(module)
  errors[module] = ''
  try {
    await invoke('private15_revoke', { token: props.token, module, nonce })
  } catch (e) {
    if (e === 'locked') {
      dismiss()
      emit('lock')
      return
    }
  }
  await loadStatus()
}

async function disableModule() {
  const module = active.value
  if (busy.value) return
  busy.value = true
  activeBusy.value = module
  errors[module] = ''
  try {
    await invoke('private15_disable', { token: props.token, module })
    if (!alive) return
    clearModule(module)
    await loadStatus()
  } catch (e) {
    if (alive) fail(module, e, 'write')
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

async function enableModule() {
  const module = active.value
  if (busy.value) return
  busy.value = true
  activeBusy.value = module
  errors[module] = ''
  try {
    await invoke('private15_enable', { token: props.token, module })
    if (!alive) return
    await loadStatus()
  } catch (e) {
    if (alive) fail(module, e, 'auth')
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

async function exportModule() {
  const module = active.value
  const current = grants[module]
  if (!current || busy.value) return
  const version = versions[module]
  busy.value = true
  activeBusy.value = module
  errors[module] = ''
  exported[module] = ''
  try {
    const permit = await invoke<string>('private15_prepare_export', {
      token: props.token,
      module,
      nonce: current.nonce,
      operation: operation('pv-export'),
    })
    const name = await invoke<string>('private15_confirm_export', {
      token: props.token,
      module,
      permit,
    })
    if (!alive || versions[module] !== version) return
    exported[module] = name
    start = activityTime()
  } catch (e) {
    if (alive) {
      if (versions[module] !== version) errors[module] = 'pvExportCancelled'
      else fail(module, e, 'export')
    }
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

function closePreview() {
  clearPreview(active.value)
}

function expired(): boolean {
  if (!alive) return true
  if (elapsedSince(start, activityTime()) >= 300_000) {
    dismiss()
    return true
  }
  return false
}

function onVisibility() {
  if (document.hidden) dismiss()
}

function onBlur() {
  if (!picker) dismiss()
}

function onPageHide() {
  dismiss()
}

function onFocus() {
  expired()
}

function revokeAll(pending: [ModuleCode, string][]) {
  if (!pending.length) return
  void Promise.allSettled(
    pending.map(([module, nonce]) =>
      invoke('private15_revoke', { token: props.token, module, nonce }),
    ),
  )
}

function shutdown() {
  alive = false
  if (timer) {
    clearInterval(timer)
    timer = undefined
  }
  versions.card += 1
  versions.cabinet += 1
  const pending: [ModuleCode, string][] = []
  for (const code of ['card', 'cabinet'] as ModuleCode[]) {
    const current = grants[code]
    if (current) pending.push([code, current.nonce])
    clearPreview(code)
    delete grants[code]
    exported[code] = ''
    newNote[code] = ''
  }
  auth.secret = ''
  setup.pass = ''
  setup.again = ''
  setup.note = ''
  attach.file = null
  attach.reason = ''
  attach.owner = ''
  pendingInit.value = null
  revokeAll(pending)
}

function dismiss() {
  if (!alive) return
  shutdown()
  emit('close')
}

onMounted(() => {
  timer = setInterval(expired, 500)
  document.addEventListener('visibilitychange', onVisibility)
  window.addEventListener('blur', onBlur)
  window.addEventListener('focus', onFocus)
  window.addEventListener('pagehide', onPageHide)
  void loadStatus().finally(() => {
    loading.value = false
  })
})

onBeforeUnmount(() => {
  shutdown()
  document.removeEventListener('visibilitychange', onVisibility)
  window.removeEventListener('blur', onBlur)
  window.removeEventListener('focus', onFocus)
  window.removeEventListener('pagehide', onPageHide)
})
</script>

<template>
  <form class="stack pv" data-test="pv-panel" autocomplete="off" @submit.prevent="primaryAction">
    <div class="pv-heading">
      <ShieldCheck :size="20" aria-hidden="true" />
      <div>
        <strong>{{ member }}</strong>
        <small>{{ t('psPreview') }}</small>
      </div>
    </div>
    <p class="small">{{ t('pvIntro') }}</p>

    <div class="pv-tabs" role="tablist" :aria-label="t('privateSpace')">
      <button
        v-for="m in modules"
        :key="m.code"
        type="button"
        role="tab"
        :aria-selected="active === m.code"
        :class="{ on: active === m.code }"
        :data-test="'pv-tab-' + m.code"
        :disabled="busy || !!pendingInit || previewBusy !== ''"
        @click="switchModule(m.code)"
      >
        <strong>{{ t(m.code === 'card' ? 'pvCard' : 'pvCabinet') }}</strong>
        <small :data-test="'pv-state-' + m.code">{{ statusLabel(m) }}</small>
      </button>
    </div>

    <p v-if="globalError" class="warn" role="alert" data-test="pv-error">{{ t(globalError) }}</p>

    <div v-if="loading" class="small">{{ t('waiting') }}</div>

    <div v-else-if="status" class="pv-body" role="tabpanel">
      <p v-if="error" class="warn" role="alert" data-test="pv-error">{{ t(error) }}</p>

      <template v-if="pendingInit && pendingInit.module === active">
        <template v-if="pendingInit.stage === 'key'">
          <div class="pv-code-box">
            <span>{{ t('pvCode') }}</span>
            <code data-test="pv-code" dir="ltr">{{ pendingInit.code }}</code>
          </div>
          <p class="small">{{ t('pvKeep') }}</p>
          <button type="submit" class="primary" data-test="pv-saved">{{ t('pvSaved') }}</button>
        </template>
        <template v-else>
          <label class="field">
            {{ t('pvConfirm') }}
            <input
              v-model="pendingInit.confirm"
              data-test="pv-confirm"
              type="password"
              autocomplete="off"
              spellcheck="false"
              required
            />
          </label>
          <button type="submit" class="primary" data-test="pv-confirm-submit">
            {{ t('pvConfirmSubmit') }}
          </button>
        </template>
      </template>

      <template v-else-if="!status.enabled">
        <p class="small">{{ t('pvDisabledHint') }}</p>
        <button type="submit" class="primary" data-test="pv-enable" :disabled="busy">
          {{ t('pvEnable') }}
        </button>
      </template>

      <template v-else-if="grant && book">
        <div class="pv-toolbar">
          <button
            type="button"
            class="outline"
            data-test="pv-export"
            :disabled="busy"
            @click="exportModule"
          >
            <FileDown :size="16" aria-hidden="true" />{{ t('pvExport') }}
          </button>
          <button
            type="button"
            class="outline"
            data-test="pv-revoke"
            @click="revokeModule()"
          >
            <LockKeyhole :size="16" aria-hidden="true" />{{ t('pvRevoke') }}
          </button>
          <button
            type="button"
            class="link"
            data-test="pv-disable"
            :disabled="busy"
            @click="disableModule"
          >
            {{ t('pvDisable') }}
          </button>
        </div>

        <p v-if="exportedName" class="pv-notice" role="status" data-test="pv-export-result">
          {{ t('pvExported', { name: exportedName }) }}
        </p>

        <section class="pv-section" aria-live="polite">
          <p v-if="!records.length" class="small">{{ t('pvNoRecords') }}</p>
          <article
            v-for="(record, index) in records"
            :key="record.id"
            class="pv-record"
            data-test="pv-record"
          >
            <h4>{{ t('psNote') }} {{ index + 1 }}<small> · {{ record.revisions.length }}</small></h4>
            <p v-if="latest(record)?.action === 'void'" class="small">{{ t('psVoided') }}</p>
            <p v-else class="reading">{{ latest(record)?.text }}</p>
            <div v-if="files(record).length" class="pv-actions">
              <button
                v-for="file in files(record)"
                :key="file.id"
                type="button"
                class="outline"
                data-test="pv-preview"
                :disabled="previewBusy === active"
                @click="previewOriginal(active, record.id, file)"
              >
                {{ t('pvPreview') }} · {{ file.name }}
              </button>
            </div>
            <details>
              <summary>{{ t('pvHistory') }} · {{ record.revisions.length }}</summary>
              <ol class="pv-history">
                <li v-for="(revision, step) in record.revisions" :key="step">
                  <strong>{{ t('psAction_' + revision.action) }}</strong>
                  <span class="small"> · {{ new Date(revision.at).toLocaleString() }}</span>
                  <p v-if="revision.text" class="reading">{{ revision.text }}</p>
                  <p v-if="revision.reason" class="small">{{ t('psReason') }}: {{ revision.reason }}</p>
                  <p v-if="revision.file" class="small">
                    {{ revision.file.name }} · {{ Math.ceil(revision.file.size / 1024) }} KiB
                  </p>
                  <p v-if="revision.target" class="small">
                    {{ t('psTarget') }}: {{ revision.target }}
                  </p>
                </li>
              </ol>
            </details>
          </article>
        </section>

        <section v-if="preview" class="pv-preview-box" data-test="pv-preview-box">
          <div class="pv-preview-head">
            <strong>{{ preview.file.name }}</strong>
            <button type="button" class="link" data-test="pv-preview-close" @click="closePreview">
              {{ t('pvClearPreview') }}
            </button>
          </div>
          <img data-test="pv-image" :src="preview.url" :alt="t('pvPreview')" />
        </section>
        <p v-else-if="previewBusy === active" class="small" data-test="pv-preview-busy">
          {{ t('waiting') }}
        </p>

        <label class="field">
          {{ t('psNote') }}
          <textarea
            v-model="newNote[active]"
            data-test="pv-note"
            rows="2"
            :placeholder="t('psNote')"
          />
        </label>
        <button
          type="button"
          class="outline"
          data-test="pv-add"
          :disabled="busy"
          @click="addNote"
        >
          <Plus :size="16" aria-hidden="true" />{{ t('pvAdd') }}
        </button>

        <section v-if="activeRecords.length" class="pv-attach">
          <label class="field">
            {{ t('pvAttachTarget') }}
            <select v-model="attach.owner" data-test="pv-attach-target" :disabled="busy">
              <option v-for="(record, index) in activeRecords" :key="record.id" :value="record.id">
                {{ t('psNote') }} {{ index + 1 }} · {{ (latest(record)?.text ?? '').slice(0, 28) }}
              </option>
            </select>
          </label>
          <label class="field">
            {{ t('pvAttachReason') }}
            <input
              v-model="attach.reason"
              data-test="pv-attach-reason"
              type="text"
              maxlength="120"
              :disabled="busy"
            />
          </label>
          <label class="field">
            {{ t('pvAttachChoose') }}
            <input
              type="file"
              accept="image/png"
              data-test="pv-file"
              :disabled="busy"
              @click="beginPick"
              @change="picked"
              @cancel="pickerCancelled"
            />
          </label>
          <button
            type="button"
            class="outline"
            data-test="pv-attach"
            :disabled="busy || !attach.file"
            @click="attachOriginal"
          >
            <Paperclip :size="16" aria-hidden="true" />{{ t('pvAttach') }}
          </button>
        </section>
      </template>

      <template v-else-if="status.exists">
        <p class="small pv-unlock-title">
          <KeyRound :size="16" aria-hidden="true" />{{ t('pvUnlock') }}
        </p>
        <label class="field">
          {{ t(auth.recovery ? 'psCode' : 'pvPass') }}
          <input
            v-model="auth.secret"
            data-test="pv-secret"
            type="password"
            autocomplete="off"
            spellcheck="false"
            required
          />
        </label>
        <button type="button" class="link" data-test="pv-toggle" @click="toggleAuth">
          {{ t(auth.recovery ? 'pvUsePass' : 'pvUseCode') }}
        </button>
        <button type="submit" class="primary" data-test="pv-submit" :disabled="busy">
          {{ t('pvOpen') }}
        </button>
      </template>

      <template v-else>
        <p class="small">{{ t('pvSetup') }}</p>
        <label class="field">
          {{ t('pvPass') }}
          <input
            v-model="setup.pass"
            data-test="pv-pass"
            type="password"
            autocomplete="new-password"
            :disabled="busy"
            required
          />
        </label>
        <label class="field">
          {{ t('psAgain') }}
          <input
            v-model="setup.again"
            data-test="pv-again"
            type="password"
            autocomplete="new-password"
            :disabled="busy"
            required
          />
        </label>
        <label class="field">
          {{ t('psNote') }}
          <textarea
            v-model="setup.note"
            data-test="pv-setup-note"
            rows="2"
            :placeholder="t('psNote')"
            :disabled="busy"
            required
          />
        </label>
        <button type="submit" class="primary" data-test="pv-submit" :disabled="busy">
          {{ t('pvCreate') }}
        </button>
      </template>
    </div>
  </form>
</template>

<style scoped>
.pv {
  gap: 10px;
  min-width: 0;
}
.pv-heading {
  display: flex;
  gap: 10px;
  align-items: center;
}
.pv-heading div {
  display: grid;
  gap: 2px;
}
.pv-heading small {
  color: var(--muted);
}
.pv-tabs {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
}
.pv-tabs button {
  display: grid;
  gap: 2px;
  padding: 8px 10px;
  border: 1px solid var(--edge);
  border-radius: 10px;
  background: var(--sub);
  color: inherit;
  text-align: left;
}
.pv-tabs button.on {
  border-color: var(--main);
  box-shadow: inset 0 0 0 1px var(--main);
}
.pv-tabs button:disabled {
  opacity: 0.7;
}
.pv-tabs small {
  color: var(--muted);
}
.pv-body {
  display: grid;
  gap: 10px;
  min-width: 0;
}
.pv-toolbar,
.pv-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
}
.pv-code-box {
  display: grid;
  gap: 6px;
  padding: 10px;
  border: 1px solid var(--edge);
  border-radius: 10px;
  background: var(--sub);
}
.pv-code-box code {
  font-size: 13px;
  line-height: 1.5;
  word-break: break-all;
  user-select: all;
}
.pv-notice {
  margin: 0;
  padding: 8px 10px;
  border-radius: 8px;
  background: var(--sub);
  overflow-wrap: anywhere;
}
.pv-section {
  display: grid;
  gap: 6px;
  min-width: 0;
}
.pv-record {
  display: grid;
  gap: 6px;
  padding: 8px 0;
  border-top: 1px solid var(--edge);
  min-width: 0;
}
.pv-record h4 {
  margin: 0;
  font-size: 13px;
}
.pv-record h4 small {
  color: var(--muted);
  font-weight: 400;
}
.reading {
  margin: 0;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.pv-history {
  margin: 6px 0 0;
  padding-left: 18px;
  display: grid;
  gap: 6px;
  font-size: 12px;
}
.pv-history p {
  margin: 2px 0 0;
}
.pv-history .small {
  color: var(--muted);
}
.pv-preview-box {
  display: grid;
  gap: 6px;
  padding: 8px;
  border: 1px solid var(--edge);
  border-radius: 10px;
  min-width: 0;
}
.pv-preview-head {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  align-items: center;
  min-width: 0;
}
.pv-preview-head strong {
  overflow-wrap: anywhere;
}
.pv-preview-box img {
  display: block;
  max-width: 100%;
  max-height: 38dvh;
  object-fit: contain;
  margin: 0 auto;
  border-radius: 6px;
}
.pv-attach {
  display: grid;
  gap: 8px;
  padding-top: 8px;
  border-top: 1px solid var(--edge);
}
.pv-attach input[type='file'] {
  width: 100%;
  min-width: 0;
  font-size: 12px;
}
.pv-unlock-title {
  display: flex;
  gap: 6px;
  align-items: center;
  margin: 0;
}
@media (max-width: 380px) {
  .pv-tabs {
    grid-template-columns: 1fr;
  }
}
</style>
