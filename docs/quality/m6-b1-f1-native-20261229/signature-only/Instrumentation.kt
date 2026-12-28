package androidx.test.platform.app
import android.content.Context
/** Compile-only declarations. They deliberately cannot execute. */
class Instrumentation {
 val targetContext:Context get()=error("signature-only")
}
object InstrumentationRegistry {
 fun getInstrumentation():Instrumentation=error("signature-only")
}
