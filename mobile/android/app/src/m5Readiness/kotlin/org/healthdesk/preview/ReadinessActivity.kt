package org.healthdesk.preview

import android.app.Activity
import android.content.Context
import android.content.pm.PackageManager
import android.health.connect.HealthConnectManager
import android.os.Build
import android.os.Bundle
import android.os.Process
import android.os.ext.SdkExtensions
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import java.time.Instant
import java.time.LocalDate
import org.healthdesk.contract.*

internal const val READINESS_ID="org.healthdesk.preview.m5readiness"
internal enum class ProbeState { PRESENT, ABSENT, UNKNOWN }
internal data class ReadinessFacts(val sdk:Int,val uExtension:Int?,val manager:ProbeState,
    val stepCounter:ProbeState,val is64Bit:Boolean) {
    val api36Baseline get()=sdk>=36 && is64Bit
    /** Capability prerequisites only, never inferred permission or actual tracking. */
    val nativeStepsPrerequisites get()=when {
        sdk<34 || (uExtension!=null && uExtension<20) || manager==ProbeState.ABSENT ||
            stepCounter==ProbeState.ABSENT -> ProbeState.ABSENT
        uExtension==null || manager==ProbeState.UNKNOWN || stepCounter==ProbeState.UNKNOWN -> ProbeState.UNKNOWN
        else -> ProbeState.PRESENT
    }
}

private fun observed(action:()->Boolean)=runCatching {
    if(action()) ProbeState.PRESENT else ProbeState.ABSENT
}.getOrDefault(ProbeState.UNKNOWN)

/** Deliberately no health record API, permission check/request, settings intent,
 * sensor reading, device identifier, or network; only public device capabilities. */
internal fun probePlatform(context:Context):ReadinessFacts {
    require(context.packageName==READINESS_ID)
    val u=runCatching { SdkExtensions.getExtensionVersion(Build.VERSION_CODES.UPSIDE_DOWN_CAKE) }.getOrNull()
    return ReadinessFacts(Build.VERSION.SDK_INT,u,
        observed { context.getSystemService(HealthConnectManager::class.java)!=null },
        observed { context.packageManager.hasSystemFeature(PackageManager.FEATURE_SENSOR_STEP_COUNTER) },
        Process.is64Bit())
}

/** Fixed in-memory inputs exercising the same lab adapter rules. Not a real
 * member, Health Connect provider, or evidence that a health permission exists. */
internal fun syntheticReadinessChecks():List<Boolean> = runCatching {
    val now=Instant.parse("2026-12-27T03:00:00Z")
    val from=now.minusSeconds(30*86400L)
    val owner=HcOwner("12345678-abcd-4321-8abc-abcdef123456",Slot.A,9)
    val device=HcDevice(36,0,HcAvailability.AVAILABLE,HcKind.entries.toSet())
    val provider=SyntheticHcProvider(device)
    HcAuthority(owner,provider,{100},{now}) { true }.use { auth ->
        val grants=HcKind.entries.associateWith { t -> auth.resolve(owner,auth.begin(owner,t),true) }
        val explicit=grants.all { (t,p)->p?.kind==t } && auth.inspect(owner).types.values.all { it==HcAccess.READY }
        val b=owner.copy(space="12345678-abcd-4321-8abc-abcdef123457",slot=Slot.B)
        val deniedProvider=SyntheticHcProvider(device)
        val caregiver=HcAuthority(b,deniedProvider,{100},{now}) { true }.use {
            it.inspect(b).types.values.all { t->t==HcAccess.FORBIDDEN } && deniedProvider.probes==0
        }
        val weight=HcWeight("fixture.scale","fixture-weight",1,"61.200","kg",3,
            now.minusSeconds(99),480,"Asia/Shanghai").prepare(from,now).issue==null
        val a=SleepMoment(now.minusSeconds(7200),480,"Asia/Shanghai")
        val z=SleepMoment(now.minusSeconds(3600),480,"Asia/Shanghai")
        val sleep=HcSleep("fixture.watch","fixture-sleep",1,a,z,listOf(SleepStage("light",a.instant,z.instant)))
            .prepare(from,now).sleep?.netAsleepMillis==3600000L
        val zone="Asia/Shanghai"
        val day=checkNotNull(DailyStepRules.window(LocalDate.parse("2026-12-25"),zone))
        val origins=listOf(StepOrigin("fixture.android",null,StepOriginKind.NATIVE_PHONE,1,zone))
        val sample=StepSample(day.date,day.start,day.end,0L,StepPresence.VALUE,"count",
            DailyStepRules.RULE,true,origins)
        val step=HcSteps(HcSteps.AGGREGATOR,day.id,1,sample)
        val knownZero=(step.prepare(from,now).steps as? DailyStepAssessment.Fact)?.count==0L
        val missing=step.copy(sample=sample.copy(value=null,presence=StepPresence.EXPLICIT_MISSING)).prepare(from,now)
        val absent=step.copy(version=null,sample=sample.copy(value=null,presence=StepPresence.NO_RECORD,
            sources=emptyList())).prepare(from,now).transientStep
        val steps=knownZero && missing.steps is DailyStepAssessment.Fact &&
            (missing.steps as DailyStepAssessment.Fact).count==null && absent
        val original=checkNotNull(grants[HcKind.STEPS])
        auth.revoke(owner,HcKind.STEPS)
        val revoke=runCatching { auth.window(owner,original,from,now) }.isFailure &&
            auth.inspect(owner).types[HcKind.STEPS]==HcAccess.REVOKED
        listOf(explicit,caregiver,weight,sleep,steps,revoke)
    }
}.getOrElse { List(6){false} }

class ReadinessActivity:Activity() {
    private fun stateText(state:ProbeState)=getString(when(state) {
        ProbeState.PRESENT -> R.string.readiness_present
        ProbeState.ABSENT -> R.string.readiness_absent
        ProbeState.UNKNOWN -> R.string.readiness_unknown
    })

    override fun onCreate(savedInstanceState:Bundle?) {
        super.onCreate(savedInstanceState)
        require(packageName==READINESS_ID)
        val facts=probePlatform(this)
        val density=resources.displayMetrics.density
        val spacing=(16*density).toInt()
        val panel=LinearLayout(this).apply {
            orientation=LinearLayout.VERTICAL
            setPadding(spacing,spacing,spacing,spacing)
        }
        fun label(text:String,size:Float):TextView=TextView(this).also {
            it.text=text;it.textSize=size
            panel.addView(it,LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT,ViewGroup.LayoutParams.WRAP_CONTENT).apply {
                bottomMargin=spacing
            })
        }
        label(getString(R.string.readiness_title),24f)
        label(getString(R.string.readiness_boundary),16f)
        label(getString(R.string.readiness_platform,facts.sdk,
            stateText(if(facts.is64Bit) ProbeState.PRESENT else ProbeState.ABSENT),stateText(facts.manager),
            facts.uExtension?.toString() ?: stateText(ProbeState.UNKNOWN),
            stateText(facts.stepCounter),stateText(facts.nativeStepsPrerequisites)),18f)
        val run=Button(this).apply {
            text=getString(R.string.readiness_run);isAllCaps=false
        }
        panel.addView(run)
        val result=label("",18f)
        run.setOnClickListener {
            val checks=syntheticReadinessChecks()
            result.text=if(checks.all { it }) getString(R.string.readiness_result,checks.count { it },checks.size)
                else getString(R.string.readiness_failed)
        }
        val scroll=ScrollView(this).apply { addView(panel) }
        setContentView(scroll)
    }
}
