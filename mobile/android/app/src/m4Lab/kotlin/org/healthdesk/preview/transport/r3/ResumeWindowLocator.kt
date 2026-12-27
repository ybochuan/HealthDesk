package org.healthdesk.preview.transport.r3

import org.healthdesk.contract.ReceiptKey
import org.healthdesk.preview.WeightAnchor

/** Newly confirmed short-lived endpoint designation for exactly one stored
 * original. It cannot create or replace a grant, or authorize an upload. */
internal class ResumeWindowLocator private constructor(
    val receiver:String, val port:Int, val root:String, val server:String, val leaf:String,
    val keyRun:String, val binding:String, val generation:Long, val batch:String,
    val digest:String, val anchorDigest:String, val nonce:String, val expires:Long
) {
    fun requireMatch(anchor:WeightAnchor,key:ReceiptKey) {
        require(receiver==anchor.receiver && root==anchor.root && server==anchor.server &&
            leaf==anchor.leaf && keyRun==anchor.keyRun && binding==anchor.binding &&
            generation==anchor.generation && anchorDigest==anchor.digest() &&
            key.binding==binding && key.generation==generation && key.batch==batch && key.digest==digest)
    }
    companion object {
        fun read(raw:String,confirmed:String,now:Long):ResumeWindowLocator {
            require(raw.length in 1..768 && raw.all { it.code in 33..126 } && hash(raw.toByteArray())==confirmed)
            val f=raw.split('|')
            require(f.size==15 && f[0]=="2" && f[1].matches(Regex("[0-9a-f]{32}([0-9a-f]{32})?")))
            require(f[2]=="10.0.2.2" && f[3].matches(Regex("[1-9][0-9]{0,4}")) && f[3].toInt() in 1..65535)
            require(listOf(4,5,6,11,12).all { f[it].matches(Regex("[0-9a-f]{64}")) })
            require(listOf(7,8,13).all { f[it].matches(Regex("[0-9a-f]{32}")) })
            require(f[9].matches(Regex("[1-9][0-9]{0,9}")) && f[9].toLong() in 1..4294967295L)
            require(f[10].matches(Regex("[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}")))
            require(f[14].matches(Regex("[1-9][0-9]{0,9}")) && now>=0 && f[14].toLong()-now in 1L..300L)
            return ResumeWindowLocator(f[1],f[3].toInt(),f[4],f[5],f[6],f[7],f[8],f[9].toLong(),
                f[10],f[11],f[12],f[13],f[14].toLong())
        }
    }
}
