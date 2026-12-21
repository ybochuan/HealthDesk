<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import SafetyCardEditor from './SafetyCardEditor.vue'
import SafetyCardView from './SafetyCardView.vue'
import type { SafetyCard, CardEvidence } from './safetyCard'
import { invoke } from '@tauri-apps/api/core'
import { useI18n } from 'vue-i18n'
import { FileDown, KeyRound, LockKeyhole, Paperclip, Plus, ShieldCheck } from 'lucide-vue-next'
import { activityTime, elapsedSince } from './inactivity'
import { errorMessageKey, isLockedError, normalizeError } from './errors.ts'

type ModuleCode = 'card' | 'linktest'
type Action = 'stock' | 'create' | 'edit' | 'void' | 'restore' | 'attach' | 'detach' | 'link' | 'unlink'
type Asset = { id: string; name: string; size: number; digest: string }
type Revision = { card?: SafetyCard; action: Action; at: string; text: string; reason: string; file?: Asset; target?: string }
type PeerEvent = { target: string; linked: boolean; reason: string; at: string }
type BookRecord = { id: string; revisions: Revision[]; peers?: PeerEvent[] }
type Book = {
  legacy: boolean
  format: number
  stamp: string
  records: BookRecord[]
  daily: {id: string; kind: string; date: string; time: string; values: string[]; versions: string[]}[]
  links: [string, string][]
  attached: string[]
}
type ModuleStatus = { code: ModuleCode; exists: boolean; enabled: boolean }
type Grant = { nonce: string; book: Book; issued: ReturnType<typeof activityTime> }
type Preview = { url: string; file: Asset; owner: string }
type PendingInit = { module: ModuleCode; code: string; confirm: string; stage: 'key' | 'confirm' }

const props = defineProps<{ token: string; member: string }>()
const emit = defineEmits<{ close: []; lock: [] }>()
const { t } = useI18n()

const modules = ref<ModuleStatus[]>([])
const active = ref<ModuleCode>('card')
const grants = reactive<Partial<Record<ModuleCode, Grant>>>({})
const previews = reactive<Partial<Record<ModuleCode, Preview>>>({})
const errors = reactive<Record<ModuleCode, string>>({ card: '', linktest: '' })
const exported = reactive<Record<ModuleCode, string>>({ card: '', linktest: '' })
const newNote = reactive<Record<ModuleCode, string>>({ card: '', linktest: '' })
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

const editingCard = ref(false)
const replacement = ref('')
const draft = reactive({ id: '', action: 'edit' as Action, target: '', reason: '', text: '' })
const reverse = ref('')
const origin = reactive({ source: '', destination: '', reason: '' })
function fromDaily() {
  const [id, version] = origin.destination.split('@')
  const target = 'from-' + origin.source + (version ? '@' + version : '')
  return write('link', id.slice('private:'.length), target, '', origin.reason)
}
function destination(id: string, target: string) {
  const version = target.split('@')[1]
  return 'private:' + id + (version ? '@' + version : '')
}
const peer = computed<ModuleCode>(() => active.value === 'card' ? 'linktest' : 'card')
const peerBook = computed(() => grants[peer.value]?.book)
const scope = reactive({ bodies: [] as string[], history: [] as string[], files: [] as string[], reviewed: false })
const exportStep = ref<'' | 'select' | 'review'>('')
const permit = ref('')
function resetScope() {
  exportStep.value = ''
  permit.value = ''
  Object.assign(scope, { bodies: [], history: [], files: [], reviewed: false })
}
function resetChanges() {
  editingCard.value = false
  resetScope()
  replacement.value = reverse.value = ''
  origin.source = origin.destination = origin.reason = ''
  Object.assign(draft, { id: '', target: '', reason: '', text: '' })
}
const versions: Record<ModuleCode, number> = { card: 0, linktest: 0 }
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

const cardRecord = computed(() => records.value.find(r => latest(r)?.card))
const evidence = computed<CardEvidence[]>(() => activeRecords.value.flatMap(r =>
  r.revisions.flatMap(v => v.file ? [{...v.file, owner:r.id, current:book.value!.attached.includes(v.file.id)}] : [])
))
function showEvidence(item: CardEvidence) {
  return previewOriginal(active.value, item.owner, item)
}
function saveCard(card: SafetyCard, reason: string) {
  const id = cardRecord.value?.id ?? ''
  return write(id ? 'edit' : 'create', id, '', '', reason, null, card)
}
function recordTitle(revision?: Revision) {
  return revision?.card ? t('scTitle') : revision?.text ?? ''
}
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

let previewRequest = 0
function clearPreview(module: ModuleCode) {
  if (module === active.value) { previewRequest++; previewBusy.value = '' }
  const current = previews[module]
  if (!current) return
  if (current.url.startsWith('blob:')) URL.revokeObjectURL(current.url)
  delete previews[module]
}

function clearModule(module: ModuleCode) {
  versions[module] += 1
  resetChanges()
  for (const current of Object.values(grants)) {
    for (const record of current.book.records) delete record.peers
  }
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
  const code = normalizeError(e).code
  if (context === 'auth') {
    if (code === 'private.credentialInvalid' || code === 'private.grantExpired' || code === 'input.invalid') return 'pvDenied'
  }
  if (code === 'input.invalid') return 'pvInvalid'
  if (code === 'private.full') return 'pvFull'
  if (code === 'record.revisionConflict' || code === 'record.stateConflict' || code === 'operation.conflict') return 'pvConflict'
  if (code === 'export.alreadyUsed') return 'pvExportUsed'
  if (code === 'private.missing') return 'pvMissing'
  if (code === 'private.fileInvalid') return errorMessageKey('private.fileInvalid')
  if (code === 'private.duplicate') return errorMessageKey('private.duplicate')
  if (code === 'private.credentialInvalid') return 'pvExpired'
  if (code === 'storage.failed') return 'pvStorage'
  return 'pvError'
}

function fail(module: ModuleCode, e: unknown, context: 'auth' | 'write' | 'preview' | 'export') {
  const code = normalizeError(e).code
  if (code === 'session.locked') {
    dismiss()
    emit('lock')
    return
  }
  if (
    code === 'private.revoked' ||
    code === 'private.disabled' ||
    (context !== 'auth' && (code === 'private.grantExpired' || code === 'private.credentialInvalid'))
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
    if (isLockedError(e)) {
      dismiss()
      emit('lock')
      return
    }
    globalError.value = mapFailure(e, 'auth')
  }
}

function resetTransient() {
  resetChanges()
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
  clearPreview(active.value)
  active.value = code
  resetTransient()
  if (book.value) ensureAttachTarget(code, book.value)
}

function beginPick() {
  attach.file = null
  picker = true
  errors[active.value] = ''
}

function picked(event: Event) {
  picker = false
  const input = event.target as HTMLInputElement
  const file = input.files?.[0] ?? null
  if (!alive || !grant.value) { input.value = ''; return }
  if (file && (!file.size || (file.type !== 'image/png' && !(active.value === 'linktest' && file.type === 'image/jpeg')) || file.size > 1024 * 1024)) {
    attach.file = null
    errors[active.value] = errorMessageKey('private.fileInvalid')
  } else {
    attach.file = file
  }
  input.value = ''
}

function pickerCancelled() {
  attach.file = null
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
  if ([...pass.trim()].length < 10 || pass !== again) {
    errors[module] = 'scPass'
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

function releaseNonce(module: ModuleCode, nonce: string) {
  if (nonce) void invoke('private15_revoke', { token: props.token, module, nonce }).catch(() => {})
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
    const issued = activityTime()
    nonce = await invoke<string>('private15_authorize', {
      token: props.token,
      module,
      secret: confirm,
      recovery: true,
    })
    const result = await invoke<Book>('private15_view', { token: props.token, module, nonce })
    if (!alive) { releaseNonce(module, nonce); return }
    grants[module] = { nonce, book: result, issued }
    await refreshPeers()
    pendingInit.value = null
    start = activityTime()
    ensureAttachTarget(module, result)
    await loadStatus()
  } catch (e) {
    releaseNonce(module, nonce)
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
    const issued = activityTime()
    nonce = await invoke<string>('private15_authorize', {
      token: props.token,
      module,
      secret,
      recovery: auth.recovery,
    })
    const result = await invoke<Book>('private15_view', { token: props.token, module, nonce })
    if (!alive) { releaseNonce(module, nonce); return }
    grants[module] = { nonce, book: result, issued }
    await refreshPeers()
    auth.secret = ''
    auth.recovery = false
    start = activityTime()
    ensureAttachTarget(module, result)
    await loadStatus()
  } catch (e) {
    releaseNonce(module, nonce)
    if (alive) fail(module, e, 'auth')
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

async function refreshPeers() {
  const { card, linktest } = grants
  if (!card || !linktest) return
  try {
    const read = (module: ModuleCode, nonce: string, peerNonce: string) =>
      invoke<Book>('private15_view', { token: props.token, module, nonce, peerNonce })
    const [left, right] = await Promise.all([
      read('card', card.nonce, linktest.nonce), read('linktest', linktest.nonce, card.nonce),
    ])
    if (alive && grants.card === card && grants.linktest === linktest) {
      card.book = left
      linktest.book = right
    }
  } catch (e) {
    if (!alive || grants.card !== card || grants.linktest !== linktest) return
    if (isLockedError(e)) { dismiss(); emit('lock'); return }
    await revokeModule(peer.value)
    errors[active.value] = mapFailure(e, 'write')
  }
}

function beginChange(id: string, action: Action, target = '') {
  clearPreview(active.value)
  resetChanges()
  const record = records.value.find(r => r.id === id)
  if (record && latest(record)?.card && action === 'edit') { editingCard.value = true; return }
  Object.assign(draft, { id, action, target, text: action === 'edit' && record ? latest(record)?.text : '' })
}

function addNote() {
  return write('create', '', '', newNote[active.value], '')
}
function attachOriginal() {
  return write('attach', attach.owner, '', '', attach.reason, attach.file)
}

async function write(action: Action, id: string, target: string, text: string, reason: string, file?: File | null, card?: SafetyCard) {
  const module = active.value
  const current = grants[module]
  if (!current || busy.value || previewBusy.value) return
  if ((action !== 'create' && (!reason.trim() || !id)) ||
      (['create','edit'].includes(action) && !card && !text.trim()) ||
      (action === 'link' && !target) || (action === 'attach' && !file)) {
    errors[module] = 'pvInvalid'
    return
  }
  const other = target.startsWith('peer:') ? grants[peer.value] : undefined
  const change = {
    action, id, target, text, reason, card, stamp: current.book.stamp,
    replace: file ? replacement.value : '', name: file?.name ?? '', data: '',
    peer_nonce: other?.nonce ?? '', peer_stamp: other?.book.stamp ?? '',
  }
  busy.value = true
  activeBusy.value = module
  errors[module] = exported[module] = ''
  clearPreview(module)
  resetScope()
  try {
    if (file) {
      const bytes = new Uint8Array(await file.arrayBuffer())
      change.data = toBase64(bytes)
      bytes.fill(0)
    }
    if (!alive || grants[module] !== current) return
    const ticket = await invoke<string>('private15_prepare_write', {
      token: props.token, module, nonce: current.nonce, operation: operation('pv-write'),
    })
    if (!alive || grants[module] !== current) return
    const result = await invoke<Book>('private15_confirm_write', {
      token: props.token, module, ticket, change,
    })
    if (!alive || grants[module] !== current) return
    current.book = result
    if (action === 'create' && !card) newNote[module] = ''
    attach.file = null
    attach.reason = ''
    resetChanges()
    ensureAttachTarget(module, result)
    await refreshPeers()
  } catch (e) {
    if (alive && grants[module] === current) {
      fail(module, e, 'write')
    }
  } finally {
    change.data = ''
    busy.value = false
    activeBusy.value = ''
  }
}

function livePeers(record: BookRecord) {
  const result = new Set<string>()
  for (const event of record.peers ?? []) {
    if (event.linked) result.add(event.target)
    else result.delete(event.target)
  }
  return [...result]
}

const endpoints = computed(() => {
  const options: {id: string; label: string; versions: string[]}[] = []
  for (const d of book.value?.daily ?? []) {
    options.push({ id: 'daily:' + d.id, label: [t(d.kind), d.date, d.time, d.values.join('/')].join(' · '),
      versions: d.versions ?? [] })
  }
  for (const [prefix, source, title] of [
    ['private:', book.value, active.value], ['peer:', peerBook.value, peer.value],
  ] as const) {
    for (const [index,r] of (source?.records ?? []).entries()) {
      if (latest(r)?.action === 'void') continue
      const name = t(title === 'card' ? 'pvCard' : 'pvLinkTest') + ' ' + (index + 1)
      options.push({ id: prefix + r.id, label: name + ' · ' + recordTitle(latest(r)),
        versions: r.revisions.map(v => v.action === 'void' ? '' : name + ' · ' + recordTitle(v)) })
    }
  }
  return options
})

function label(target: string): string {
  if (target.startsWith('from-daily:')) return label(target.slice(5).split('@')[0])
  const [base, version] = target.split('@')
  const endpoint = endpoints.value.find(e => e.id === base)
  if (!endpoint) return ''
  return version ? t('pvPinned', { n: version }) + ' · ' + endpoint.versions[Number(version)-1] : t('pvFollow') + ' · ' + endpoint.label
}

const links = computed(() => {
  const edges = [...(book.value?.links ?? [])]
  for (const r of activeRecords.value) {
    for (const target of livePeers(r)) if (label(target)) edges.push([r.id, target])
  }
  return edges
})
function incoming(id: string) {
  const results: { source: string; target: string }[] = []
  for (const [owner,target] of links.value) {
    if (target.split('@')[0] === 'private:' + id) results.push({source:'private:' + owner,target})
  }
  for (const r of peerBook.value?.records ?? []) {
    if (latest(r)?.action === 'void') continue
    for (const target of livePeers(r)) {
      if (target.split('@')[0] === 'peer:' + id) results.push({source:'peer:' + r.id,target:target.replace('peer:', 'private:')})
    }
  }
  return results
}
async function locate(target: string) {
  const [base, version] = target.split('@')
  const [prefix, id] = base.split(':')
  if (busy.value || previewBusy.value) return
  if (prefix === 'peer') switchModule(peer.value)
  await nextTick()
  const row = document.getElementById('pv-' + id)
  if (version && row) {
    const history = row.querySelector('details')
    if (history) history.open = true
    document.getElementById('pv-' + id + '-' + version)?.focus()
  } else row?.focus()
}

async function previewOriginal(module: ModuleCode, owner: string, file: Asset) {
  const current = grants[module]
  if (!current || previewBusy.value || busy.value) return
  const version = versions[module]
  const nonce = current.nonce
  clearPreview(module)
  const request = previewRequest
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
    if (!alive || request !== previewRequest || versions[module] !== version || grants[module]?.nonce !== nonce) return
    const mime = /\.jpe?g$/i.test(file.name) ? 'image/jpeg' : 'image/png'
    const url = `data:${mime};base64,${toBase64(new Uint8Array(bytes))}`
    if (!alive || request !== previewRequest || versions[module] !== version || grants[module]?.nonce !== nonce) return
    previews[module] = { url, file, owner }
  } catch (e) {
    if (alive && previewRequest === request && versions[module] === version) fail(module, e, 'preview')
  } finally {
    if (previewRequest === request && previewBusy.value === module) previewBusy.value = ''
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
    if (isLockedError(e)) {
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
    if (exportStep.value === 'select') {
      const prepared = await invoke<string>('private15_prepare_export', {
        scope: { ...scope, stamp: current.book.stamp },
        token: props.token,
        module,
        nonce: current.nonce,
        operation: operation('pv-export'),
      })
      if (!alive || versions[module] !== version) return
      permit.value = prepared
      exportStep.value = 'review'
      return
    }
    if (!permit.value || exportStep.value !== 'review') return
    const name = await invoke<string>('private15_confirm_export', {
      token: props.token,
      module,
      permit: permit.value,
    })
    if (!alive || versions[module] !== version) return
    resetScope()
    exported[module] = name
    start = activityTime()
  } catch (e) {
    if (alive) {
      if (versions[module] !== version) errors[module] = 'pvExportCancelled'
      else { resetScope(); fail(module, e, 'export') }
    }
  } finally {
    busy.value = false
    activeBusy.value = ''
  }
}

function closePreview() {
  clearPreview(active.value)
  previewBusy.value = ''
}

function expired(): boolean {
  if (!alive) return true
  for (const code of ['card','linktest'] as const) {
    const current = grants[code]
    if (current && elapsedSince(current.issued, activityTime()) >= 300_000) {
      void revokeModule(code)
      errors[code] = 'pvExpired'
    }
  }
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
  resetChanges()
  alive = false
  if (timer) {
    clearInterval(timer)
    timer = undefined
  }
  versions.card += 1
  versions.linktest += 1
  const pending: [ModuleCode, string][] = []
  for (const code of ['card', 'linktest'] as ModuleCode[]) {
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
        <strong>{{ t(m.code === 'card' ? 'pvCard' : 'pvLinkTest') }}</strong>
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
            :disabled="busy || editingCard || !activeRecords.length"
            @click="resetChanges(); exportStep = 'select'; exported[active] = ''"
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

        <template v-if="active === 'card'">
          <button v-if="!editingCard && !cardRecord && !exportStep" type="button" class="primary" data-test="sc-create" :disabled="busy" @click="clearPreview(active); resetChanges(); editingCard = true">{{ t('scCreate') }}</button>
          <SafetyCardEditor v-if="editingCard" :card="cardRecord ? latest(cardRecord)?.card : undefined"
            :evidence="evidence" :busy="busy || !!previewBusy" @save="saveCard" @cancel="resetChanges" />
        </template>
        <section v-if="exportStep" class="pv-attach" data-test="pv-scope">
          <strong>{{ member }} · {{ t(active === 'card' ? 'pvCard' : 'pvLinkTest') }} · {{ t(exportStep === 'select' ? 'pvExport' : 'pvReview') }}</strong>
          <p class="small">{{ t('pvExclude') }}</p>
          <fieldset v-if="exportStep === 'select'" :disabled="busy" class="pv-choices">
            <div v-for="r in activeRecords" :key="r.id" class="pv-record">
              <strong>{{ recordTitle(latest(r)) }}</strong>
              <p v-if="latest(r)?.card" class="small">{{ t('scExport') }}</p>
              <label><input v-model="scope.bodies" type="checkbox" :value="r.id" data-test="pv-body-choice" /> {{ t('pvBody') }}</label>
              <label><input v-model="scope.history" type="checkbox" :value="r.id" data-test="pv-history-choice" /> {{ t('pvChanges') }}</label>
              <label v-for="f in files(r)" :key="f.id">
                <input v-model="scope.files" type="checkbox" :value="f.id" data-test="pv-file-choice" @change="scope.reviewed = false" />
                {{ f.name }} · {{ f.size }} B · {{ f.digest.slice(0,12) }}
              </label>
            </div>
            <label v-if="scope.files.length"><input v-model="scope.reviewed" type="checkbox" data-test="pv-reviewed" /> {{ t('pvReviewed') }}</label>
          </fieldset>
          <template v-else>
            <template v-for="(r, i) in records" :key="r.id">
              <div v-if="scope.bodies.includes(r.id) || scope.history.includes(r.id) || files(r).some(f => scope.files.includes(f.id))" class="pv-record">
                <strong>{{ latest(r)?.card ? t('scTitle') : t('psNote') + ' ' + (i + 1) }}</strong>
                <template v-if="scope.bodies.includes(r.id)">
                  <SafetyCardView v-if="latest(r)?.card" :card="latest(r)!.card!" />
                  <p v-else>{{ t('pvBody') }} · {{ latest(r)?.text }}</p>
                </template>
                <template v-if="scope.history.includes(r.id)">
                  <strong>{{ t('pvChanges') }}</strong>
                  <div v-for="rev in r.revisions.filter(x => ['create','edit','void','restore'].includes(x.action))">
                    {{ t('psAction_' + rev.action) }} · {{ rev.at }} · {{ rev.text }} {{ rev.reason }}
                    <SafetyCardView v-if="rev.card" :card="rev.card" />
                  </div>
                </template>
                <p v-for="f in files(r).filter(x => scope.files.includes(x.id))" :key="f.id">{{ f.name }} · {{ f.size }} B · {{ f.digest }}</p>
              </div>
            </template>
          </template>
          <div class="pv-actions">
            <button type="button" class="primary" :data-test="exportStep === 'select' ? 'pv-review' : 'pv-publish'"
              :disabled="busy || !(scope.files.length || scope.history.length || scope.bodies.length) || (!!scope.files.length && !scope.reviewed)"
              @click="exportModule">{{ t(exportStep === 'select' ? 'pvReview' : 'pvPublish') }}</button>
            <button type="button" class="link" :disabled="busy" @click="resetScope">{{ t('cancel') }}</button>
          </div>
        </section>
        <p v-if="exportedName" class="pv-notice" role="status" data-test="pv-export-result">
          {{ t('pvExported', { name: exportedName }) }}
        </p>

        <div v-if="!editingCard" class="pv-body">
        <p class="small">{{ t('pvRemoved') }}</p>
        <details v-if="book.daily.length && activeRecords.length" class="pv-attach">
          <summary>{{ t('pvDailySource') }}</summary>
          <fieldset :disabled="busy" class="pv-choices">
            <label class="field">{{ t('pvDailySource') }}
              <select v-model="origin.source" data-test="pv-daily-source">
                <option value="">{{ t('psChoose') }}</option>
                <option v-for="e in endpoints.filter(x => x.id.startsWith('daily:'))" :key="e.id" :value="e.id">{{ e.label }}</option>
              </select>
            </label>
            <label class="field">{{ t('psEndpoint') }}
              <select v-model="origin.destination" data-test="pv-daily-destination">
                <option value="">{{ t('psChoose') }}</option>
                <optgroup v-for="e in endpoints.filter(x => x.id.startsWith('private:'))" :key="e.id" :label="e.label">
                  <option :value="e.id">{{ t('pvFollow') }} · {{ e.label }}</option>
                  <template v-for="(ver,n) in e.versions" :key="n">
                    <option v-if="ver" :value="e.id + '@' + (n+1)">{{ t('pvPinned',{n:n+1}) }} · {{ ver }}</option>
                  </template>
                </optgroup>
              </select>
            </label>
            <label class="field">{{ t('psReason') }}<input v-model="origin.reason" maxlength="120" /></label>
            <button type="button" class="outline" :disabled="!!previewBusy || !origin.source || !origin.destination || !origin.reason.trim()" @click="fromDaily">{{ t('psApply') }}</button>
          </fieldset>
        </details>
        <label v-if="links.length" class="field">{{ t('psReverse') }}
          <select v-model="reverse" data-test="pv-reverse">
            <option value="">{{ t('psChoose') }}</option>
            <option v-for="target in new Set(links.map(e => e[1]))" :key="target" :value="target">{{ label(target) }}</option>
          </select>
        </label>
        <div v-if="reverse" class="pv-actions">
          <button v-for="[id] in links.filter(e => e[1] === reverse)" :key="id" type="button" class="link" @click="locate(destination(id, reverse.startsWith('from-') ? reverse : ''))">
            {{ t('psGo') }} · {{ label(destination(id, reverse.startsWith('from-') ? reverse : '')) }}
          </button>
        </div>
        <section class="pv-section" aria-live="polite">
          <p v-if="!records.length" class="small">{{ t('pvNoRecords') }}</p>
          <article
            v-for="(record, index) in records"
            :key="record.id"
            class="pv-record"
            :id="'pv-' + record.id" tabindex="-1" data-test="pv-record"
          >
            <h4>{{ latest(record)?.card ? t('scTitle') : t('psNote') + ' ' + (index + 1) }}<small> · {{ record.revisions.length }}</small></h4>
            <p v-if="latest(record)?.action === 'void'" class="small">{{ t('psVoided') }}</p>
            <SafetyCardView v-else-if="latest(record)?.card" :card="latest(record)!.card!" :evidence="evidence" @preview="showEvidence" />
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
            <div class="pv-actions">
              <template v-if="latest(record)?.action !== 'void'">
                <button v-for="action in (['edit','void','link'] as const)" :key="action" type="button" class="link"
                  :data-test="'pv-' + action" :disabled="busy" @click="beginChange(record.id, action)">{{ t('psAction_' + action) }}</button>
                <button v-for="file in files(record)" :key="file.id" class="link" type="button" :disabled="busy" data-test="pv-detach"
                  @click="beginChange(record.id, 'detach', file.id)">{{ t('psAction_detach') }} · {{ file.name }}</button>
              </template>
              <button v-else type="button" class="link" :disabled="busy" data-test="pv-restore" @click="beginChange(record.id, 'restore')">{{ t('psAction_restore') }}</button>
            </div>
            <div v-for="[,target] in links.filter(e => e[0] === record.id)" :key="target" class="pv-actions">
              <button v-if="target.startsWith('from-daily:')" type="button" class="link" @click="locate(destination(record.id,target))">
                {{ t('pvBacklink', {source:label(target),target:label(destination(record.id,target))}) }}
              </button>
              <button v-else-if="!target.startsWith('daily:')" type="button" class="link" @click="locate(target)">{{ label(target) }}</button>
              <span v-else>{{ label(target) }}</span>
              <button type="button" class="link" :disabled="busy" data-test="pv-unlink" @click="beginChange(record.id, 'unlink', target)">{{ t('psAction_unlink') }}</button>
            </div>
            <template v-if="latest(record)?.action !== 'void'">
              <button v-for="edge in incoming(record.id)" :key="edge.source" class="link" type="button" data-test="pv-incoming" @click="locate(edge.source)">
                {{ t('pvBacklink', {source:label(edge.source), target:label(edge.target)}) }}
              </button>
            </template>
            <fieldset v-if="draft.id === record.id" class="pv-choices" :disabled="busy">
              <legend>{{ t('psAction_' + draft.action) }}</legend>
              <label v-if="draft.action === 'edit'" class="field">{{ t('psNote') }}<textarea v-model="draft.text" data-test="pv-edit-text" /></label>
              <label v-if="draft.action === 'link'" class="field">{{ t('psEndpoint') }}
                <select v-model="draft.target" data-test="pv-link-target">
                  <option value="">{{ t('psChoose') }}</option>
                  <optgroup v-for="e in endpoints.filter(e => e.id !== 'private:' + record.id)" :key="e.id" :label="e.label">
                    <option :value="e.id">{{ t('pvFollow') }} · {{ e.label }}</option>
                    <template v-for="(ver,n) in e.versions" :key="n">
                      <option v-if="ver" :value="e.id + '@' + (n+1)">{{ t('pvPinned',{n:n+1}) }} · {{ ver }}</option>
                    </template>
                  </optgroup>
                </select>
              </label>
              <p v-if="draft.action === 'detach'">{{ files(record).find(f => f.id === draft.target)?.name }} · {{ t('psKeepHistory') }}</p>
              <p v-if="draft.action === 'unlink'">{{ label(draft.target) }}</p>
              <label class="field">{{ t('psReason') }}<input v-model="draft.reason" maxlength="120" data-test="pv-reason" /></label>
              <div class="pv-actions">
                <button type="button" class="primary" data-test="pv-apply" :disabled="!!previewBusy || !draft.reason.trim()" @click="write(draft.action,draft.id,draft.target,draft.text,draft.reason)">{{ t('psApply') }}</button>
                <button type="button" class="link" @click="resetChanges">{{ t('cancel') }}</button>
              </div>
            </fieldset>
            <details>
              <summary>{{ t('pvHistory') }} · {{ record.revisions.length }}</summary>
              <ol class="pv-history">
                <li v-for="(revision, step) in record.revisions" :key="step" :id="'pv-' + record.id + '-' + (step+1)" tabindex="-1">
                  {{ step + 1 }} ·
                  <strong>{{ t('psAction_' + revision.action) }}</strong>
                  <span class="small"> · {{ new Date(revision.at).toLocaleString() }}</span>
                  <SafetyCardView v-if="revision.card" :card="revision.card" :evidence="latest(record)?.action === 'void' ? undefined : evidence" @preview="showEvidence" />
                  <p v-if="revision.text" class="reading">{{ revision.text }}</p>
                  <p v-if="revision.reason" class="small">{{ t('psReason') }}: {{ revision.reason }}</p>
                  <p v-if="revision.file" class="small">
                    {{ revision.file.name }} · {{ Math.ceil(revision.file.size / 1024) }} KiB
                  </p>
                  <p v-if="revision.target" class="small">
                    {{ t('psTarget') }} · {{ revision.action === 'detach' ? record.revisions.find(r => r.file?.id === revision.target)?.file?.name : label(revision.target) || t('psVoided') }}
                  </p>
                  <button v-if="revision.file && latest(record)?.action !== 'void'" class="link" type="button" data-test="pv-history-preview" @click="previewOriginal(active,record.id,revision.file)">{{ t('pvPreview') }}</button>
                </li>
                <li v-for="(event,i) in record.peers" :key="'edge'+i">
                  {{ t(event.linked ? 'psAction_link' : 'psAction_unlink') }} · {{ event.at }} · {{ label(event.target) || t('psVoided') }}
                  <p>{{ event.reason }}</p>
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
          <button type="button" class="link" @click="closePreview">{{ t('pvClearPreview') }}</button>
        </p>

        <label class="field">
          {{ t('scNote') }}
          <textarea
            v-model="newNote[active]"
            data-test="pv-note"
            rows="2"
            :placeholder="t('scNote')"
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
            <select v-model="attach.owner" data-test="pv-attach-target" @change="replacement = ''; attach.file = null" :disabled="busy">
              <option v-for="(record, index) in activeRecords" :key="record.id" :value="record.id">
                {{ index + 1 }} · {{ recordTitle(latest(record)).slice(0, 28) }}
              </option>
            </select>
          </label>
          <label class="field">
            {{ t('pvReplace') }}
            <select v-model="replacement" data-test="pv-replace" :disabled="busy" @change="attach.file = null">
              <option value="">{{ t('pvKeepOriginal') }}</option>
              <option v-for="f in activeRecords.filter(r => r.id === attach.owner).flatMap(files)" :key="f.id" :value="f.id">{{ f.name }} · {{ f.digest.slice(0,12) }}</option>
            </select>
          </label>
          <label class="field">
            {{ t('psReason') }}
            <input
              v-model="attach.reason"
              data-test="pv-attach-reason"
              type="text"
              maxlength="120"
              :disabled="busy"
            />
          </label>
          <label class="field">
            {{ t(active === 'linktest' ? 'lotImage' : 'pvAttachChoose') }}
            <input
              type="file"
              :accept="active === 'linktest' ? 'image/png,image/jpeg' : 'image/png'"
              data-test="pv-file"
              :disabled="busy"
              @click="beginPick"
              @change="picked"
              @cancel="pickerCancelled"
            />
          </label>
          <p class="small">{{ t(active === 'linktest' ? 'lotImageHint' : 'psFileHint') }}</p>
          <p v-if="attach.file" class="small">{{ member }} · {{ attach.file.name }} · {{ attach.file.size }} B</p>
          <button v-if="attach.file" type="button" class="link" data-test="pv-cancel-file" :disabled="busy" @click="attach.file = null; replacement = ''">{{ t('cancel') }}</button>
          <button
            type="button"
            class="outline"
            data-test="pv-attach"
            :disabled="busy || !!previewBusy || !attach.file || !attach.reason.trim()"
            @click="attachOriginal"
          >
            <Paperclip :size="16" aria-hidden="true" />{{ t(replacement ? 'pvReplace' : active === 'linktest' ? 'lotAttach' : 'pvAttach') }}
          </button>
        </section>
        </div>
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
        <p class="small">{{ t(active === 'card' ? 'scSetup' : 'lotSetup') }}</p>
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
          {{ t('scNote') }}
          <textarea
            v-model="setup.note"
            data-test="pv-setup-note"
            rows="2"
            :placeholder="t('scNote')"
            :disabled="busy"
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
.pv-choices {
  display: grid;
  min-width: 0;
  gap: 10px;
  padding: 10px;
  border: 1px solid var(--edge);
  border-radius: 10px;
}
.pv-choices label { display: block; min-width: 0; }
.pv-choices input[type="checkbox"] { width: 16px; height: 16px; vertical-align: middle; }
.pv-record, .pv-attach, .pv-record button { overflow-wrap: anywhere; white-space: normal; }
.pv-record button { height: auto; min-height: 36px; max-width: 100%; }
.pv select { width: 100%; min-width: 0; }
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
