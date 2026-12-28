"""Read-only M5HC composed debug APK check; no device or permissions requested."""
import hashlib,re,sys,zipfile
from pathlib import Path
apk,perm=map(Path,sys.argv[1:])
text=perm.read_text(encoding='utf-8-sig')
assert text.splitlines()[0]=='package: org.healthdesk.preview.m5hc',text
required={'android.permission.health.READ_WEIGHT','android.permission.health.READ_SLEEP','android.permission.health.READ_STEPS','android.permission.USE_BIOMETRIC','org.healthdesk.preview.m5hc.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'}
found=set(re.findall(r"uses-permission: name='([^']+)'",text))
assert found==required,found
with zipfile.ZipFile(apk) as f:dex=b''.join(f.read(n) for n in f.namelist() if n.endswith('.dex'))
for name in ('HcPlatform','HcAuthority','HcLedger','HcWeight','HcSleep','HcSteps'):
 assert ('Lorg/healthdesk/preview/'+name+';').encode() in dex,name
assert b'androidx/health/connect/client' in dex
for name in ('ReadinessActivity','ManualStore','CareController','FollowPanelState','M7NativeController','HcLabEntryKt'):
 assert ('Lorg/healthdesk/preview/'+name+';').encode() not in dex,name
for forbidden in (b'LabChannel;',b'Lorg/healthdesk/care/CareJournal;',b'Lorg/healthdesk/ble/NativeFixtureSession;',b'Lorg/healthdesk/ble/DetachedM7GattCallback;',b'Lorg/healthdesk/ble/AttemptDriver;'):
 assert forbidden not in dex,forbidden
print('PASS isolated .m5hc exact read-only permission and adapter boundary',hashlib.sha256(apk.read_bytes()).hexdigest())
