"""Locked-source static API/feature/authority check. No Android execution or fake native test results."""
from pathlib import Path
import sys,re
src=Path(sys.argv[1])
app=src/"mobile/android/app"
core=src/"mobile/android/m6CareLab/src/main/kotlin/org/healthdesk/care"
care=(app/"src/m6Lab/kotlin/org/healthdesk/preview/CareStore.kt").read_text()
member=(app/"src/main/kotlin/org/healthdesk/preview/MemberStore.kt").read_text()
gate=(app/"src/main/kotlin/org/healthdesk/preview/MemberGate.kt").read_text()
old_test=(app/"src/m6Test/kotlin/org/healthdesk/preview/M6CareNativeTest.kt").read_text()
build=(app/"build.gradle").read_text()
db=(app/"src/main/java/org/healthdesk/preview/MemberDatabase.java").read_text()
tasks=(core/"CareTasks.kt").read_text()
journal=(core/"CareJournal.kt").read_text()
reminder=(core/"CareReminders.kt").read_text()
alerts=(src/"p1/core/src/alerts.rs").read_text()
med=(src/"p1/core/src/medication.rs").read_text()
checks=[
 ("m6 explicit opt-in","def m6Lab = providers.gradleProperty('m6Lab').orNull == 'true'" in build),
 ("native tests only opt-in",bool(re.search(r"if \(m6Lab\)\s*\{[^}]*sourceSets\.androidTest\.java\.srcDir 'src/m6Test/kotlin'[^}]*\}\s*else sourceSets\.main\.java\.srcDir 'src/noM6/kotlin'",build))),
 ("experiment release disabled","withBuildType('release')) { it.enable = false }" in build),
 ("Room v6 unchanged declaration","version = 6, exportSchema = true" in db and "m6_care_event" not in db),
 ("existing CareStore API",all(s in care for s in ["fun read(live:()->Boolean)=scoped(live) { it }","fun change(request:CareEdit,live:()->Boolean):CareVersion","fun settings(request:CareEvent.Settings,live:()->Boolean):CareJournal","fun view(live:()->Boolean)=scoped(live)"])),
 ("existing CareView shape","internal data class CareView(val journal:CareJournal,val from:LocalDate,val snapshot:ReminderSnapshot)" in care),
 ("existing native source derivation","private val source=if(slot==Slot.A) CareSource.SELF_MANUAL else CareSource.CAREGIVER_MANUAL" in care),
 ("current scope before/after transaction","if(!live() || room.members().read().spaceId!=space)" in care and bool(re.search(r"private fun <T> scoped.*?allowed\(live\).*?runInTransaction.*?allowed\(live\)",care,re.S))),
 ("existing CareController gate commit","gate.experiment(epoch,{ m,lease" in care and "lease.commit { m.measurements.care.change(request,lease::live) }" in care),
 ("MemberGate actual authority ordering and delivery","authority.commit(request, { foreground && deviceReady() }, work)" in gate and "ticket !== request || owner !== this || opened !== member" in gate and "authority.active(request)" in gate),
 ("existing native facts resolution closed to medication external","value.links.filter { it.kind!=LinkKind.MEDICATION }" in care and "link.kind!=LinkKind.MEASUREMENT" in care),
 ("MemberStore.attach exact signature",bool(re.search(r"internal fun attach\(context: Context, name: String, slot: Slot, id: String,\s*pass: ByteArray, create: Boolean\): OpenMember",member))),
 ("OpenMember scope/member and measurement access","val spaceId: String" in member and "val measurements by lazy { measurementStore(database, spaceId, slot) }" in member and ") : Closeable {" in member),
 ("existing empty-scope fence still excludes care table","fun verifyEmptyScope()" in member and "restore.schemaUnsupported" in member and "m6_care_event" not in member),
 ("existing instrumentation call shapes",all(s in old_test for s in ["Slot.entries","newId()","InstrumentationRegistry.getInstrumentation().targetContext","MemberStore.attach(ctx,ctx.noBackupFilesDir.resolve(id).path,slot,id,keys.getValue(slot).copyOf(),create)","err is LocalFailure && err.failure.definition.code==code","a.measurements.care"])),
 ("actual care CAS and parent independent","c.expected==journal.size" in tasks and "head?.edit?.operation==c.parent" in tasks and "val revisions:List<CareVersion> get()=journal.toList()" in tasks),
 ("CareJournal events/settings generation distinct","val events:List<CareEvent> get()=history.toList()" in journal and "copy.expectedGeneration==generation" in journal and "book.apply(copy.edit,source,copy.saved,copy.facts)" in journal and "reminders,copy.value,generation+1" in journal and "reminders.apply(copy.edit,snapshot),settings,generation)" in journal),
 ("reminder receipt independent CAS","edit.expected==journal.size" in reminder and "if(!settings.enabled) return ReminderSnapshot" in reminder),
 ("desktop cap all definitions, not enabled only","self.rules.len()>100" in alerts),
 ("desktop medication per-record CAS","edit.expected != *version" in med)
]
for name,ok in checks:print(f"static:{name}:{'PASS' if ok else 'FAIL'}")
assert all(ok for _,ok in checks)
print(f"Source signature/static boundary checks={len(checks)}/{len(checks)}; not Android compile/runtime")
