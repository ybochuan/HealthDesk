package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.nio.file.Files
import java.security.SecureRandom
import org.healthdesk.care.*
import org.junit.After
import org.junit.Assert.*
import org.junit.Test

class M6ReportNativeTest {
    private val ctx=InstrumentationRegistry.getInstrumentation().targetContext
    private val ids=Slot.entries.associateWith { newId() }
    private val keys=Slot.entries.associateWith { ByteArray(32).also(SecureRandom()::nextBytes) }

    private fun open(slot:Slot=Slot.A,create:Boolean=true):OpenMember {
        System.loadLibrary("sqlcipher")
        val id=ids.getValue(slot)
        return MemberStore.attach(ctx,ctx.noBackupFilesDir.resolve(id).path,slot,id,keys.getValue(slot).copyOf(),create)
    }
    @After fun removeOnlyOwnedSyntheticFiles() {
        keys.values.forEach { it.fill(0) }
        val root=ctx.noBackupFilesDir.canonicalFile
        for(id in ids.values) for(suffix in listOf("","-journal","-wal","-shm")) {
            val file=File(root,id+suffix)
            assertEquals(root,file.canonicalFile.parentFile)
            assertFalse(Files.isSymbolicLink(file.toPath()))
            if(file.exists()) assertTrue("remove only the generated synthetic fixture",file.delete())
        }
    }
    private fun reject(code:String,run:()->Unit) {
        val e=runCatching(run).exceptionOrNull()
        assertTrue("expected "+code+", got "+e,e is LocalFailure && e.failure.definition.code==code)
    }

    /** Synthetic dedicated installation only. The callback is not a MemberGate test. */
    @Test fun sessionOnlyNoPersistenceOrCrossMemberReview() {
        val old=open().use { a -> open(Slot.B).use { b ->
            val session=a.measurements.reports
            val book=session.read { true }
            assertSame(book,session.read { true })
            val e=book.command(0,ReviewAction.CONFIRM,book.candidates[0])
            val other=b.measurements.reports
            assertEquals(CareSource.CAREGIVER_MANUAL,other.read { true }.source)
            reject("session.locked") { other.change(e) { true } }
            var calls=0
            reject("session.locked") { session.change(e) { ++calls==1 } }
            assertTrue(session.read { true }.active().isEmpty())
            val confirmed=session.change(e) { true }
            assertEquals(1,confirmed.active().size)
            reject("record.stateConflict") { session.change(e) { true } }
            val v=confirmed.command(0,ReviewAction.VOID,null,newId(),"synthetic")
            assertTrue(session.change(v) { true }.active().isEmpty())
            assertTrue(other.read { true }.active().isEmpty())
            assertTrue(a.measurements.care.read { true }.events.isEmpty())
            a.verifyEmptyScope()
            b.verifyEmptyScope()
            book.document
        } }
        open(create=false).use { a ->
            val fresh=a.measurements.reports.read { true }
            assertNotEquals(old,fresh.document)
            assertTrue(fresh.history(0).isEmpty())
            a.verifyEmptyScope()
        }
    }
}
