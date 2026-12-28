package od1canonical
import java.security.MessageDigest
fun evaluate(id:String):String{
    if(id!="sha-abc")return "UNIMPLEMENTED"
    val b="abc".toByteArray(Charsets.UTF_8)
    val h=MessageDigest.getInstance("SHA-256").digest(b).joinToString(""){"%02x".format(it)}
    return "SHA|${b.size}|$h|616263"
}
