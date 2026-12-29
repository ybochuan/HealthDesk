package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.nio.file.Files
import java.security.SecureRandom
import org.healthdesk.care.*
import org.junit.After
import org.junit.Assert.*
import org.junit.Test

class M6EpisodeNativeTest {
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
    @Test fun episodeRollbackIsolationAndArchiveReplay() {
        val p=newId();val s=newId()
        val course=Course("synthetic","self","2024-01-01",null,"fixture")
        val point=Symptom(p,"synthetic","2024-11-03","01:30","America/New_York",-300,
            "2024-11-03T06:30:00.000Z","unknown","")
        open().use { a -> open(Slot.B).use { b ->
            val repo=a.measurements.episodes
            val empty=repo.read { true }
            a.verifyEmptyScope()
            val create=empty.command(p,newId(),EpisodeAction.CREATE,course,"")
            var calls=0
            reject("session.locked") { repo.change(create) { ++calls==1 } }
            a.verifyEmptyScope()
            reject("session.locked") { b.measurements.episodes.change(create) { true } }
            val one=repo.change(create) { true }
            val add=one.command(s,newId(),EpisodeAction.CREATE,point,"")
            calls=0
            reject("session.locked") { repo.change(add) { ++calls==1 } }
            assertEquals(1,repo.read { true }.size)
            val two=repo.change(add) { true }
            assertEquals(2,repo.change(add) { true }.size)
            reject("operation.conflict") { repo.change(add.copy(record=newId())) { true } }
            reject("episode.rangeInvalid") {
                repo.change(two.command(p,newId(),EpisodeAction.EDIT,course.copy(end="2024-10-01"),"fixture")) { true }
            }
            val remove=two.command(p,newId(),EpisodeAction.VOID,null,"fixture")
            val archived=repo.change(remove) { true }
            assertTrue(archived.points(p).isEmpty())
            reject("record.revisionConflict") { repo.change(remove.copy(operation=newId())) { true } }
            reject("record.stateConflict") {
                repo.change(archived.command(s,newId(),EpisodeAction.VOID,null,"fixture")) { true }
            }
            assertEquals(0,b.measurements.episodes.read { true }.size)
            assertTrue(a.measurements.care.read { true }.events.isEmpty())
            assertEquals(0,a.measurements.meals.read { true }.size)
            reject("restore.schemaUnsupported") { a.verifyEmptyScope() }
        } }
        open(create=false).use { a ->
            val repo=a.measurements.episodes
            val loaded=repo.read { true }
            assertEquals(3,loaded.size)
            assertTrue(loaded.points(p).isEmpty())
            assertEquals(point,loaded.history(s).single().row)
            val restored=repo.change(loaded.command(p,newId(),EpisodeAction.RESTORE,null,"fixture")) { true }
            assertEquals(point,restored.points(p).single().row)
            assertEquals(1,restored.history(s).size)
        }
    }
}
