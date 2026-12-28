package org.healthdesk.preview
import android.content.Context
import java.io.Closeable
import java.time.LocalDate
import org.healthdesk.care.*
/**
 * Non-executable signature shims for JVM type checking of the NEW Android-test source only.
 * source-signatures.py locks and checks corresponding actual app source/old test call sites.
 * Never run the new instrumented tests against these declarations.
 */
internal enum class Slot { A,B }
internal fun newId():String=error("signature-only")
internal data class Definition(val code:String)
internal data class Failure(val definition:Definition)
internal class LocalFailure(val failure:Failure):RuntimeException()
internal data class CareView(val journal:CareJournal,val from:LocalDate,val snapshot:ReminderSnapshot)
internal class CareStore {
 fun read(live:()->Boolean):CareJournal=error("signature-only")
 fun change(request:CareEdit,live:()->Boolean):CareVersion=error("signature-only")
 fun settings(request:CareEvent.Settings,live:()->Boolean):CareJournal=error("signature-only")
 fun view(live:()->Boolean):CareView=error("signature-only")
}
internal class ManualStore { val care:CareStore get()=error("signature-only") }
internal class OpenMember:Closeable {
 val slot:Slot get()=error("signature-only")
 val spaceId:String get()=error("signature-only")
 val measurements:ManualStore get()=error("signature-only")
 fun verifyEmptyScope():Unit=error("signature-only")
 override fun close():Unit=error("signature-only")
}
internal object MemberStore {
 fun attach(context:Context,name:String,slot:Slot,id:String,pass:ByteArray,create:Boolean):OpenMember=error("signature-only")
}
