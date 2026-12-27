package org.healthdesk.preview

import java.security.MessageDigest
import java.time.Instant
import java.time.format.DateTimeFormatterBuilder

/** Stable, encrypted local authorization metadata. No bearer, endpoint, or
 * exportable device secret. Short window locators can only identify this grant. */
internal data class WeightAnchor(
    val receiver:String, val root:String, val server:String, val leaf:String,
    val keyRun:String, val slotId:String, val mode:String, val instance:String,
    val from:String, val until:String, val binding:String, val generation:Long,
    val scopeDigest:String
) {
    init {
        require(receiver.matches(Regex("[0-9a-f]{32}([0-9a-f]{32})?")))
        require(listOf(root,server,leaf,scopeDigest).all { it.matches(Regex("[0-9a-f]{64}")) })
        require(listOf(keyRun,slotId,instance,binding).all { it.matches(Regex("[0-9a-f]{32}")) })
        require(mode in setOf("self","delegate") && generation in 1..4294967295L)
        val fmt=DateTimeFormatterBuilder().appendInstant(3).toFormatter()
        require(Instant.parse(from)<Instant.parse(until) &&
            fmt.format(Instant.parse(from))==from && fmt.format(Instant.parse(until))==until)
    }

    fun requireMatch(g:WeightGrant) {
        require(g.once && g.scopeDigest==scopeDigest && g.slotId==slotId &&
            mode==(if(g.slot==Slot.A) "self" else "delegate") &&
            g.instance==instance && instance==sourceInstance(g.space) &&
            g.binding==binding && g.generation==generation &&
            g.from==Instant.parse(from) && g.until==Instant.parse(until))
    }

    fun requireTransport(receiver:String,root:String,server:String,leaf:String,keyRun:String) {
        require(this.receiver==receiver && this.root==root && this.server==server &&
            this.leaf==leaf && this.keyRun==keyRun)
    }

    fun encode()=listOf("m4-grant-anchor-1",receiver,root,server,leaf,keyRun,slotId,mode,
        "manual","android.manual.weight",instance,"weight",from,until,"once",binding,
        generation.toString(),scopeDigest).joinToString("|")

    fun digest()=MessageDigest.getInstance("SHA-256").digest(encode().toByteArray(Charsets.US_ASCII))
        .joinToString("") { "%02x".format(it) }

    companion object {
        fun parse(raw:String):WeightAnchor {
            require(raw.length in 1..768 && raw.all { it.code in 33..126 })
            val f=raw.split('|')
            require(f.size==18 && f[0]=="m4-grant-anchor-1" && f[8]=="manual" &&
                f[9]=="android.manual.weight" && f[11]=="weight" && f[14]=="once")
            return WeightAnchor(f[1],f[2],f[3],f[4],f[5],f[6],f[7],f[10],f[12],f[13],
                f[15],f[16].toLong(),f[17]).also { require(it.encode()==raw) }
        }
    }
}
