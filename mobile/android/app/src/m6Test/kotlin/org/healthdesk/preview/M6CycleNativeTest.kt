package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.nio.file.Files
import java.security.SecureRandom
import java.time.*
import org.healthdesk.care.*
import org.junit.After
import org.junit.Assert.*
import org.junit.Test

class M6CycleNativeTest {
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
    @Test fun ordinaryMemberReopenRollbackAndIsolation() {
        val period=CyclePeriod("2001-01-01",null,false,CycleGap.UNCERTAIN,"synthetic","")
        val id=newId()
        open().use { a -> open(Slot.B).use { b ->
            val repo=a.measurements.cycles
            val before=repo.read { true }
            a.verifyEmptyScope()
            val create=before.command(id,newId(),CycleAction.CREATE,period,"")
            var checks=0
            reject("session.locked") { repo.change(create) { ++checks==1 } }
            a.verifyEmptyScope()
            reject("session.locked") { b.measurements.cycles.change(create) { true } }
            assertEquals(0,b.measurements.cycles.read { true }.size)
            val one=repo.change(create) { true }
            assertEquals(1,repo.change(create) { true }.size)
            reject("operation.conflict") { repo.change(create.copy(record=newId())) { true } }
            val edit=one.command(id,newId(),CycleAction.EDIT,period.copy(end="2001-01-02"),"fixture")
            val two=repo.change(edit) { true }
            reject("record.revisionConflict") { repo.change(edit.copy(operation=newId())) { true } }
            val gone=repo.change(two.command(id,newId(),CycleAction.VOID,null,"fixture")) { true }
            repo.change(gone.command(id,newId(),CycleAction.RESTORE,null,"fixture")) { true }
            assertTrue(a.measurements.care.read { true }.events.isEmpty())
            reject("restore.schemaUnsupported") { a.verifyEmptyScope() }
        } }
        open(create=false).use { a ->
            val history=a.measurements.cycles.read { true }.history(id)
            assertEquals(4,history.size)
            assertEquals(period,history.first().period)
            assertTrue(history[2].voided)
            assertFalse(history.last().voided)
            assertEquals("2001-01-02",history.last().period.end)
        }
    }
}
