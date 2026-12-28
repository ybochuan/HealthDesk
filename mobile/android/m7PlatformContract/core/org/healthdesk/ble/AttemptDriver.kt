package org.healthdesk.ble

/**
 * One selection/claim/lease and one serialized operation owner. Android registers every callback
 * on the same Handler as start/close. No scan, retry, reconnect or packet persistence here.
 * No platform call is made under SubscriptionLifecycle's monitor.
 */
internal class AttemptDriver<P:Any,C:Any,S:Any,H:Any,D:Any>(
    private val journal:SubscriptionLifecycle<P,C,S,H,D>, private val selected:P, private val profile:Profile,
    private val arm:((()->Unit)->(()->Unit)?)
):AutoCloseable {
    private var used=false
    private var disarm:(()->Unit)?=null
    var releaseFailed=false; private set
    fun start(connect:()->C?, peer:(C)->P, releaseOrphan:(C)->Unit) {
        if(used) return
        used=true
        if(!journal.mayConnect()) return
        try {
            val stop=arm { journal.deadlineFired(); afterBoundary() } ?: return close()
            disarm=stop
            if(!journal.mayConnect()) return close()
            val handle=connect() ?: return close()
            var transferred=false
            try {
                val observed=peer(handle)
                if(observed===selected) transferred=journal.returned(observed,handle)
            } finally {
                if(!transferred) {
                    close()
                    try { releaseOrphan(handle) } catch (_:Exception) { releaseFailed=true }
                }
            }
        } catch (_:Exception) { close() }
    }
    fun discover(p:P,c:C,issue:(C)->Boolean) {
        if(!journal.mayDiscover(p,c)) return
        try { journal.discoveryStarted(p,c,issue(c)) } catch (_:Exception) { close() }
    }
    fun subscribe(p:P,c:C,local:(C,H)->Boolean,write:(C,D,ByteArray)->Boolean) {
        try {
            val h=journal.localTarget(p,c) ?: return
            journal.localRegistered(p,c,h,local(c,h))
            val d=journal.writeTarget(p,c) ?: return
            val value=byteArrayOf(if(profile.notify) 1 else 2,0)
            journal.writeStarted(p,c,d,value,write(c,d,value.copyOf()))
        } catch (_:Exception) { close() }
    }
    fun afterBoundary() { if(journal.terminal) close() }
    override fun close() {
        journal.close(); val cancel=disarm;disarm=null
        try { cancel?.invoke() } catch (_:Exception) { releaseFailed=true }
    }
}
