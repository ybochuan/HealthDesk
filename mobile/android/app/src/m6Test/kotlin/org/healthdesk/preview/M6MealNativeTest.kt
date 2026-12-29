package org.healthdesk.preview

import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.nio.file.Files
import java.security.SecureRandom
import org.healthdesk.care.*
import org.junit.After
import org.junit.Assert.*
import org.junit.Test

class M6MealNativeTest {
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
    @Test fun templateAndMealRollbackIsolationAndNoWaterWrite() {
        val template=MealRow(MealKind.DRINK,listOf(MealFood("Water",true,"0.00","mL")),
            listOf("synthetic"),"sample","original","Fixture",null)
        val t=newId();val m=newId()
        open().use { a -> open(Slot.B).use { b ->
            val repo=a.measurements.meals
            val initial=repo.read { true }
            a.verifyEmptyScope()
            val define=initial.command(t,newId(),MealAction.CREATE,template,"")
            var calls=0
            reject("session.locked") { repo.change(define) { ++calls==1 } }
            a.verifyEmptyScope()
            reject("session.locked") { b.measurements.meals.change(define) { true } }
            assertEquals(0,b.measurements.meals.read { true }.size)
            val one=repo.change(define) { true }
            val row=one.copyTemplate(t,"2001-01-01T23:45")
            val create=one.command(m,newId(),MealAction.CREATE,row,"")
            calls=0
            reject("session.locked") { repo.change(create) { ++calls==1 } }
            assertEquals(1,repo.read { true }.size)
            val two=repo.change(create) { true }
            val edit=two.command(t,newId(),MealAction.EDIT,template.copy(note="changed"),"fixture")
            val three=repo.change(edit) { true }
            assertEquals(3,repo.change(create) { true }.size)
            reject("operation.conflict") { repo.change(create.copy(record=newId())) { true } }
            reject("record.stateConflict") { repo.change(create.copy(record=newId(),operation=newId())) { true } }
            reject("record.revisionConflict") { repo.change(edit.copy(operation=newId())) { true } }
            val gone=repo.change(three.command(t,newId(),MealAction.VOID,null,"fixture")) { true }
            val voided=repo.change(gone.command(m,newId(),MealAction.VOID,null,"fixture")) { true }
            repo.change(voided.command(m,newId(),MealAction.RESTORE,null,"fixture")) { true }
            assertTrue(a.measurements.life.read { true }.events.isEmpty())
            assertTrue(a.measurements.care.read { true }.events.isEmpty())
            assertEquals(0,a.measurements.cycles.read { true }.size)
            assertEquals(0,a.measurements.oral.read { true }.size)
            reject("restore.schemaUnsupported") { a.verifyEmptyScope() }
        } }
        open(create=false).use { a ->
            val book=a.measurements.meals.read { true }
            assertEquals(6,book.size)
            assertTrue(book.history(t).last().voided)
            val latest=book.history(m).last()
            assertFalse(latest.voided)
            assertEquals(MealOrigin(t,1),latest.row.meal?.origin)
            assertEquals("original",latest.row.note)
            assertEquals("0.00",latest.row.foods.single().amount)
            assertTrue(a.measurements.life.read { true }.events.isEmpty())
        }
    }
}
