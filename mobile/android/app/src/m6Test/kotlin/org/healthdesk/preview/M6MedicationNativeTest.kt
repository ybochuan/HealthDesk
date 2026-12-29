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

class M6MedicationNativeTest {
    private val ctx=InstrumentationRegistry.getInstrumentation().targetContext
    private val ids=Slot.entries.associateWith { newId() }
    private val keys=Slot.entries.associateWith { ByteArray(32).also(SecureRandom()::nextBytes) }
    private val day=LocalDate.parse("2026-12-28")
    private val moment=CareMoment(day,LocalTime.of(9,10),"Asia/Shanghai",480,Instant.parse("2026-12-28T01:10:00Z"))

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

    @Test fun planLimitAndManualReceiptSurviveReopen() {
        val plan=DosePlan("sample",LocalTime.NOON,day,null,false)
        val fact=MedicationFact(MedicineKind.MEDICATION,"sample",moment,"0.50 unit","",null,null,
            Adherence.NO,"","",emptyList())
        lateinit var saved:CareVersion
        open().use { m ->
            val store=m.measurements.care
            repeat(100) { n ->
                store.change(CareEdit(m.spaceId,newId(),newId(),n,null,CareAction.ADD,plan,"")) { true }
            }
            val view=MedicationWorkspace(store.read { true }.book)
            assertEquals(100,view.definitions)
            assertTrue(view.records.isEmpty())
            val overflow=view.command(newId(),newId(),CareAction.ADD,plan,"")
            reject("input.invalid") { store.change(overflow) { true } }
            val request=view.command(newId(),newId(),CareAction.ADD,fact,"")
            var checks=0
            reject("session.locked") { store.change(request) { ++checks==1 } }
            assertEquals(100,store.read { true }.events.size)
            saved=store.change(request) { true }
            assertEquals(saved,store.change(request) { true })
            reject("operation.conflict") { store.change(request.copy(value=fact.copy(dose="changed"))) { true } }
            reject("record.revisionConflict") { store.change(overflow) { true } }
        }
        open(create=false).use { m ->
            val journal=m.measurements.care.read { true }
            assertEquals(101,journal.events.size)
            assertEquals(saved,MedicationWorkspace(journal.book).records.single())
            assertFalse(journal.settings.enabled)
            assertTrue(journal.reminders.revisions.isEmpty())
        }
    }
}
