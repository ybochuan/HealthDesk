package org.healthdesk.care
import java.time.*
// Compile in the same module as the actual frozen CareTasks.kt to exercise internal checked().
fun checkFrozenCareMoment(day:String,time:String,zone:String?,offset:Int,utc:String):Boolean=runCatching{
 CareMoment(LocalDate.parse(day),LocalTime.parse(time),zone,offset,Instant.parse(utc)).checked()
}.isSuccess
