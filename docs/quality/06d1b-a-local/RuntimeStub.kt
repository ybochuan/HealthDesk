package androidx.compose.runtime

// Compile-only. Does not simulate lifecycle.
class DisposeScope { fun onDispose(block:()->Unit) {} }
fun DisposableEffect(key:Any?,effect:DisposeScope.()->Unit) {}
