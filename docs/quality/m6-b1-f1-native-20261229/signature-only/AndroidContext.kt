package android.content
import java.io.File
/** Compile-only declaration, NEVER an Android runtime or test fixture implementation. */
open class Context { val noBackupFilesDir:File get()=error("signature-only") }
