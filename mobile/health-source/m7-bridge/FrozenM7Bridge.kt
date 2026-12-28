package org.healthdesk.source

import org.healthdesk.ble.Profile
import org.healthdesk.ble.SigDecoder
import org.healthdesk.ble.Measurement as Wire
import org.healthdesk.ble.SyntheticPeripheral
import org.healthdesk.ble.SyntheticBle
import org.healthdesk.ble.Signals
import org.healthdesk.ble.Delivery
import org.healthdesk.contract.*
import java.io.File
import java.time.Instant
import java.time.format.DateTimeFormatter
import java.time.LocalDateTime

// Fixture orchestration only: the golden rows contain explicit external synthetic
// evidence. A wire callback cannot manufacture any of those authority/identity fields.
private fun rows(path:String):Map<String,Map<String,String>> {
    val lines=File(path).readLines(); val header=lines.first().split('\t')
    return lines.drop(1).filter{it.isNotEmpty()}.map { header.zip(it.split('\t')).toMap() }
        .associateBy { it.getValue("case") }
}
private fun bytes(vararg x:Int)=x.map { it.toByte() }.toByteArray()

fun main(args:Array<String>) {
    require(args.size==3)
    val a=rows(args[0]);val b=rows(args[1]);val p1=rows(args[2])
    var passes=0
    fun test(name:String, f:()->Unit){ f();passes++;println("PASS "+name) }

    val kgBytes=bytes(8,0xe0,0x2e,220,0,0xa4,6)
    val weight=SigDecoder.decode(Profile.WEIGHT,kgBytes) as Wire.Weight
    test("WSS weight unit and optional BMI/height are not body-fat") {
        check(weight.value.toPlainString()=="60.000" && weight.unit=="kg")
        check(weight.bmi?.toPlainString()=="22.0" && weight.height?.toPlainString()=="1.700")
        val p=testPermit("scale",Metric.BODY_FAT_PERCENT,transport=Transport.BLE)
        val notBodyFat=Point(weight.bmi!!.toPlainString(),"%",bindFrom,"Asia/Shanghai","+08:00")
        check(p.normalize(testChange(body=notBodyFat))==null)
        // There is no BCS or PLX decoder; only the four frozen M7 profiles.
        check(Profile.entries.map{it.service}.toSet()==setOf(0x181d,0x1810,0x180d,0x1809))
    }
    test("WSS actual fixture review is not a durable source record") {
        val scope=ReadScope(SpaceLease("member-A","A",1,Mode.SELF),Capture.SYSTEM,"fixture-peer")
        val peer=SyntheticPeripheral(Profile.WEIGHT,scope)
        val reviewOwner=SyntheticBle(peer,Signals(scope,"member-A",ble=true,enabled=true,scan=true,
            connect=true,foreground=true,adapterEnabled=true)){ 1L }
        val t=checkNotNull(reviewOwner.discoverByUser(scope))
        check(reviewOwner.selectByUser(t,peer)&&reviewOwner.pairByUser(t)&&reviewOwner.systemBond(t,peer,true))
        check(reviewOwner.bindSelfByUser(t,scope)&&reviewOwner.authorizeOnceByUser(t))
        check(reviewOwner.services(t,peer,true,peer.profile.service,peer.profile.characteristic,false))
        val received=Instant.parse("2026-12-27T12:00:00Z")
        check(reviewOwner.receive(t,peer,peer.profile.characteristic,1,kgBytes,received)==Delivery.REVIEW)
        val review=checkNotNull(reviewOwner.preview(t))
        check(review.sequence==1L && review.measurement.localTime==null && review.receivedAt==received)
        check(reviewOwner.receive(t,peer,peer.profile.characteristic,1,kgBytes,received)==Delivery.REPLAY)
        val p=p1.getValue("weight-zone") + mapOf("source" to "candidate.ble","raw" to weight.value.toPlainString(),
            "unit" to weight.unit,"id" to "-","client" to "-","rev" to "-","start" to "-","offset" to "-","zone" to "-")
        check(exchange.evaluate(p,null,exchange.fixtureGrant("allow")).local=="DENIED")
        // No relabel to candidate.hc or android.manual.weight; no sequence/id fallback.
        reviewOwner.revoke(t);check(reviewOwner.preview(t)==null && reviewOwner.rawCopy(t)==null)
    }
    test("weight known kg can normalize; lb stays unsupported without bilateral policy") {
        val p=testPermit("scale",Metric.WEIGHT,transport=Transport.BLE)
        fun project(w:Wire.Weight)=p.normalize(testChange(body=Point(w.value.toPlainString(),w.unit,
            bindFrom,"Asia/Shanghai","+08:00")))
        // The test helper deliberately supplies complete synthetic ID/time, which M7 doesn't.
        val kg=checkNotNull(project(weight))
        check((kg.value as Scalar).amount.toPlainString()=="60.000")
        val lb=SigDecoder.decode(Profile.WEIGHT,bytes(1,0x39,0x30)) as Wire.Weight
        check(lb.value.toPlainString()=="123.45"&&lb.unit=="lb"&&project(lb)==null)
    }
    val hr=SigDecoder.decode(Profile.HEART,bytes(0x1e,72,0,0,0x20,3,0x3e,3)) as Wire.Heart
    test("HRS shared subset: 8/16-bit values and zeros agree") {
        for (frame in listOf(bytes(0,72),bytes(1,4,1))) {
            val raw=SigDecoder.decode(Profile.HEART,frame) as Wire.Heart
            check(SportDevice.HRS.measurement(frame)!!.values.single().raw==raw.bpm.toString())
        }
        for (frame in listOf(bytes(0,0),bytes(1,0,0))) {
            check(SigDecoder.decode(Profile.HEART,frame)==null)
            check(SportDevice.HRS.measurement(frame)==null)
        }
        check(SportDevice.HRS.measurement(bytes(0x1e,72,0,0,0x20,3,0x3e,3))==null)
    }
    test("HRS auxiliaries retained only as raw evidence; receipt clock stays labelled") {
        check(hr.localTime==null&&hr.contact==true&&hr.energyRaw==0&&hr.rrTicks1024==listOf(800,830))
        val row=b.getValue("hrs-point") + mapOf("raw" to hr.bpm.toString(),"rr" to hr.rrTicks1024.joinToString(","),
            "energy" to hr.energyRaw.toString(),"contact" to hr.contact.toString())
        // Positive is a separately evidenced fixture, not produced by a real HRS callback.
        check(p2b.checkRow(row)=="ACCEPT|PULSE_POINT|true|false|false")
        check(p2b.checkRow(row+("basis" to "source_clock")).startsWith("REVIEW|"))
        check(p2b.checkRow(row+("id" to "-")).startsWith("REVIEW|"))
        check(p2b.checkRow(row+("client" to "-")+("rev" to "-")).startsWith("REVIEW|"))
        check(p2b.checkRow(row+("source_proof" to "false")).startsWith("REVIEW|"))
        check(p2b.checkRow(row+("contact" to "false")).startsWith("REVIEW|"))
        check(p2b.checkRow(row+("raw" to "0")).startsWith("REVIEW|"))
        check(p2b.checkRow(row+("grant" to "revoked"))=="DENIED|REDACTED|false|false|false")
    }
    test("BLS pressure components remain one group, not independent pulse") {
        val bp=SigDecoder.decode(Profile.PRESSURE,bytes(0x14,120,0,80,0,0xa5,0xf3,70,0,0,0)) as Wire.Pressure
        check(bp.systolic.toPlainString()=="120"&&bp.diastolic.toPlainString()=="80"&&bp.mean?.toPlainString()=="93.3")
        check(bp.pulse?.toPlainString()=="70"&&bp.status==0&&bp.localTime==null)
        val r=a.getValue("bp-mean-aux")+mapOf("first" to bp.systolic.toPlainString(),"second" to bp.diastolic.toPlainString(),
            "mean" to bp.mean!!.toPlainString(),"aux" to bp.pulse!!.toPlainString(),"first_unit" to bp.unit,
            "second_unit" to bp.unit,"mean_unit" to bp.unit,"site" to "unknown")
        fun decide(row:Map<String,String>)=p2.evaluate(p2.parseFixture(row),p2.fixtureGrant("allow"))
        check(decide(r).result().startsWith("ACCEPT|mm[Hg]|")&&decide(r).result().endsWith("|false|false"))
        check(decide(r+("group_proof" to "false")).code=="REVIEW")
        check(decide(r+("source_proof" to "false")).code=="REVIEW")
        check(decide(r+("start" to "-")).code=="DENIED")
        check(decide(r+("kind" to "pulse")).code=="DENIED")
    }
    test("HTS Fahrenheit and device-local clock retained without guessed offset") {
        val temp=SigDecoder.decode(Profile.TEMPERATURE,bytes(7,0x0c,0x7f,1,0xfd,0xea,7,12,1,16,0,0,2)) as Wire.Temperature
        check(temp.unit=="°F"&&temp.value.toPlainString()=="98.060"&&temp.site==2)
        check(temp.localTime==LocalDateTime.of(2026,12,1,16,0))
        val r=b.getValue("temp-f")+mapOf("raw" to temp.value.toPlainString(),"unit" to temp.unit,
            "device_local" to temp.localTime!!.format(DateTimeFormatter.ISO_LOCAL_DATE_TIME),"site" to temp.site.toString())
        check(p2b.checkRow(r)=="ACCEPT|TEMP_POINT|true|false|false")
        check(p2b.checkRow(r+("offset" to "-")+("zone" to "-")).startsWith("REVIEW|"))
        check(p2b.checkRow(r+("start" to "-"))=="DENIED|REDACTED|false|false|false")
        check(p2b.checkRow(r+("offset" to "0")+("zone" to "UTC")).startsWith("REVIEW|"))
    }
    test("cycling power remains an exercise field; zero is not missing") {
        val zero=SportDevice.CYCLING_POWER.measurement(bytes(0,0,0,0))!!.values.single()
        val power=SportDevice.CYCLING_POWER.measurement(bytes(0,0,44,1))!!.values.single()
        check(zero.raw=="0"&&power.raw=="300"&&zero.field==Field.POWER&&power.unit=="W")
        check(SportDevice.CYCLING_POWER.measurement(bytes(0,0,255,255))==null)
        check(SportDevice.CYCLING_POWER.read()==Fault.UNAVAILABLE)
    }
    println("Frozen M7-source-exchange contract checks $passes/$passes; no BLE/SDK/platform IO")
}
