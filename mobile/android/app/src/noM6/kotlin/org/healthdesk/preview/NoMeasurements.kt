@file:Suppress("UNUSED_PARAMETER")
package org.healthdesk.preview
import androidx.compose.runtime.Composable
import java.time.LocalDate

@Suppress("UNUSED_PARAMETER")
internal fun measurementStore(room:MemberDatabase, space:String, slot:Slot)=Unit

internal val measurementCards=emptySet<CardId>()
internal class ManualState(gate:MemberGate,epoch:Long) {
    val open=false
    val scrollKey=0
    fun back()=false
}
@Composable internal fun ManualEditor(state:ManualState,onDate:(LocalDate)->Unit)=Unit
@Composable internal fun MeasurementPage(state:ManualState,date:LocalDate?,change:(LocalDate)->Unit,weight:@Composable ()->Unit)=weight()
@Composable internal fun MeasurementCard(state:ManualState,card:CardItem,end:LocalDate)=Unit
@Composable internal fun ManualQuick(state:DailyState)=Unit
