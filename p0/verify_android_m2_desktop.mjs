import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {daily, dailyState, validNumber} from '../p1/web/src/model.ts'

const fixture = JSON.parse(readFileSync(new URL('../mobile/android/app/src/androidTest/assets/m2-weight.json', import.meta.url)))
function kilograms(value, unit) {
  if (unit === 'kg') return value
  const [whole, decimal = ''] = value.split('.')
  const digits = whole.padStart(4, '0')
  return `${digits.slice(0, -3)}.${digits.slice(-3)}${decimal}`
}
const originals = []
const changes = []
for (const row of fixture.readings) {
  assert.equal(kilograms(row.original, row.unit), row.kg)
  assert(validNumber(row.kg))
  const entry = {id: row.id, kind: 'weight', values: [row.kg], context: '',
    date: row.day, time: row.time, offset: row.offset, zone: row.zone, note: ''}
  originals.push(row.before ? {...entry, values: [kilograms(row.before, row.unit)]} : entry)
  if (row.before || row.voided) {
    changes.push({edit: {action: row.voided ? 'voidResult' : 'correct', row: entry}})
  }
}
const {active, removed} = dailyState(originals, changes)
assert.equal(removed.length, 1)
for (const [days, count] of Object.entries(fixture.counts)) {
  const series = daily(active, 'weight', '', fixture.end, Number(days))
  assert.equal(series.length, Number(days))
  assert.equal(series.reduce((total, {records}) => total + records.length, 0), count)
  if (days === '7') assert.deepEqual(series.map(({records}) => records.map(({id}) => id)), fixture.sevenDayOrder)
}
console.log('Desktop weight, active revisions, recorded days, UTC order and 7/30/90 counts match the M2 fixture.')
