package org.healthdesk.preview

import androidx.compose.runtime.Composable
import org.healthdesk.contract.Hinge

/** Default APK has no experiment UI, network permission, receiver or transport. */
@Suppress("UNUSED_PARAMETER")
@Composable internal fun M4Entry(gate: MemberGate, geometry: List<Hinge>) = Unit
