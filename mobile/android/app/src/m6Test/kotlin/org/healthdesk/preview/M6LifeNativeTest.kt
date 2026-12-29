package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.nio.file.Files
import java.security.SecureRandom
import org.healthdesk.care.*
import org.junit.After
import org.junit.Assert.*
import org.junit.Test

class M6LifeNativeTest {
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
    @Test fun memberLocalHistoryAndLateLockRollback() {
        val water=LifeTemplate("Sample",LifeKind.QUANTITY,"mL",true,true)
        val row=LifeReading("2001-01-01","23:00","0.000000","synthetic")
        val metric=newId()
        val op=newId()
        open().use { a -> open(Slot.B).use { b ->
            val repo=a.measurements.life
            val empty=repo.read { true }
            a.verifyEmptyScope()
            val define=empty.command(metric,LifeAction.DEFINE,"",water)
            var checks=0
            reject("session.locked") { repo.change(define) { ++checks==1 } }
            a.verifyEmptyScope()
            reject("session.locked") { b.measurements.life.change(define) { true } }
            assertTrue(b.measurements.life.read { true }.events.isEmpty())
            val one=repo.change(define) { true }
            val add=one.command(op,LifeAction.ADD,metric,reading=row)
            checks=0
            reject("session.locked") { repo.change(add) { ++checks==1 } }
            assertEquals(1,repo.read { true }.events.size)
            val two=repo.change(add) { true }
            assertEquals(2,repo.change(add) { true }.events.size)
            reject("operation.conflict") { repo.change(add.copy(reading=row.copy(value=null))) { true } }
            reject("record.revisionConflict") { repo.change(add.copy(operation=newId())) { true } }
            val edit=two.command(newId(),LifeAction.EDIT,op+"-0",reading=row.copy(value=null),reason="sample")
            val three=repo.change(edit) { true }
            val off=three.command(newId(),LifeAction.CONFIGURE,metric,water.copy(enabled=false),reason="sample")
            assertTrue(repo.change(off) { true }.visibleRows().isEmpty())
            assertTrue(a.measurements.care.read { true }.events.isEmpty())
            assertEquals(0,a.measurements.cycles.read { true }.size)
            assertEquals(0,a.measurements.oral.read { true }.size)
            reject("restore.schemaUnsupported") { a.verifyEmptyScope() }
        } }
        open(create=false).use { a ->
            val book=a.measurements.life.read { true }
            assertEquals(4,book.events.size)
            assertEquals(row,book.events[1].change.reading)
            assertNull(book.entries.getValue(op+"-0").reading.value)
            assertFalse(book.templates.getValue(metric).enabled)
            assertTrue(book.visibleRows().isEmpty())
        }
    }
}
