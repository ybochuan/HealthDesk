package org.healthdesk.preview
import org.healthdesk.care.*
/** Test-only view of the existing CareJournal. Nothing here owns storage, authorization or alerts. */
internal enum class B1DesktopCapacity { FITS_CURRENT_DEFINITION_LIMIT, REVIEW_REQUIRED }
internal data class B1FactRow(val history:List<CareVersion>,val head:CareVersion,val unavailableMedicationTargets:List<String>){
 val fact get()=head.value as MedicationFact
 val record get()=head.edit.record
 val current get()=!head.voided
}
internal data class B1PlanRow(val history:List<CareVersion>,val head:CareVersion,val plannedForDay:Boolean){
 val plan get()=head.value as DosePlan
 val record get()=head.edit.record
 val current get()=!head.voided
}
internal data class B1PlanCapacity(val currentDefinitions:Int,val enabledDefinitions:Int,val plannedDefinitions:Int,
 val archivedDefinitions:Int,val desktop:B1DesktopCapacity)
internal data class B1ReadView(val space:String,val source:CareSource,val careRevisionCount:Int,val journalEventCount:Int,
 val generation:Long,val medications:List<B1FactRow>,val reactions:List<B1FactRow>,val plans:List<B1PlanRow>,
 val adherence:Map<Adherence,Int>,val capacity:B1PlanCapacity)
