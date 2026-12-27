package org.healthdesk.care

import java.io.*
import java.time.*
import java.util.Collections

/** Closed, versioned event format for the opt-in member SQLCipher journal.
 * Only the native repository supplies current member identity, link proof and clock.
 * The JVM module alone grants no authorization. */
sealed interface CareEvent {
    val space:String
    val operation:String
    data class Record(val edit:CareEdit,val source:CareSource,val saved:Instant,val facts:Set<CareLink>):CareEvent {
        override val space get()=edit.space
        override val operation get()=edit.operation
    }
    data class Settings(override val space:String,override val operation:String,val expectedGeneration:Long,
        val value:ReminderSettings):CareEvent
    data class Receipt(val edit:ReminderEdit,val from:LocalDate,val zone:ZoneId,val row:ReminderRow):CareEvent {
        override val space get()=edit.space
        override val operation get()=edit.operation
    }
}

/** Append-only replay. A receipt's historical row must be reproduced by the same policy from
 * the preceding care revision/settings; it cannot supply a caller-invented deadline. */
class CareJournal private constructor(val space:String,val source:CareSource,private val history:List<CareEvent>,
    val book:CareBook,val reminders:ReminderBook,val settings:ReminderSettings,val generation:Long) {
    constructor(space:String,source:CareSource):this(space,source,emptyList(),CareBook(space),ReminderBook(space),ReminderSettings(),1L)
    val events:List<CareEvent> get()=history.toList()

    fun append(event:CareEvent):CareJournal {
        careRequire(event.space==space,"session.locked")
        careRequire(careId.matches(event.operation))
        // Canonical round-trip also severs all caller-owned collection references.
        val copy=CareJournalCodec.decode(CareJournalCodec.encode(event))
        history.firstOrNull { it.operation==copy.operation }?.let {
            careRequire(it==copy,"operation.conflict")
            return this
        }
        careRequire(history.size<MAX_EVENTS,"storage.failed")
        return when(copy) {
            is CareEvent.Record -> {
                careRequire(copy.source==source,"session.locked")
                careRequire(copy.facts.all { it.space==space && it.kind!=LinkKind.MEDICATION },"record.linkLost")
                CareJournal(space,source,history+copy,book.apply(copy.edit,source,copy.saved,copy.facts),
                    reminders,settings,generation+1)
            }
            is CareEvent.Settings -> {
                careRequire(copy.expectedGeneration==generation,"record.revisionConflict")
                careRequire(careClock(copy.value.followClock)&&copy.value!=settings)
                CareJournal(space,source,history+copy,book,reminders,copy.value,generation+1)
            }
            is CareEvent.Receipt -> {
                val snapshot=ReminderRules.snapshot(book,settings,generation,copy.from,copy.zone)
                careRequire(snapshot.rows.singleOrNull { it.key==copy.edit.key }==copy.row,"alert.paused")
                CareJournal(space,source,history+copy,book,reminders.apply(copy.edit,snapshot),settings,generation)
            }
        }
    }
    companion object {
        // This is an isolated, bounded candidate. Never truncate an existing journal.
        const val MAX_EVENTS=1024
        fun replay(space:String,source:CareSource,events:List<CareEvent>):CareJournal {
            careRequire(events.size<=MAX_EVENTS,"storage.failed")
            return try {
                var journal=CareJournal(space,source)
                events.forEach { event ->
                    val next=journal.append(event)
                    careRequire(next.history.size==journal.history.size+1,"storage.failed")
                    journal=next
                }
                journal
            } catch(_:Exception) { throw CareRejection("storage.failed") }
        }
    }
}

/** Bounded canonical codec, explicit discriminants, no Java object deserialization.
 * Corrupt, trailing, unknown-version or noncanonical input fails closed. */
object CareJournalCodec {
    private const val VERSION=1
    const val MAX_BYTES=262144
    private fun DataOutputStream.str(s:String)=writeUTF(s)
    private fun DataInputStream.str()=readUTF()
    private fun DataOutputStream.opt(s:String?) { writeBoolean(s!=null);if(s!=null) str(s) }
    private fun DataInputStream.opt()=if(readBoolean()) str() else null
    private fun DataOutputStream.link(v:CareLink) { str(v.space);str(v.kind.name);str(v.record);opt(v.revision) }
    private fun DataInputStream.link()=CareLink(str(),LinkKind.valueOf(str()),str(),opt())
    private fun DataOutputStream.optLink(v:CareLink?) { writeBoolean(v!=null);if(v!=null) link(v) }
    private fun DataInputStream.optLink()=if(readBoolean()) link() else null
    private fun DataOutputStream.links(v:Collection<CareLink>) {
        careRequire(v.size<=500)
        writeInt(v.size);v.forEach { link(it) }
    }
    private fun DataInputStream.links():List<CareLink> {
        val length=readInt()
        require(length in 0..500)
        return Collections.unmodifiableList(List(length) { link() })
    }
    private fun DataOutputStream.target(t:NightTarget?) {
        writeBoolean(t!=null)
        if(t!=null) { str(t.bed.toString());str(t.wake.toString());writeInt(t.window) }
    }
    private fun DataInputStream.target()=if(readBoolean()) NightTarget(LocalTime.parse(str()),LocalTime.parse(str()),readInt()) else null
    private fun DataOutputStream.value(v:CareValue?) {
        when(v) {
            null -> writeByte(0)
            is RoutinePlan -> { writeByte(1);str(v.effective.toString());target(v.weekday);target(v.weekend) }
            is FollowPlan -> { writeByte(2);str(v.due.toString());str(v.reason);str(v.status.name);optLink(v.link);optLink(v.completion) }
            is DosePlan -> { writeByte(3);str(v.name);str(v.time.toString());str(v.start.toString());opt(v.end?.toString());writeBoolean(v.enabled) }
            is MedicationFact -> {
                writeByte(4);str(v.kind.name);str(v.name)
                str(v.moment.day.toString());str(v.moment.clock.toString());opt(v.moment.zone)
                writeInt(v.moment.offsetMinutes);str(v.moment.instant.toString())
                str(v.dose);str(v.frequency);opt(v.start?.toString());opt(v.end?.toString());opt(v.adherence?.name)
                str(v.stop);str(v.note);links(v.links)
            }
        }
    }
    private fun DataInputStream.value():CareValue?=when(readUnsignedByte()) {
        0 -> null
        1 -> RoutinePlan(LocalDate.parse(str()),target(),target())
        2 -> FollowPlan(LocalDate.parse(str()),str(),FollowStatus.valueOf(str()),optLink(),optLink())
        3 -> DosePlan(str(),LocalTime.parse(str()),LocalDate.parse(str()),opt()?.let(LocalDate::parse),readBoolean())
        4 -> MedicationFact(MedicineKind.valueOf(str()),str(),CareMoment(LocalDate.parse(str()),LocalTime.parse(str()),opt(),
            readInt(),Instant.parse(str())),str(),str(),opt()?.let(LocalDate::parse),opt()?.let(LocalDate::parse),
            opt()?.let(Adherence::valueOf),str(),str(),links())
        else -> error("unknown care value")
    }
    private fun DataOutputStream.settings(v:ReminderSettings) {
        writeBoolean(v.enabled);writeBoolean(v.routine);writeBoolean(v.follow);writeBoolean(v.medication)
        str(v.followClock.toString());str(v.routineMode.name)
    }
    private fun DataInputStream.settings()=ReminderSettings(readBoolean(),readBoolean(),readBoolean(),readBoolean(),
        LocalTime.parse(str()),RoutineMode.valueOf(str()))
    private fun DataOutputStream.row(v:ReminderRow) {
        str(v.key);str(v.kind.name);str(v.day.toString());str(v.clock.toString())
        opt(v.wakeDay?.toString());opt(v.source);opt(v.deadline?.toString())
    }
    private fun DataInputStream.row()=ReminderRow(str(),ReminderKind.valueOf(str()),LocalDate.parse(str()),
        LocalTime.parse(str()),opt()?.let(LocalDate::parse),opt(),opt()?.let(Instant::parse))

    fun encode(event:CareEvent):ByteArray {
        val bytes=ByteArrayOutputStream()
        DataOutputStream(bytes).use { o ->
            o.writeByte(VERSION)
            when(event) {
                is CareEvent.Record -> {
                    o.writeByte(1);o.str(event.space);o.str(event.operation);o.str(event.edit.record)
                    o.writeInt(event.edit.expected);o.opt(event.edit.parent);o.str(event.edit.action.name)
                    o.value(event.edit.value);o.str(event.edit.reason);o.str(event.source.name);o.str(event.saved.toString())
                    o.links(event.facts.sortedWith(compareBy({it.kind.name},{it.record},{it.revision ?: ""},{it.space})))
                }
                is CareEvent.Settings -> {
                    o.writeByte(2);o.str(event.space);o.str(event.operation);o.writeLong(event.expectedGeneration);o.settings(event.value)
                }
                is CareEvent.Receipt -> {
                    o.writeByte(3);o.str(event.space);o.str(event.operation);o.writeLong(event.edit.generation);o.str(event.edit.key)
                    o.writeInt(event.edit.expected);o.str(event.edit.action.name);o.str(event.edit.at.toString())
                    o.opt(event.edit.minutes?.toString());o.str(event.from.toString());o.str(event.zone.id);o.row(event.row)
                }
            }
        }
        return bytes.toByteArray().also { careRequire(it.size<=MAX_BYTES) }
    }
    fun decode(bytes:ByteArray):CareEvent {
        require(bytes.size in 2..MAX_BYTES)
        val event=DataInputStream(ByteArrayInputStream(bytes)).use { i ->
            require(i.readUnsignedByte()==VERSION)
            val tag=i.readUnsignedByte()
            val space=i.str();val operation=i.str()
            val event=when(tag) {
                1 -> CareEvent.Record(CareEdit(space,i.str(),operation,i.readInt(),i.opt(),CareAction.valueOf(i.str()),
                    i.value(),i.str()),CareSource.valueOf(i.str()),Instant.parse(i.str()),
                    Collections.unmodifiableSet(i.links().toSet()))
                2 -> CareEvent.Settings(space,operation,i.readLong(),i.settings())
                3 -> CareEvent.Receipt(ReminderEdit(space,i.readLong(),i.str(),operation,i.readInt(),
                    ReceiptAction.valueOf(i.str()),Instant.parse(i.str()),i.opt()?.toInt()),LocalDate.parse(i.str()),
                    ZoneId.of(i.str()),i.row())
                else -> error("unknown event")
            }
            require(i.read()==-1)
            event
        }
        require(encode(event).contentEquals(bytes))
        return event
    }
}
