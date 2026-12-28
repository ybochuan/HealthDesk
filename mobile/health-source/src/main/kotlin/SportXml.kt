package org.healthdesk.source

import java.time.Instant
import java.time.OffsetDateTime
import java.time.Duration
import java.time.format.DateTimeParseException
import javax.xml.XMLConstants
import javax.xml.stream.XMLInputFactory
import javax.xml.stream.XMLResolver
import javax.xml.stream.XMLStreamConstants.*
import javax.xml.stream.XMLStreamException
import javax.xml.stream.XMLStreamReader

private const val TCX = "http://www.garmin.com/xmlschemas/TrainingCenterDatabase/v2"
private const val GPX = "http://www.topografix.com/GPX/1/1"
private val timestamp = Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}([.][0-9]{1,9})?(Z|[+-][0-9]{2}:[0-9]{2})")
private val decimalText = Regex("[0-9]{1,8}([.][0-9]{1,9})?")

private fun coordinate(text: String, limit: Int) {
    require(decimalText.matches(text.removePrefix("-")))
    val value = text.toBigDecimal()
    require(value.abs() <= limit.toBigDecimal() && (limit != 180 || value < limit.toBigDecimal()))
}

/** Forward-only grammar. No system ID, schema loading, DOM or expansion of foreign elements. */
private class Cursor(private val xml: XMLStreamReader, val namespace: String) {
    private var depth = 0
    private var nodes = 0

    private var offsetId: String? = null
    val offset get() = requireNotNull(offsetId)
    val zone get() = if (offset=="Z") "UTC" else offset
    fun time(value: String): Instant {
        require(timestamp.matches(value) && !value.endsWith("-00:00"))
        val parsed = OffsetDateTime.parse(value)
        require(kotlin.math.abs(parsed.offset.totalSeconds) <= 14*3600)
        if (offsetId == null) offsetId = parsed.offset.id
        require(offsetId == parsed.offset.id)
        return parsed.toInstant()
    }

    fun next() {
        while (true) {
            when (xml.next()) {
                START_ELEMENT -> {
                    require(++nodes <= 24000 && ++depth <= 12 && xml.namespaceURI == namespace)
                    require(xml.namespaceCount <= 1 && (xml.namespaceCount == 0 || xml.getNamespaceURI(0)==namespace))
                    return
                }
                END_ELEMENT -> { depth--; return }
                END_DOCUMENT -> { require(depth==0); return }
                CHARACTERS, SPACE -> require(xml.isWhiteSpace)
                else -> throw IllegalArgumentException()
            }
        }
    }

    fun at(name: String) = xml.isStartElement && xml.localName == name

    fun open(name: String, vararg attrs: String): List<String> {
        require(at(name) && xml.attributeCount == attrs.size)
        for (i in attrs.indices) require(xml.getAttributeNamespace(i).isNullOrEmpty())
        val values = attrs.map { requireNotNull(xml.getAttributeValue(null,it)).also { v -> require(v.length in 1..96) } }
        next()
        return values
    }

    fun close(name: String) {
        require(xml.isEndElement && xml.localName == name)
        next()
    }

    fun text(name: String): String {
        require(at(name) && xml.attributeCount == 0)
        val value = StringBuilder()
        while (xml.next() == CHARACTERS) {
            require(value.length + xml.textLength <= 64)
            value.append(xml.text)
        }
        require(value.isNotEmpty())
        depth--
        close(name)
        return value.toString()
    }
}

private class Tracks {
    val segments = mutableListOf<Interval>()
    val samples = mutableListOf<Observation>()
    private var last: Instant? = null
    private var count = 0

    fun read(c: Cursor, biking: Boolean): Interval = with(c) {
        require(segments.size < 256)
        val tcx = namespace == TCX
        val track = if (tcx) "Track" else "trkseg"
        val point = if (tcx) "Trackpoint" else "trkpt"
        open(track)
        var start: Instant? = null
        while (at(point)) {
            require(++count <= 4096)
            if (tcx) open(point) else {
                val (lat,lon) = open(point,"lat","lon")
                coordinate(lat,90)
                coordinate(lon,180)
            }
            val altitude = if (!tcx && at("ele")) text("ele") else null
            val instant = time(text(if (tcx) "Time" else "time"))
            require(last?.let { it < instant } != false)
            if (start == null) start = instant
            last = instant
            fun add(field: Field, raw: String) {
                require(samples.size < 4096 && (!tcx || raw.toUByteOrNull()!=null))
                samples.add(Observation(instant,Reading(field,raw,field.unit)))
            }
            if (altitude != null) add(Field.ALTITUDE,altitude)
            if (tcx && at("Position")) {
                open("Position")
                coordinate(text("LatitudeDegrees"),90)
                coordinate(text("LongitudeDegrees"),180)
                close("Position")
            }
            if (tcx && at("HeartRateBpm")) {
                open("HeartRateBpm")
                add(Field.HEART_RATE,text("Value"))
                close("HeartRateBpm")
            }
            if (tcx && biking && at("Cadence")) add(Field.CADENCE,text("Cadence"))
            close(point)
        }
        close(track)
        val interval = Interval(requireNotNull(start),requireNotNull(last))
        require(interval.start < interval.end)
        segments.add(interval)
        interval
    }
}

private fun Cursor.tcx(): ExerciseSession {
    open("TrainingCenterDatabase")
    open("Activities")
    val sport = when (open("Activity","Sport").single()) {
        "Biking" -> Sport.CYCLING
        "Running" -> Sport.RUN
        "Other" -> Sport.UNKNOWN
        else -> throw IllegalArgumentException()
    }
    val start = time(text("Id"))
    val tracks = Tracks()
    val laps = mutableListOf<Interval>()
    val timers = mutableListOf<Duration>()
    val metres = mutableListOf<String>()
    while (at("Lap")) {
        require(laps.size < 256)
        val from = time(open("Lap","StartTime").single())
        if (laps.isEmpty()) require(start == from)
        val seconds = text("TotalTimeSeconds").also { require(decimalText.matches(it)) }.toBigDecimal()
        val raw = text("DistanceMeters")
        require(Reading(Field.DISTANCE,raw,"m",Statistic.CUMULATIVE).valid())
        metres.add(raw)
        require(text("Calories").toUShortOrNull()!=null && text("Intensity")=="Active" && text("TriggerMethod")=="Manual")
        var segment = tracks.read(this,sport==Sport.CYCLING)
        require(segment.start == from)
        var timer = segment.duration
        while (at("Track")) {
            segment = tracks.read(this,sport==Sport.CYCLING)
            timer = timer.plus(segment.duration)
        }
        require(seconds.compareTo(timer.seconds.toBigDecimal()+timer.nano.toBigDecimal().movePointLeft(9))==0)
        timers.add(timer)
        laps.add(Interval(from,segment.end))
        close("Lap")
    }
    close("Activity")
    close("Activities")
    close("TrainingCenterDatabase")
    require(laps.isNotEmpty())
    val distance = if (metres.size==1) Reading(Field.DISTANCE,metres.single(),"m",Statistic.CUMULATIVE)
        else Reading(Field.DISTANCE,metres.sumOf { it.toBigDecimal() }.toPlainString(),"m",
            Statistic.CUMULATIVE,Calculation.LOCAL)
    return ExerciseSession(sport,Interval(start,laps.last().end),zone,offset,offset,distance,
        laps=laps,segments=tracks.segments,samples=tracks.samples,lapTimers=timers,lapMetres=metres,
        timer=timers.fold(Duration.ZERO,Duration::plus))
}

private fun Cursor.gpx(): ExerciseSession {
    val (version,creator) = open("gpx","version","creator")
    require(version=="1.1" && creator.isNotBlank())
    open("trk")
    val sport = when (text("type")) {
        "cycling" -> Sport.CYCLING
        "running" -> Sport.RUN
        "walking" -> Sport.WALK
        "hiking" -> Sport.HIKE
        else -> throw IllegalArgumentException()
    }
    val tracks = Tracks()
    while (at("trkseg")) tracks.read(this,false)
    close("trk")
    close("gpx")
    require(tracks.samples.isNotEmpty())
    val span = Interval(tracks.segments.first().start,tracks.segments.last().end)
    return ExerciseSession(sport,span,zone,offset,offset,segments=tracks.segments,samples=tracks.samples)
}

internal fun decodeSportXml(bytes: ByteArray, format: SportFormat): ExerciseSession {
    require(bytes.size in 1..4_194_304)
    val factory = XMLInputFactory.newDefaultFactory().apply {
        setProperty(XMLInputFactory.SUPPORT_DTD,false)
        setProperty(XMLInputFactory.IS_SUPPORTING_EXTERNAL_ENTITIES,false)
        setProperty(XMLInputFactory.IS_REPLACING_ENTITY_REFERENCES,false)
        setProperty(XMLConstants.ACCESS_EXTERNAL_DTD,"")
        setProperty("jdk.xml.maxElementDepth",12)
        setProperty("jdk.xml.elementAttributeLimit",4)
        setProperty("jdk.xml.maxXMLNameLimit",128)
        xmlResolver = XMLResolver { _,_,_,_ -> throw XMLStreamException() }
    }
    try {
        val xml = factory.createXMLStreamReader(bytes.inputStream(),"UTF-8")
        try {
            require(xml.characterEncodingScheme?.equals("UTF-8",true) != false)
            val c = Cursor(xml,if (format==SportFormat.TCX) TCX else GPX)
            c.next()
            val session = if (format==SportFormat.TCX) c.tcx() else c.gpx()
            require(xml.eventType == END_DOCUMENT)
            return session
        } finally {
            xml.close()
        }
    } catch (_: XMLStreamException) {
        throw IllegalArgumentException()
    } catch (_: DateTimeParseException) {
        throw IllegalArgumentException()
    }
}
