package org.healthdesk.preview.transport.r3

import java.io.ByteArrayOutputStream
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Proxy
import java.net.Socket
import java.security.KeyStore
import java.security.Principal
import java.security.cert.X509Certificate
import javax.net.ssl.SSLEngine
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLSocket
import javax.net.ssl.TrustManagerFactory
import javax.net.ssl.X509ExtendedKeyManager
import org.healthdesk.contract.R3Call
import org.healthdesk.contract.R3Codec
import org.healthdesk.contract.R3Reply
import org.healthdesk.contract.ReceiptKey
import org.healthdesk.preview.WeightAnchor

/** Debug source set only. No configurable URL, DNS lookup, OS roots, proxy, HTTP
 * redirects, connection pooling or resubmission. Each call uses a fresh TLS context. */
internal class LabChannel private constructor(
    private val port:Int, private val rootPin:String, private val serverPin:String,
    private val device:Device, private val root:X509Certificate, private val leaf:X509Certificate,
    private val live:()->Boolean, private val track:(Socket)->Unit, private val untrack:(Socket)->Unit,
    private val original:ReceiptKey?
) {
    init { device.verify(root,leaf,rootPin) }

    constructor(invite:Invite,device:Device,root:X509Certificate,leaf:X509Certificate,
                approval:ApprovedWeight,live:()->Boolean,track:(Socket)->Unit={},untrack:(Socket)->Unit={}) :
        this(invite.port,invite.root,invite.server,device,root,leaf,live,track,untrack,null) {
        require(approval.peer==hash(leaf.encoded))
        approval.requireMatch(invite)
    }

    companion object {
        fun resume(locator:ResumeWindowLocator,anchor:WeightAnchor,key:ReceiptKey,
                   device:Device,root:X509Certificate,leaf:X509Certificate,live:()->Boolean,
                   track:(Socket)->Unit={},untrack:(Socket)->Unit={}):LabChannel {
            locator.requireMatch(anchor,key)
            require(anchor.leaf==hash(leaf.encoded) && device.label==(if(anchor.mode=="self") "A" else "B"))
            return LabChannel(locator.port,anchor.root,anchor.server,device,root,leaf,live,track,untrack,key)
        }
    }

    private fun context(): SSLContext {
        val anchors = KeyStore.getInstance(KeyStore.getDefaultType()).apply {
            load(null,null); setCertificateEntry("enrolled-root",root)
        }
        val tm = TrustManagerFactory.getInstance(TrustManagerFactory.getDefaultAlgorithm()).apply { init(anchors) }
        val km = object : X509ExtendedKeyManager() {
            override fun chooseClientAlias(types: Array<out String>?, issuers: Array<out Principal>?, socket: Socket?) =
                if (types?.contains("EC")==true && (issuers.isNullOrEmpty() || root.subjectX500Principal in issuers)) "client" else null
            override fun chooseEngineClientAlias(types: Array<out String>?, issuers: Array<out Principal>?, engine: SSLEngine?) =
                chooseClientAlias(types, issuers, null)
            override fun getCertificateChain(alias:String?) = if(alias=="client") arrayOf(leaf,root) else null
            override fun getPrivateKey(alias:String?) = if(alias=="client") device.privateKey else null
            override fun getClientAliases(type:String?,issuers:Array<out Principal>?) =
                if(type=="EC") arrayOf("client") else null
            override fun getServerAliases(type:String?,issuers:Array<out Principal>?):Array<String>?=null
            override fun chooseServerAlias(type:String?,issuers:Array<out Principal>?,socket:Socket?):String?=null
        }
        return SSLContext.getInstance("TLSv1.3").apply { init(arrayOf(km),tm.trustManagers,null) }
    }

    fun exchange(call:R3Call):R3Reply {
        original?.let { key ->
            require(when(call) {
                is R3Call.Renew -> call.bindingId==key.binding && call.generation==key.generation
                is R3Call.Lookup -> call.key==key
                else -> false
            })
        }
        check(live())
        // 10.0.2.2 is the AVD's host-loopback alias, never a LAN address.
        val address=InetAddress.getByAddress(byteArrayOf(10,0,2,2))
        Socket(Proxy.NO_PROXY).use { raw ->
            track(raw)
            try {
                check(live())
                raw.connect(InetSocketAddress(address,port),3000)
            (context().socketFactory.createSocket(raw,"10.0.2.2",port,true) as SSLSocket).use { sock ->
                sock.soTimeout=4000
                sock.enabledProtocols = arrayOf("TLSv1.3")
                sock.sslParameters=sock.sslParameters.apply {
                    endpointIdentificationAlgorithm="HTTPS"
                    applicationProtocols=arrayOf("http/1.1")
                }
                sock.startHandshake()
                check(sock.session.protocol=="TLSv1.3" && sock.applicationProtocol=="http/1.1")
                val server=sock.session.peerCertificates.first() as X509Certificate
                require(hash(server.publicKey.encoded)==serverPin)
                require(server.subjectAlternativeNames.any { it==listOf(7,"10.0.2.2") } &&
                    server.basicConstraints == -1 && server.extendedKeyUsage?.contains("1.3.6.1.5.5.7.3.1")==true)
                check(live())
                val bytes=R3Codec.request(port,call)
                try { check(live()); sock.outputStream.write(bytes); sock.outputStream.flush() } finally { bytes.fill(0) }
                val out=ByteArrayOutputStream()
                val chunk=ByteArray(1024)
                val deadline=android.os.SystemClock.elapsedRealtime()+4000
                while(true) {
                    check(live())
                    val remaining=deadline-android.os.SystemClock.elapsedRealtime()
                    check(remaining>0)
                    sock.soTimeout=remaining.toInt()
                    val n=sock.inputStream.read(chunk)
                    if(n<0) break
                    require(n>0 && n<=R3Codec.MAX_RESPONSE-out.size())
                    out.write(chunk,0,n)
                }
                check(live())
                val reply=out.toByteArray()
                try { return R3Codec.response(call,reply) } finally { reply.fill(0);chunk.fill(0) }
            }
            } finally { untrack(raw) }
        }
    }
}
