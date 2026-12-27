package org.healthdesk.preview

import androidx.compose.runtime.*
import androidx.lifecycle.ViewModel
import java.time.LocalDate

internal sealed interface ShellEvent {
    data class Choose(val slot: Slot) : ShellEvent
    data class Navigate(val page: Int) : ShellEvent
    data class Calendar(val day: Long) : ShellEvent
}

/** Only navigation survives configuration replacement. No handle, lease or member records. */
internal class ShellState : ViewModel() {
    private var last: Slot? = null
    var page by mutableIntStateOf(0)
        private set
    var day by mutableLongStateOf(LocalDate.now().toEpochDay())
        private set

    fun accept(event: ShellEvent) {
        when (event) {
            is ShellEvent.Choose -> if (last != event.slot) {
                last = event.slot
                page = 0
                day = LocalDate.now().toEpochDay()
            }
            is ShellEvent.Navigate -> if (event.page in 0..3) page = event.page
            is ShellEvent.Calendar -> day = event.day
        }
    }
}
