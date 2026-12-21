export interface SafetyCard {
  contacts: { name: string; relationship: string; phone: string }[]
  allergies: { substance: string; source: string; confirmed: boolean; evidence?: string }[]
  notes: string
}

export interface CardEvidence {
  owner: string
  id: string
  name: string
  digest: string
  size: number
  current: boolean
}

export function cardDraft(card?: SafetyCard): SafetyCard {
  return {
    contacts: card?.contacts.map(c => ({ ...c })) ?? [],
    allergies: card?.allergies.map(a => ({ ...a, evidence: a.evidence ?? '' })) ?? [],
    notes: card?.notes ?? '',
  }
}

export function validCard(card: SafetyCard) {
  const field = (s: string, max: number) => [...s].length <= max && !/[\x00-\x1f\x7f-\x9f]/.test(s)
  return !!(card.contacts.length || card.allergies.length || card.notes.trim())
    && card.contacts.length <= 10 && card.allergies.length <= 32
    && [...card.notes].length <= 1000 && !card.notes.includes('\0')
    && card.contacts.every(c => c.name.trim() && field(c.name,80) && field(c.relationship,60)
      && field(c.phone,48) && /[0-9]/.test(c.phone))
    && card.allergies.every(a => a.confirmed && a.substance.trim() && field(a.substance,120)
      && a.source.trim() && field(a.source,240))
}
