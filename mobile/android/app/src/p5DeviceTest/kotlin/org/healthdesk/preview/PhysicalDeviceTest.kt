package org.healthdesk.preview

import android.app.KeyguardManager
import android.content.Context
import android.content.ContextWrapper
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.os.Build
import android.security.keystore.KeyInfo
import android.security.keystore.KeyProperties
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import java.security.KeyStore
import java.util.UUID
import javax.crypto.SecretKey
import javax.crypto.SecretKeyFactory
import org.junit.Assert.*
import org.junit.Test

/** Independent physical acceptance. Never requests credentials or probes any other app. */
class PhysicalDeviceTest {
    private val env = InstrumentationRegistry.getInstrumentation()
    private val app = env.targetContext
    @Test fun exactIsolatedScope() {
        assertEquals("org.healthdesk.preview.p5device.m6", app.packageName)
        assertEquals(app.packageName+".test", env.context.packageName)
        assertEquals(36, app.applicationInfo.targetSdkVersion)
        assertTrue(Build.VERSION.SDK_INT >= 36)
        assertTrue(android.os.Process.is64Bit())
        assertTrue("arm64-v8a" in Build.SUPPORTED_ABIS)
        assertEquals(0, app.applicationInfo.flags and ApplicationInfo.FLAG_ALLOW_BACKUP)
        val requested=app.packageManager.getPackageInfo(app.packageName, PackageManager.PackageInfoFlags.of(
            PackageManager.GET_PERMISSIONS.toLong())).requestedPermissions.orEmpty().toSet()
        assertEquals(setOf("android.permission.USE_BIOMETRIC",
            app.packageName+".DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION"), requested)
        val secure=app.getSystemService(KeyguardManager::class.java).isDeviceSecure
        println("P5_DEVICE api=${Build.VERSION.SDK_INT}; arm64=true; deviceCredentialConfigured=$secure")
    }

    /** Run ONLY immediately after the user completed a genuine system credential prompt. */
    @Test fun actualCredentialBoundWrapperIsHardwareBacked() {
        assertEquals("org.healthdesk.preview.p5device.m6", app.packageName)
        check(InstrumentationRegistry.getArguments().getString("actualCredential")=="yes") { "Explicit foreground system credential required" }
        check(app.getSystemService(KeyguardManager::class.java).isDeviceSecure)
        val dir=File(app.noBackupFilesDir,"hardware-test-"+UUID.randomUUID()).apply { check(mkdir()) }
        val ctx=object:ContextWrapper(app) { override fun getNoBackupFilesDir()=dir }
        // No fake credentials, no weaker authorization or wrapper path. This throws if the
        // platform did not grant a currently valid actual device-credential hardware token.
        val id=MemberStore.open(ctx,Slot.A,true,{}) { it() }.use { it.spaceId }
        MemberStore.open(ctx,Slot.A,false,{ assertEquals(MemberStore.Step.BEFORE_ROOM,it) }) { fail("Unexpected publication") }.use { assertEquals(id,it.spaceId) }
        val ownKey=KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
            .getKey("hd.m1.wrap.A.$id",null) as SecretKey
        val info=SecretKeyFactory.getInstance(ownKey.algorithm,"AndroidKeyStore")
            .getKeySpec(ownKey,KeyInfo::class.java) as KeyInfo
        assertNull(ownKey.encoded)
        assertTrue(info.isUserAuthenticationRequired)
        assertEquals(30,info.userAuthenticationValidityDurationSeconds)
        assertEquals(KeyProperties.AUTH_DEVICE_CREDENTIAL,info.userAuthenticationType)
        println("P5_DEVICE keystoreSecurityLevel=${info.securityLevel}; credentialRequired=true; validitySeconds=30")
        assertTrue(info.securityLevel in setOf(KeyProperties.SECURITY_LEVEL_TRUSTED_ENVIRONMENT,KeyProperties.SECURITY_LEVEL_STRONGBOX))
    }
}
