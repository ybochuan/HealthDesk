package androidx.compose.runtime
import kotlin.reflect.KProperty
@Target(AnnotationTarget.TYPE,AnnotationTarget.FUNCTION)
annotation class Composable
class Mutable<T>(var v:T)
operator fun <T> Mutable<T>.getValue(r:Any?,p:KProperty<*>):T=v
operator fun <T> Mutable<T>.setValue(r:Any?,p:KProperty<*>,n:T){v=n}
fun <T> mutableStateOf(v:T)=Mutable(v)
fun mutableIntStateOf(v:Int)=Mutable(v)
inline fun <T> remember(r:Any?,block:()->T):T=block()
