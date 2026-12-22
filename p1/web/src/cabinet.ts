export interface Lot {
  category: 'medicine' | 'supplement'
  name: string
  owner: string
  batch: string
  purchased: string
  opened: string
  expires: string
  location: string
  unit: string
  balance: string
}
export const directions = ['receive','issue','count','correct','dispose'] as const
export interface Movement {
  direction: typeof directions[number]
  amount: string
  date: string
}

function quantity(value: string) {
  if (!/^\d{1,12}(?:\.\d{1,6})?$/.test(value)) return null
  const [whole, decimals = ''] = value.split('.')
  return BigInt(whole + decimals.padEnd(6, '0'))
}

function date(value: string) {
  if (!/^\d{4}-\d\d-\d\d$/.test(value) || value.startsWith('0000')) return false
  const d = new Date(value + 'T00:00:00Z')
  return Number.isFinite(d.getTime()) && d.toISOString().slice(0,10) === value
}

export function validLot(lot: Lot, today: string) {
  return [lot.name,lot.owner,lot.batch,lot.location,lot.unit].every(s =>
    s.trim() && [...s].length <= 120 && !/[\x00-\x1f\x7f-\x9f]/.test(s))
    && [...lot.unit].length <= 24 && quantity(lot.balance) !== null && date(lot.expires)
    && (!lot.purchased || date(lot.purchased) && lot.purchased <= today && lot.expires >= lot.purchased)
    && (!lot.opened || date(lot.opened) && lot.opened >= lot.purchased && lot.opened <= today)
}

export function stockPreview(lot: Lot, move: Movement, today: string) {
  const before = quantity(lot.balance), amount = quantity(move.amount)
  if (before === null || amount === null || !date(move.date) || move.date > today || move.date < lot.purchased) return null
  if (move.direction === 'dispose' && move.date <= lot.expires) return null
  if (move.direction === 'correct' && amount === before) return null
  const absolute = move.direction === 'count' || move.direction === 'correct'
  if (!absolute && amount === 0n) return null
  const after = absolute ? amount : move.direction === 'receive' ? before + amount : before - amount
  if (after < 0n || after >= 10n ** 18n) return null
  const format = (value: bigint) => {
    const raw = (value < 0n ? -value : value).toString().padStart(7,'0')
    return (value < 0n ? '-' : '') + (raw.slice(0,-6) + '.' + raw.slice(-6)).replace(/\.?0+$/, '')
  }
  return { after: format(after), difference: format(after - before) }
}
