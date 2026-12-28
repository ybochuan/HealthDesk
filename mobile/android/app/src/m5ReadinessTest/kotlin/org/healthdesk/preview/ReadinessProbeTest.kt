package org.healthdesk.preview

import android.content.ComponentName
import android.content.pm.PackageManager
import android.os.Bundle
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.TextView
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.*
import org.junit.Test

class ReadinessProbeTest {
    private val context=InstrumentationRegistry.getInstrumentation().targetContext

    @Test fun platformPrerequisitesAreIndependentOfPermissionsAndTracking() {
        val supported=ReadinessFacts(37,20,ProbeState.PRESENT,ProbeState.PRESENT,true)
        assertTrue(supported.api36Baseline)
        assertEquals(ProbeState.PRESENT,supported.nativeStepsPrerequisites)
        assertEquals(ProbeState.ABSENT,supported.copy(sdk=33).nativeStepsPrerequisites)
        assertEquals(ProbeState.ABSENT,supported.copy(uExtension=19).nativeStepsPrerequisites)
        assertEquals(ProbeState.ABSENT,supported.copy(manager=ProbeState.ABSENT).nativeStepsPrerequisites)
        assertEquals(ProbeState.ABSENT,supported.copy(stepCounter=ProbeState.ABSENT).nativeStepsPrerequisites)
        assertEquals(ProbeState.UNKNOWN,supported.copy(uExtension=null).nativeStepsPrerequisites)
        assertEquals(ProbeState.UNKNOWN,supported.copy(stepCounter=ProbeState.UNKNOWN).nativeStepsPrerequisites)
        assertFalse(supported.copy(sdk=35).api36Baseline)
        assertFalse(supported.copy(is64Bit=false).api36Baseline)
    }

    @Test fun actualProbeIsReadinessPackageAndNoHealthOrNetworkPermissions() {
        assertEquals(READINESS_ID,context.packageName)
        val requested=context.packageManager.getPackageInfo(context.packageName,PackageManager.PackageInfoFlags.of(PackageManager.GET_PERMISSIONS.toLong())).requestedPermissions.orEmpty()
        assertTrue(requested.all { it==READINESS_ID+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION" })
        val facts=probePlatform(context)
        assertTrue(facts.api36Baseline)
        assertTrue(facts.sdk>=36)
    }

    @Test fun isolatedLauncherHasNoOrdinaryAccountActivity() {
        val launcher=context.packageManager.getLaunchIntentForPackage(context.packageName)!!.component!!
        assertEquals(READINESS_ID,launcher.packageName)
        assertEquals(ReadinessActivity::class.java.name,launcher.className)
        assertThrows(PackageManager.NameNotFoundException::class.java) {
            context.packageManager.getActivityInfo(ComponentName(context.packageName,"org.healthdesk.preview.MainActivity"),PackageManager.ComponentInfoFlags.of(0))
        }
    }

    @Test fun actualReadinessActivityShowsPublicCapabilitiesAndRunsOwnSyntheticButton() {
        ActivityScenario.launch(ReadinessActivity::class.java).use { scenario ->
            scenario.onActivity { activity ->
                fun views(root:View):List<View> = listOf(root)+
                    (if(root is ViewGroup) (0 until root.childCount).flatMap { views(root.getChildAt(it)) } else emptyList())
                val root=activity.findViewById<View>(android.R.id.content)
                val initial=views(root).filterIsInstance<TextView>().map{it.text.toString()}
                assertTrue(initial.contains(activity.getString(R.string.readiness_boundary)))
                val button=views(root).filterIsInstance<Button>().single()
                assertEquals(activity.getString(R.string.readiness_run),button.text.toString())
                assertTrue(button.performClick())
                assertTrue(views(root).filterIsInstance<TextView>().any { it.text.toString()==
                    activity.getString(R.string.readiness_result,6,6) })
                val report=probePlatform(activity)
                val status=Bundle().apply { putString("readiness_public_capabilities",
                    "api=${report.sdk}; uExtension=${report.uExtension}; manager=${report.manager}; stepCounter=${report.stepCounter}; prerequisites=${report.nativeStepsPrerequisites}; 64bit=${report.is64Bit}; syntheticChecks=6/6") }
                InstrumentationRegistry.getInstrumentation().sendStatus(2,status)
            }
        }
    }

    @Test fun deterministicSmokeUsesOnlySyntheticSourceRules() {
        val checks=syntheticReadinessChecks()
        assertEquals(6,checks.size)
        assertTrue(checks.all { it })
    }
}
