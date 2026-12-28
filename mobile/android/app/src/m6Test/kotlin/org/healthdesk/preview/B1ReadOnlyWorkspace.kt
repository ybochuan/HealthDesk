package org.healthdesk.preview
import java.time.LocalDate
import org.healthdesk.care.*

/**
 * F1 test-only read projection. Callers still need the real current CareController.view lease.
 * It cannot save/write/authorize a record or schedule/acknowledge a notification.
 */
internal object B1ReadOnlyWorkspace {
 private const val DESKTOP_CURRENT_DEFINITION_LIMIT=100
 fun from(currentSpace:String,journal:CareJournal,day:LocalDate):B1ReadView? {
  val revisions=journal.book.revisions
  if(currentSpace!=journal.space||currentSpace!=journal.book.space||day.year !in 1..9999||
      revisions.any{it.edit.space!=currentSpace||it.source!=journal.source})return null
  // Native CareStore cannot currently resolve external medication references.
  // Do not strip an unverified reference and return its remaining fields as a complete view.
  if(revisions.any{row->(row.value as? MedicationFact)?.links?.any{it.space!=currentSpace||it.kind!=LinkKind.MEDICATION}==true})return null
  val histories=revisions.groupBy{it.edit.record}
  val activeMedicationIds=histories.values.map{it.last()}.filter{!it.voided&&(it.value as? MedicationFact)?.kind==MedicineKind.MEDICATION}.map{it.edit.record}.toSet()
  val medication=mutableListOf<B1FactRow>()
  val reactions=mutableListOf<B1FactRow>()
  val plans=mutableListOf<B1PlanRow>()
  for(h in histories.values){
   val head=h.last()
   when(val value=head.value){
    is MedicationFact -> {
     val unavailable=value.links.filter{it.kind==LinkKind.MEDICATION&&it.record !in activeMedicationIds}.map{it.record}
     val fact=B1FactRow(h.toList(),head,unavailable)
     if(value.kind==MedicineKind.MEDICATION)medication+=fact else reactions+=fact
    }
    is DosePlan -> {
     val planned=!head.voided&&value.enabled&&day>=value.start&&(value.end==null||day<=value.end)
     plans+=B1PlanRow(h.toList(),head,planned)
    }
    else -> Unit
   }
  }
  val definitions=plans.count{it.current}
  val capacity=B1PlanCapacity(definitions,plans.count{it.current&&it.plan.enabled},plans.count{it.plannedForDay},
      plans.count{!it.current},if(definitions<=DESKTOP_CURRENT_DEFINITION_LIMIT)B1DesktopCapacity.FITS_CURRENT_DEFINITION_LIMIT else B1DesktopCapacity.REVIEW_REQUIRED)
  // A plan or reminder acknowledgement is never evidence of an actual medication fact or adherence.
  val adherence=Adherence.entries.associateWith{state->medication.count{it.current&&it.fact.adherence==state}}
  return B1ReadView(journal.space,journal.source,revisions.size,journal.events.size,journal.generation,
      medication.toList(),reactions.toList(),plans.toList(),adherence,capacity)
 }
}
