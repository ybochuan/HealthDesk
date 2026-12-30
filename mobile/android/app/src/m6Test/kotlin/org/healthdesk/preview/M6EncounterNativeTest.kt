package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.nio.file.Files
import java.security.SecureRandom
import org.healthdesk.care.*
import org.junit.After
import org.junit.Assert.*
import org.junit.Test

class M6EncounterNativeTest {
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
    @Test fun encounterIsolationAndIndependentFollow() {
        val key=newId()
        val row=EncounterRow("2024-02-29","Fixture","","","reason"," A\nB ","","return text","")
        open().use { a -> open(Slot.B).use { b ->
            val repo=a.measurements.encounters
            val initial=repo.read { true }
            a.verifyEmptyScope()
            val create=initial.command(key,newId(),EncounterAction.CREATE,row,"")
            var calls=0
            reject("session.locked") { repo.change(create) { ++calls==1 } }
            a.verifyEmptyScope()
            reject("session.locked") { b.measurements.encounters.change(create) { true } }
            val one=repo.change(create) { true }
            assertEquals(1,repo.change(create) { true }.size)
            reject("operation.conflict") { repo.change(create.copy(record=newId())) { true } }
            val edit=one.command(key,newId(),EncounterAction.EDIT,row.copy(note="fixture"),"why")
            calls=0
            reject("session.locked") { repo.change(edit) { ++calls==1 } }
            assertEquals(row,repo.read { true }.heads.single().row)
            val two=repo.change(edit) { true }
            reject("record.revisionConflict") { repo.change(edit.copy(operation=newId())) { true } }
            val three=repo.change(two.command(key,newId(),EncounterAction.VOID,null,"fixture")) { true }
            repo.change(three.command(key,newId(),EncounterAction.RESTORE,null,"fixture")) { true }
            assertTrue(a.measurements.care.read { true }.events.isEmpty())
            assertEquals(0,a.measurements.episodes.read { true }.size)
            assertEquals(0,b.measurements.encounters.read { true }.size)
            reject("restore.schemaUnsupported") { a.verifyEmptyScope() }
            val care=a.measurements.care
            val request=FollowWorkspace.from(care.read { true }.book).create(newId(),newId(),"2027-01-01","independent")
            val plan=care.change(request) { true }.value as FollowPlan
            assertNull(plan.link)
            assertNull(plan.completion)
            assertEquals(4,repo.read { true }.size)
        } }
        open(create=false).use { a ->
            val book=a.measurements.encounters.read { true }
            assertEquals(4,book.size)
            assertEquals(row,book.history(key).first().row)
            assertFalse(book.heads.single().voided)
            assertEquals(row.copy(note="fixture"),book.heads.single().row)
        }
    }
}
