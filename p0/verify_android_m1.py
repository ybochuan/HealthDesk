"""Static M1 gates. Run after assembling both APKs, never as a substitute for instrumentation."""
from pathlib import Path
import re
import struct
import subprocess
from zipfile import ZipFile
import xml.etree.ElementTree as ET
from verify_android_preview import APP, APK, ANDROID, TOOLS, check, verify
import android_errors  # noqa: F401 - import runs catalog parity check


def forbidden(source):
    return re.search(r'\b(MemberStore|MemberDatabase|KeyStore|SQLiteDatabase|SupportOpenHelperFactory|'
                     r'androidx\.room|java\.net|okhttp3|android\.health|android\.bluetooth|android\.security)\b', source)


def architecture():
    for bad in ('MemberStore.open()', 'import androidx.room.Room', 'java.net.URL("x")'):
        check(forbidden(bad), "negative boundary check")
    for path in (APP / 'src').rglob('*.kt'):
        if 'androidTest' in path.parts:
            continue
        src = path.read_text('utf8')
        if '@Composable' in src or 'feature' in path.parts or 'design' in path.parts:
            check(not forbidden(src), path.name)
        check(not re.search(r'\b(println|printStackTrace|Log\.\w+)\s*\(', src), path.name)
    for path in (ANDROID / 'contract/src/main').rglob('*.kt'):
        check(not re.search(r'\b(androidx?|org\.healthdesk\.preview)\.', path.read_text('utf8')), path.name)
    build = (ANDROID / 'build.gradle').read_text()
    check('LockMode.STRICT' in build and 'lockAllConfigurations()' in build, 'strict locks')
    check('project(' not in (ANDROID / 'contract/build.gradle').read_text(), 'contract direction')
    check('implementation project(\':contract\')' in (APP / 'build.gradle').read_text(), 'app direction')
    for module in ('app', 'contract'):
        lock = (ANDROID / module / 'gradle.lockfile').read_text()
        for config in (('debugRuntimeClasspath','debugAndroidTestRuntimeClasspath','releaseRuntimeClasspath')
                       if module == 'app' else ('compileClasspath','testRuntimeClasspath')):
            check(config in lock, config)
        if module == 'app':
            for line in lock.splitlines():
                if line.startswith(('com.goterl:', 'net.java.dev.jna:jna:5.17.0=')):
                    check('release' not in line.lower(), 'preview-only crypto adapter')
    xml = ET.parse(ANDROID / 'gradle/verification-metadata.xml')
    artifacts = xml.findall('.//{*}artifact')
    check(artifacts and all(len(a.findall('{*}sha256')) == 1 for a in artifacts), "single SHA256 pin")
    check(xml.findtext('.//{*}verify-metadata') == 'true', "verify metadata")
    check(not xml.findall('.//{*}trusted-artifacts'), 'no artifact exceptions')
    print(len(artifacts), 'artifacts pinned')


def manifest():
    name = '{http://schemas.android.com/apk/res/android}name'
    attr = '{http://schemas.android.com/apk/res/android}'
    for variant in ('debug', 'release'):
        paths = list((APP / 'build/intermediates/merged_manifests' / variant).glob('*/AndroidManifest.xml'))
        check(len(paths) == 1, 'compile both variants')
        root = ET.parse(paths[0]).getroot()
        permissions = {x.get(name) for x in root if x.tag.startswith('uses-permission')}
        check(permissions == {'android.permission.USE_BIOMETRIC',
                              'org.healthdesk.preview.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'}, variant)
        app = root.find('application')
        for key, value in [('allowBackup', 'false'), ('usesCleartextTraffic', 'false'),
                           ('fullBackupContent', '@xml/backup'), ('dataExtractionRules','@xml/extraction')]:
            check(app.get(attr + key) == value, key)
        for component in app:
            if component.get(attr+'exported') == 'true':
                check(component.get(name) == 'org.healthdesk.preview.MainActivity' or
                      (component.get(name) == 'androidx.profileinstaller.ProfileInstallReceiver' and
                       component.get(attr+'permission') == 'android.permission.DUMP'), 'exported component')
    rules = APP / 'src/main/res/xml'
    for group in [ET.parse(rules / 'backup.xml').getroot(), *ET.parse(rules / 'extraction.xml').getroot()]:
        check({item.get('domain') for item in group if item.tag == 'exclude' and item.get('path') == '.'} ==
              {'root','file','database','external','sharedpref','device_root','device_file',
               'device_database','device_sharedpref'}, group.tag)


def apk(path):
    subprocess.run([TOOLS / 'zipalign', '-c', '-P', '16', '4', path], check=True)
    with ZipFile(path) as z:
        abis = set()
        for item in z.infolist():
            if not item.filename.endswith('.so'):
                continue
            _, abi, lib = item.filename.split('/')
            buf = z.read(item)
            check(buf[:6] == b'\x7fELF\x02\x01', lib)
            check(struct.unpack_from('<H', buf, 18)[0] == {'x86_64':62,'arm64-v8a':183}[abi], lib)
            phoff, = struct.unpack_from('<Q', buf, 32)
            stride, count = struct.unpack_from('<HH', buf, 54)
            headers = [struct.unpack_from('<II6Q', buf, phoff + i * stride) for i in range(count)]
            loads = [p for p in headers if p[0] == 1]
            check(loads and all(p[-1] >= 16384 and (p[2]-p[3]) % 16384 == 0 for p in loads), lib)
            print(abi, lib, 'LOAD', min(p[-1] for p in loads))
            if lib == 'libsqlcipher.so':
                abis.add(abi)
        if path == APK:
            check(abis == {'arm64-v8a','x86_64'}, "SQLCipher coverage")


if __name__ == '__main__':
    architecture()
    manifest()
    verify()
    apk(APK)
    apk(APP / 'build/outputs/apk/androidTest/debug/app-debug-androidTest.apk')
