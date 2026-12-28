package org.healthdesk.preview
import org.junit.Test
import org.junit.Assert.*

class H8FixtureIdentityPureTest {
    private fun matches(page:Long=4096L,model:String="sdk_gphone64_x86_64",
        name:String="HDH8Current4K\n",sdk:Int=36,hardware:String="ranchu",abi:String="x86_64",
        pkg:String="org.healthdesk.preview.m5hc") =
        h8FixtureMatches(sdk,hardware,abi,model,page,name.toByteArray(Charsets.UTF_8),pkg)

    @Test fun exactOfficialPageAndNamePairs() {
        assertTrue(matches())
        assertTrue(matches(16384L,"sdk_gphone16k_x86_64","HDH8Current16K\n"))
    }
    @Test fun refuseSwappedPageAndModelEvenWithExpectedName() {
        assertFalse(matches(16384L))
        assertFalse(matches(model="sdk_gphone16k_x86_64"))
        assertFalse(matches(8192L))
        assertFalse(matches(16384L,"sdk_gphone64_x86_64","HDH8Current16K\n"))
    }
    @Test fun refusePriorFixturesAndNonExactPropertyBytes() {
        for(name in listOf("HD05eFinal4K\n","HDM5Current4K\n","HDH8Current4K","HDH8Current4K\r\n",
            " HDH8Current4K\n","HDH8Current4K\n\n","HDH8Current16K\n","", "HDH8Current4K\u0000\n"))
            assertFalse(matches(name=name))
    }
    @Test fun refusePhysicalAndWrongPackagesAndApi() {
        assertFalse(matches(sdk=35));assertFalse(matches(hardware="real-device"))
        assertFalse(matches(abi="arm64-v8a"));assertFalse(matches(pkg="org.healthdesk.preview"))
        assertFalse(matches(pkg="org.healthdesk.preview.m5hc.test"))
    }
}
