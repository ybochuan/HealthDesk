package org.healthdesk.preview

import androidx.compose.runtime.Composable

/** Ordinary builds render no feature entry and do not link the M7 module. */
@Suppress("UNUSED_PARAMETER")
@Composable
internal fun M7NativeEntry(gate: MemberGate) = Unit
