package org.healthdesk.preview
import java.time.LocalDate
import org.healthdesk.care.CareJournal
internal object B1ReadOnlyWorkspace {
 fun from(currentSpace:String,journal:CareJournal,day:LocalDate):B1ReadView?=null
}
