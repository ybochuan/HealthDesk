package org.healthdesk.source

import java.time.Instant
import java.time.LocalDateTime
import java.time.ZoneOffset
import java.time.format.DateTimeParseException
import javax.xml.XMLConstants
import javax.xml.stream.XMLInputFactory
import javax.xml.stream.XMLResolver
import javax.xml.stream.XMLStreamConstants.*
import javax.xml.stream.XMLStreamException
import javax.xml.stream.XMLStreamReader

private const val TCX = "http://www.garmin.com/xmlschemas/TrainingCenterDatabase/v2"
private const val GPX = "http://www.topografix.com/GPX/1/1"
private val utc = Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}([.][0-9]{1,9})?Z")
private val decimalText = Regex("[0-9]{1,8}([.][0-9]{1,9})?")

private fun time(text: String): Instant {
    require(utc.matches(text))
    return LocalDateTime.parse(text.dropLast(1)).toInstant(ZoneOffset.UTC)
}

private fun coordinate(text: String, limit: Int) {
    require(decimalText.matches(text.removePrefix("-")))
    val value = text.toBigDecimal()
    require(value.abs() <= limit.toBigDecimal() && (limit != 180 || value < limit.toBigDecimal()))
}

/** Forward-only grammar. No system ID, schema loading, DOM or expansion of foreign elements. */
private class Cursor(private val xml: XMLStreamReader, val namespace: String) {
    private var depth = 0
    private var nodes = 0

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

private fun Cursor.tcx(): ExerciseSession {
    open("TrainingCenterDatabase")
    open("Activities")
    require(open("Activity","Sport").single()=="Biking")
    val start = time(text("Id"))
    require(time(open("Lap","StartTime").single())==start)
    val seconds = text("TotalTimeSeconds").also { require(decimalText.matches(it)) }.toBigDecimal()
    val distance = Reading(Field.DISTANCE,text("DistanceMeters"),"m",Statistic.CUMULATIVE)
    require(text("Calories").toUShortOrNull()!=null && text("Intensity")=="Active" && text("TriggerMethod")=="Manual")
    open("Track")
    val samples = mutableListOf<Observation>()
    var previous: Instant? = null
    var count = 0
    while (at("Trackpoint")) {
        require(++count <= 4096)
        open("Trackpoint")
        val instant = time(text("Time"))
        require(previous?.let { it < instant } ?: (instant == start))
        previous = instant
        if (at("Position")) {
            open("Position")
            coordinate(text("LatitudeDegrees"),90)
            coordinate(text("LongitudeDegrees"),180)
            close("Position")
        }
        fun add(field: Field, value: String) {
            require(samples.size < 4096 && value.toUByteOrNull()!=null)
            samples.add(Observation(instant,Reading(field,value,field.unit)))
        }
        if (at("HeartRateBpm")) {
            open("HeartRateBpm")
            add(Field.HEART_RATE,text("Value"))
            close("HeartRateBpm")
        }
        if (at("Cadence")) add(Field.CADENCE,text("Cadence"))
        close("Trackpoint")
    }
    close("Track")
    close("Lap")
    close("Activity")
    close("Activities")
    close("TrainingCenterDatabase")
    val span = Interval(start,requireNotNull(previous))
    require(count >= 2 && seconds.movePointRight(9).compareTo(
        span.duration.seconds.toBigDecimal().movePointRight(9) + span.duration.nano.toBigDecimal()) == 0)
    return ExerciseSession(Sport.CYCLING,span,"UTC","Z","Z",distance,laps=listOf(span),samples=samples)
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
    open("trkseg")
    val samples = mutableListOf<Observation>()
    var start: Instant? = null
    var previous: Instant? = null
    var count = 0
    while (at("trkpt")) {
        require(++count <= 4096)
        val (lat,lon) = open("trkpt","lat","lon")
        coordinate(lat,90)
        coordinate(lon,180)
        val altitude = if (at("ele")) text("ele") else null
        val instant = time(text("time"))
        if (start == null) start = instant
        require(previous?.let { it < instant } != false)
        previous = instant
        if (altitude != null) samples.add(Observation(instant,Reading(Field.ALTITUDE,altitude,"m")))
        close("trkpt")
    }
    close("trkseg")
    close("trk")
    close("gpx")
    require(count >= 2 && samples.isNotEmpty())
    return ExerciseSession(sport,Interval(requireNotNull(start),requireNotNull(previous)),"UTC","Z","Z",samples=samples)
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
