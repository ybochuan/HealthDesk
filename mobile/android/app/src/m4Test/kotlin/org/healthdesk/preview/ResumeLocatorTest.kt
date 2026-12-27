package org.healthdesk.preview

import org.healthdesk.contract.ReceiptKey
import org.healthdesk.preview.transport.r3.*
import org.junit.Assert.*
import org.junit.Test

class ResumeLocatorTest {
    private val anchor=WeightAnchor("a".repeat(32),"b".repeat(64),"c".repeat(64),"d".repeat(64),
        "e".repeat(32),"f".repeat(32),"self","1".repeat(32),
        "2026-01-18T00:00:00.000Z","2026-01-18T23:59:59.999Z","2".repeat(32),1,"3".repeat(64))
    private val key=ReceiptKey(anchor.binding,1,"12345678-abcd-4321-8abc-abcdef123456","4".repeat(64))
    private val now=1800000000L
    private val fields=listOf("2",anchor.receiver,"10.0.2.2","12345",anchor.root,anchor.server,anchor.leaf,
        anchor.keyRun,anchor.binding,"1",key.batch,key.digest,anchor.digest(),"5".repeat(32),(now+90).toString())
    private fun parse(f:List<String>,time:Long=now):ResumeWindowLocator {
        val raw=f.joinToString("|")
        return ResumeWindowLocator.read(raw,hash(raw.toByteArray()),time)
    }
    @Test fun evenSameInvitationCannotReplaceOriginalTrustOrKeystoreReference() {
        val pins=listOf(anchor.receiver,anchor.root,anchor.server,anchor.leaf,anchor.keyRun)
        anchor.requireTransport(pins[0],pins[1],pins[2],pins[3],pins[4])
        for(i in pins.indices) {
            val altered=pins.toMutableList().apply { this[i]="9".repeat(this[i].length) }
            assertTrue(runCatching {
                anchor.requireTransport(altered[0],altered[1],altered[2],altered[3],altered[4])
            }.isFailure)
        }
    }
    @Test fun onlyExactStoredStableAnchorAndOriginalReceipt() {
        val locator=parse(fields)
        locator.requireMatch(anchor,key)
        assertEquals(12345,locator.port)
        val newWindow=fields.toMutableList().apply { this[3]="12346";this[13]="6".repeat(32);this[14]=(now+120).toString() }
        parse(newWindow).requireMatch(anchor,key)
        for((index,value) in listOf(1 to "9".repeat(32),4 to "9".repeat(64),5 to "9".repeat(64),
            6 to "9".repeat(64),7 to "9".repeat(32),8 to "9".repeat(32),9 to "3",
            10 to "87654321-abcd-4321-8abc-abcdef123456",11 to "9".repeat(64),12 to "9".repeat(64))) {
            val mutation=fields.toMutableList().apply { this[index]=value }
            assertTrue(runCatching { parse(mutation).requireMatch(anchor,key) }.isFailure)
        }
        assertTrue(runCatching { locator.requireMatch(anchor.copy(instance="9".repeat(32)),key) }.isFailure)
        assertTrue(runCatching { parse(fields,now+90) }.isFailure)
        assertTrue(runCatching { ResumeWindowLocator.read(fields.joinToString("|"),"0".repeat(64),now) }.isFailure)
    }
}
