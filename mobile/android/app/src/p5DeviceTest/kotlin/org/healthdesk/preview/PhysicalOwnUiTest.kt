package org.healthdesk.preview

import android.os.Bundle
import android.os.SystemClock
import android.view.View
import android.view.ViewGroup
import android.view.WindowManager
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeProvider
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import androidx.test.core.app.ActivityScenario
import androidx.test.platform.app.InstrumentationRegistry
import org.healthdesk.contract.Hinge
import org.healthdesk.preview.design.*
import org.junit.Assert.*
import org.junit.Test

/**
 * API 34+ app-process accessibility testing. The View and its provider both
 * belong to the isolated app's Activity. No global accessibility service,
 * input-event injection, hidden API, other-window query or settings changes.
 */
class PhysicalOwnUiTest {
    private val env=InstrumentationRegistry.getInstrumentation()
    private val app=env.targetContext
    private fun own() {
        assertEquals("org.healthdesk.preview.p5device.m6",app.packageName)
    }

    private fun root(s:ActivityScenario<MainActivity>):AccessibilityNodeInfo? {
        var result:AccessibilityNodeInfo?=null
        s.onActivity { a ->
            check(a.packageName==app.packageName)
            fun provider(v:View):View? {
                if(v.accessibilityNodeProvider!=null) return v
                if(v is ViewGroup) for(i in 0 until v.childCount) provider(v.getChildAt(i))?.let { return it }
                return null
            }
            // Only the View tree inside our own Activity; request no global active window.
            val v=provider(a.findViewById(android.R.id.content)) ?: return@onActivity
            result=v.accessibilityNodeProvider.createAccessibilityNodeInfo(AccessibilityNodeProvider.HOST_VIEW_ID)
                ?.also {
                    check(it.packageName?.toString()==app.packageName)
                    it.setQueryFromAppProcessEnabled(v,true)
                }
        }
        return result
    }
    private fun nodes(s:ActivityScenario<MainActivity>,pred:(AccessibilityNodeInfo)->Boolean):AccessibilityNodeInfo? {
        val r=root(s) ?: return null
        fun search(n:AccessibilityNodeInfo,depth:Int=0):AccessibilityNodeInfo? {
            if(depth>40 || n.packageName?.toString()!=app.packageName) return null
            if(pred(n)) return n
            for(i in 0 until n.childCount) n.getChild(i)?.let { search(it,depth+1) }?.let { return it }
            return null
        }
        return search(r)
    }
    private fun text(n:AccessibilityNodeInfo,value:String,exact:Boolean=false):Boolean =
        listOfNotNull(n.text?.toString(),n.contentDescription?.toString()).any {
            if(exact) it==value else it.contains(value)
        }

    private fun waitNode(s:ActivityScenario<MainActivity>,label:String,
                         pred:(AccessibilityNodeInfo)->Boolean):AccessibilityNodeInfo {
        val until=SystemClock.elapsedRealtime()+5000
        do {
            nodes(s,pred)?.let { return it }
            SystemClock.sleep(60)
        } while(SystemClock.elapsedRealtime()<until)
        error("Own-view semantics not found: $label")
    }
    private fun withOwnScroll(s:ActivityScenario<MainActivity>,label:String,pred:(AccessibilityNodeInfo)->Boolean):AccessibilityNodeInfo {
        // Compose only publishes visible semantics. Search in both directions
        // inside the single Activity's scroll container, never global gestures.
        for(direction in listOf(AccessibilityNodeInfo.ACTION_SCROLL_FORWARD,AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD)){
            repeat(7){
                nodes(s,pred)?.let { return it }
                val scroll=nodes(s){n->n.isScrollable && n.actionList.any{it.id==direction}}
                if(scroll!=null && scroll.performAction(direction)) SystemClock.sleep(300)
                else SystemClock.sleep(80)
            }
        }
        return waitNode(s,label,pred)
    }
    private fun visible(s:ActivityScenario<MainActivity>,label:String) = withOwnScroll(s,label) { text(it,label) }
    private fun click(s:ActivityScenario<MainActivity>,label:String) {
        val match=withOwnScroll(s,label) { text(it,label,true) }
        // Android can expose a Text child while the actual Click belongs to its
        // nearest Button parent. Never substitute a sibling, arbitrary view, or
        // window; require the expected own-view label and closest own ancestor.
        var n:AccessibilityNodeInfo?=match
        repeat(5) {
            val target=n ?: error("Own-view clickable parent not found for $label")
            check(target.packageName?.toString()==app.packageName)
            if(target.isEnabled && target.actionList.any { a -> a.id==AccessibilityNodeInfo.ACTION_CLICK }){
                assertTrue("own-view click $label",target.performAction(AccessibilityNodeInfo.ACTION_CLICK))
                return
            }
            n=target.parent
        }
        error("No bounded own-view click action for $label")
    }

    @Test fun lockedCapabilityPanelViaPublicOwnView() {
        own()
        ActivityScenario.launch(MainActivity::class.java).use { s ->
            lateinit var capability:String
            lateinit var credential:String
            lateinit var binding:String
            lateinit var refresh:String
            s.onActivity { a ->
                assertTrue(a.window.attributes.flags and WindowManager.LayoutParams.FLAG_SECURE != 0)
                capability=a.getString(R.string.capabilities)
                credential=a.getString(R.string.credential)
                binding=a.getString(R.string.binding)
                refresh=a.getString(R.string.refresh)
            }
            click(s,capability)
            visible(s,credential)
            click(s,refresh)
            visible(s,binding)
            for(secure in listOf(true,false)){
                val facts=DeviceFacts(secure,0)
                assertEquals(if(secure) Support.AVAILABLE else Support.UNAVAILABLE,facts.support(Capability.CREDENTIAL))
                assertEquals(Support.UNAUTHORIZED,facts.support(Capability.BINDING))
                for(cap in listOf(Capability.HEALTH,Capability.BLUETOOTH,Capability.NETWORK,Capability.BACKUP))
                    assertEquals(Support.RESERVED,facts.support(cap))
            }
        }
    }

    @Test fun controlledSelectionAndFoldContinuityViaPublicOwnView() {
        own()
        ActivityScenario.launch(MainActivity::class.java).use { s ->
            var step by mutableIntStateOf(0)
            var selection by mutableIntStateOf(0)
            var draft by mutableStateOf("")
            var detail by mutableStateOf(false)
            var read=-1
            s.onActivity { a ->
                val width=a.windowManager.currentWindowMetrics.bounds.width()
                a.setContent {
                    val scale=if(step%2==0) 1f else 2f
                    CompositionLocalProvider(LocalDensity provides Density(LocalDensity.current.density,scale)) {
                        HdTheme(step%2!=0) {
                            val folds=if(step%2==0) emptyList() else listOf(Hinge(true,width/2,width/2))
                            AdaptiveHost(folds,false){ face,_ ->
                                Column(face.verticalScroll(rememberScrollState())) {
                                    Text("Synthetic layout $step")
                                    HdInput("Synthetic",draft,true){draft=it}
                                    HdPicker("Select",listOf("A","B","C"),selection){selection=it}
                                    HdMetric("Sample","1.00 g",detail,"Toggle",{detail=!detail}){
                                        HdChart(listOf(HdPoint("Day","1.00",.3f),null,HdPoint("Next","2.0",.6f)),"g","Missing"){read=it}
                                    }
                                }
                            }
                        }
                    }
                }
            }
            val field=waitNode(s,"Synthetic editable"){ it.isEditable && it.actionList.any{a->a.id==AccessibilityNodeInfo.ACTION_SET_TEXT} }
            assertTrue(field.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT,Bundle().apply {
                putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE,"abc")
            }))
            visible(s,"abc")
            val progress=AccessibilityNodeInfo.AccessibilityAction.ACTION_SET_PROGRESS.id
            val slider=waitNode(s,"Select progress"){text(it,"Select",true) && it.actionList.any{a->a.id==progress}}
            assertTrue(slider.performAction(progress,Bundle().apply {
                putFloat(AccessibilityNodeInfo.ACTION_ARGUMENT_PROGRESS_VALUE,1f)
            }))
            visible(s,"Select · B")
            repeat(40){
                s.onActivity { step++ }
                val expected=it+1
                withOwnScroll(s,"Synthetic layout $expected") { text(it,"Synthetic layout $expected",true) }
                visible(s,"abc")
                visible(s,"Select · B")
            }
            s.onActivity { assertEquals(1,selection);assertEquals("abc",draft);assertEquals(40,step) }
            click(s,"Toggle")
            click(s,"Day · 1.00 g")
            s.onActivity { assertEquals(0,read) }
            click(s,"Toggle")
            s.onActivity { assertFalse(detail) }
            val until=SystemClock.elapsedRealtime()+5000
            while(SystemClock.elapsedRealtime()<until && nodes(s){text(it,"Missing",true)}!=null) SystemClock.sleep(60)
            assertNull(nodes(s){text(it,"Missing",true)})
        }
    }
}
