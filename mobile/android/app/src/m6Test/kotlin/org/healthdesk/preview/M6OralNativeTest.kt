package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.nio.file.Files
import java.security.SecureRandom
import org.healthdesk.care.*
import org.junit.After
import org.junit.Assert.*
import org.junit.Test

class M6OralNativeTest {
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
    @Test fun ordinaryOralRowsRollbackAndReopenInTheirOwnSpace() {
        val row=OralRow(OralKind.BRUSH,"2001-01-01","08:00",null,listOf(11,85),"","sample","")
        val id=newId()
        open().use { a -> open(Slot.B).use { b ->
            val repo=a.measurements.oral
            val before=repo.read { true }
            a.verifyEmptyScope()
            val create=before.command(id,newId(),OralAction.CREATE,row,"")
            var checks=0
            reject("session.locked") { repo.change(create) { ++checks==1 } }
            a.verifyEmptyScope()
            reject("session.locked") { b.measurements.oral.change(create) { true } }
            assertEquals(0,b.measurements.oral.read { true }.size)
            val one=repo.change(create) { true }
            assertEquals(1,repo.change(create) { true }.size)
            reject("operation.conflict") { repo.change(create.copy(record=newId())) { true } }
            val edit=one.command(id,newId(),OralAction.EDIT,row.copy(seconds=0),"fixture")
            val two=repo.change(edit) { true }
            reject("record.revisionConflict") { repo.change(edit.copy(operation=newId())) { true } }
            val gone=repo.change(two.command(id,newId(),OralAction.VOID,null,"fixture")) { true }
            repo.change(gone.command(id,newId(),OralAction.RESTORE,null,"fixture")) { true }
            assertTrue(a.measurements.care.read { true }.events.isEmpty())
            assertEquals(0,a.measurements.cycles.read { true }.size)
            reject("restore.schemaUnsupported") { a.verifyEmptyScope() }
        } }
        open(create=false).use { a ->
            val history=a.measurements.oral.read { true }.history(id)
            assertEquals(4,history.size)
            assertEquals(row,history.first().row)
            assertTrue(history[2].voided)
            assertFalse(history.last().voided)
            assertEquals(0,history.last().row.seconds)
            assertEquals(CareSource.SELF_MANUAL,history.last().source)
        }
    }

    /** Dedicated synthetic install only. No real authorization or plan linkage. */
    @Test fun standaloneClinicalAndCareShareOneHistory() {
        val key=newId()
        val care=OralRow(OralKind.BRUSH,"2001-01-01","08:00",0,listOf(11,85),"fixture","","")
        val profile=care.copy(kind=OralKind.PROFILE,product="",seconds=null,detail="  synthetic  ")
        val review=profile.copy(kind=OralKind.REVIEW,teeth=emptyList())
        open().use { a -> open(Slot.B).use { b ->
            val repo=a.measurements.oral
            val empty=repo.read { true }
            reject("input.invalid") {
                repo.change(empty.command(key,newId(),OralAction.CREATE,profile.copy(teeth=emptyList()),"")) { true }
            }
            a.verifyEmptyScope()
            val first=repo.change(empty.command(key,newId(),OralAction.CREATE,care,"")) { true }
            val edit=first.command(key,newId(),OralAction.EDIT,profile,"fixture")
            reject("session.locked") { b.measurements.oral.change(edit) { true } }
            var calls=0
            reject("session.locked") { repo.change(edit) { ++calls==1 } }
            assertEquals(care,repo.read { true }.heads.single().row)
            val second=repo.change(edit) { true }
            val third=repo.change(second.command(key,newId(),OralAction.EDIT,review,"fixture")) { true }
            val archived=repo.change(third.command(key,newId(),OralAction.VOID,null,"fixture")) { true }
            repo.change(archived.command(key,newId(),OralAction.RESTORE,null,"fixture")) { true }
            assertEquals(0,b.measurements.oral.read { true }.size)
            assertTrue(a.measurements.care.read { true }.events.isEmpty())
            assertEquals(0,a.measurements.encounters.read { true }.size)
            reject("restore.schemaUnsupported") { a.verifyEmptyScope() }
        } }
        open(create=false).use { a ->
            val history=a.measurements.oral.read { true }.history(key)
            assertEquals(listOf(care,profile,review,review,review),history.map { it.row })
            assertTrue(history[3].voided)
            assertFalse(history.last().voided)
        }
    }
}
