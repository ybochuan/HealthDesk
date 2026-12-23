// Navigation only. All resulting screens still require their original native tickets.
export type FamilyGateEntry='family'|'manageMembers'|'accountSecurity'|'manageCopies'
export type FamilySettingsTarget=FamilyGateEntry|'cabinet'|'backup'|'offlineImport'|'r3Family'|'storagePanel'
export const familySettingRoutes = Object.freeze({
 'family.accountInfo':'family',
 'family.password':'accountSecurity',
 'family.members':'manageMembers',
 'family.cabinet':'cabinet',
 'data.familyBackup':'backup',
 'data.cabinetBackup':'cabinet',
 'data.recovery':'manageCopies',
 'data.storage':'storagePanel',
 'data.verifyBackup':'storagePanel',
 'devices.offlineImport':'offlineImport',
 'devices.bindings':'r3Family',
} as const satisfies Record<string,FamilySettingsTarget>)
export function familyDestination(id:string,r3Candidate:boolean):FamilySettingsTarget|undefined{
 if(!Object.hasOwn(familySettingRoutes,id))return undefined
 const target=familySettingRoutes[id as keyof typeof familySettingRoutes]
 return target==='r3Family'&&!r3Candidate?undefined:target
}
