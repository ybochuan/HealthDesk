package org.healthdesk.preview
import androidx.compose.runtime.Composable
import org.healthdesk.contract.Hinge

/** Ordinary APK and M4 do not contain the simulated Health Connect entry. */
@Suppress("UNUSED_PARAMETER")
@Composable internal fun M5Entry(gate:MemberGate,geometry:List<Hinge>)=Unit

@Suppress("UNUSED_PARAMETER")
internal fun memberSourceStore(database:MemberDatabase, space:String, slot:Slot)=Unit
