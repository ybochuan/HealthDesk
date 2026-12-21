// Source pack metadata is validated by the native store. Keep numerical matching local:
// no member id, IPC, persistence, automatic unit conversion, inference or report mutation.
export type MedicalReading = {
  indicatorId: string
  value: string
  unit: string
  context: Record<string, string>
}
export type ReferenceBound = { value: string; inclusive: boolean }
type Bounds = { lower?: ReferenceBound; upper?: ReferenceBound }
export type ComparisonRule = Bounds & {
  id: string
  indicatorId: string
  status: 'informational' | 'comparable'
  kind: 'interval' | 'threshold'
  unit: string
  requiredContext: Record<string, string>
}
export type CompareReason = 'notSelected' | 'informationOnly' | 'differentIndicator' |
  'differentUnit' | 'missingContext' | 'contextMismatch' | 'unsupportedValue' | 'invalidRule' | 'ambiguousBoundary'
export type CompareResult =
  | { state: 'unavailable'; reason: CompareReason; fields?: string[] }
  | { state: 'compared'; relation: 'below' | 'within' | 'above' | 'meets' | 'doesNotMeet' }

const decimalPattern = '[+-]?[0-9]{1,32}(?:\\.[0-9]{1,32})?'
const decimalOnly = new RegExp('^' + decimalPattern + '$')
const oneBound = new RegExp('^(<=|>=|[<>≤≥])\\s*(' + decimalPattern + ')$')
const twoBounds = new RegExp('^(\\[|\\()\\s*(' + decimalPattern + ')\\s*,\\s*(' + decimalPattern + ')\\s*(\\]|\\))$')

// Compare integer multiples of 10^-32, never IEEE floating point. Reject qualified values,
// multi-component results, averages written as text, exponent notation and ambiguous commas.
function exact(value: unknown): bigint | null {
  if (typeof value !== 'string' || value.length > 80) return null
  const text = value.trim()
  if (!decimalOnly.test(text)) return null
  const [integer, fraction = ''] = text.split('.')
  return BigInt(integer + fraction.padEnd(32, '0'))
}
const nonempty = (v: unknown): v is string => typeof v === 'string' && v.trim().length > 0
const explicitContext = (v: unknown): v is string => nonempty(v) &&
  !['unknown', 'unspecified', 'unavailable', 'notrecorded', '未知', '未记录'].includes(v.trim().toLowerCase())
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v)
const unavailable = (reason: CompareReason, fields?: string[]): CompareResult =>
  fields ? { state: 'unavailable', reason, fields } : { state: 'unavailable', reason }

function parsedBounds(bounds: Bounds) {
  const parse = (v: ReferenceBound | undefined) =>
    v === undefined ? undefined : v && typeof v.inclusive === 'boolean' ? exact(v.value) : null
  const lo = parse(bounds.lower), hi = parse(bounds.upper)
  if (lo === null || hi === null || (lo === undefined && hi === undefined)) return null
  if (lo !== undefined && hi !== undefined &&
      (lo > hi || (lo === hi && !(bounds.lower!.inclusive && bounds.upper!.inclusive)))) return null
  return { lo, hi }
}

export function compareReading(reading: MedicalReading, rule: ComparisonRule, explicitlySelected: boolean): CompareResult {
  if (explicitlySelected !== true) return unavailable('notSelected')
  if (rule?.status === 'informational') return unavailable('informationOnly')
  if (!rule || rule.status !== 'comparable' || !nonempty(rule.id) || !nonempty(rule.indicatorId) ||
      !nonempty(rule.unit) || (rule.kind !== 'interval' && rule.kind !== 'threshold') ||
      !record(rule.requiredContext) || !Object.hasOwn(rule.requiredContext, 'aggregation') ||
      !explicitContext(rule.requiredContext.aggregation)) return unavailable('invalidRule')
  const conditions = Object.entries(rule.requiredContext)
  if (conditions.some(([key, value]) => !nonempty(key) || !explicitContext(value))) return unavailable('invalidRule')
  const bounds = parsedBounds(rule)
  if (!bounds || (rule.kind === 'threshold' && bounds.lo !== undefined && bounds.hi !== undefined)) return unavailable('invalidRule')
  if (reading?.indicatorId !== rule.indicatorId) return unavailable('differentIndicator')
  if (reading.unit !== rule.unit) return unavailable('differentUnit')
  const missing = conditions.filter(([key]) => !record(reading.context) ||
    !Object.hasOwn(reading.context, key) || !explicitContext(reading.context[key])).map(([key]) => key)
  if (missing.length) return unavailable('missingContext', missing)
  const mismatches = conditions.filter(([key, expected]) => reading.context[key] !== expected).map(([key]) => key)
  if (mismatches.length) return unavailable('contextMismatch', mismatches)

  const value = exact(reading.value)
  if (value === null) return unavailable('unsupportedValue')
  return numericalPosition(value, rule, bounds, rule.kind)
}

function numericalPosition(value: bigint, rule: Bounds, bounds: NonNullable<ReturnType<typeof parsedBounds>>,
  kind: ComparisonRule['kind']): CompareResult {
  const { lo, hi } = bounds
  const below = lo !== undefined && (value < lo || (value === lo && !rule.lower!.inclusive))
  const above = hi !== undefined && (value > hi || (value === hi && !rule.upper!.inclusive))
  return { state: 'compared', relation: kind === 'threshold'
    ? below || above ? 'doesNotMeet' : 'meets'
    : below ? 'below' : above ? 'above' : 'within' }
}

// Parsing is optional and never replaces range/flag or their provenance. A dash alone
// does not specify equality at a boundary. Complex, qualitative or absent ranges stay text.
export function parseReportRange(raw: string): (Bounds & { raw: string }) | null {
  if (typeof raw !== 'string' || raw.length > 192) return null
  const text = raw.trim()
  const single = oneBound.exec(text)
  if (single) {
    const [, sign, value] = single
    const bound = { value, inclusive: ['<=', '>=', '≤', '≥'].includes(sign) }
    return ['>', '>=', '≥'].includes(sign) ? { raw, lower: bound } : { raw, upper: bound }
  }
  const both = twoBounds.exec(text)
  if (!both) return null
  const bounds = { raw, lower: {value: both[2], inclusive: both[1] === '['},
    upper: {value: both[3], inclusive: both[4] === ']'} }
  return parsedBounds(bounds) ? bounds : null
}

const unmarkedSpan = new RegExp('^(' + decimalPattern + ')\\s*(?:[-~–—～]|至)\\s*(' + decimalPattern + ')$')

// The caller must pass value, range and unit from the same selected report row. Never
// carry bounds over between hospitals or readings, or fall back to a handbook rule.
export function compareReportReading(value: string, rawRange: string, unit: string, explicitlySelected: boolean): CompareResult {
  if (explicitlySelected !== true) return unavailable('notSelected')
  if (!explicitContext(unit) || ['—', '-', '?', '未提供'].includes(unit.trim())) return unavailable('differentUnit')
  const reading = exact(value)
  if (reading === null) return unavailable('unsupportedValue')
  const explicit = parseReportRange(rawRange)
  if (explicit) return numericalPosition(reading, explicit, parsedBounds(explicit)!, 'interval')
  if (typeof rawRange !== 'string' || rawRange.length > 192) return unavailable('invalidRule')
  const span = unmarkedSpan.exec(rawRange.trim())
  if (!span) return unavailable('invalidRule')
  const lo = exact(span[1])!, hi = exact(span[2])!
  if (lo > hi) return unavailable('invalidRule')
  if (reading === lo || reading === hi) return unavailable('ambiguousBoundary')
  return {state: 'compared', relation: reading < lo ? 'below' : reading > hi ? 'above' : 'within'}
}
