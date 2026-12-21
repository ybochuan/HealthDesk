import test from 'node:test'
import assert from 'node:assert/strict'
import { cardDraft, validCard } from '../src/safetyCard.ts'

test('A safety card starts empty and never infers allergies', () => {
  const card = cardDraft()
  assert.equal(validCard(card), false)
  card.notes = 'Synthetic note'
  assert.equal(validCard(card), true)
  assert.deepEqual(card.allergies, [])
  card.allergies.push({ substance: 'Sample', source: 'Document', confirmed: false })
  assert.equal(validCard(card), false)
  card.allergies[0].confirmed = true
  assert.equal(validCard(card), true)
  card.allergies[0].source = '  '
  assert.equal(validCard(card), false)
})

test('Card editing preserves the original and rejects incomplete contacts', () => {
  const original = cardDraft()
  original.contacts.push({ name: 'Sample', phone: '+1 555 0100', relationship: '' })
  original.allergies.push({ substance: 'Example', source: 'Record', confirmed: true, evidence: 'abc' })
  const copy = cardDraft(original)
  copy.contacts[0].phone = '---'
  copy.allergies[0].evidence = ''
  assert.equal(validCard(copy), false)
  assert.equal(original.contacts[0].phone, '+1 555 0100')
  assert.equal(original.allergies[0].evidence, 'abc')
  assert.equal(validCard(original), true)
  copy.contacts[0].phone = '555'
  copy.contacts[0].name = ' '
  assert.equal(validCard(copy), false)
})
