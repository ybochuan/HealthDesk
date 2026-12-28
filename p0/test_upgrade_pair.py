import hashlib, itertools, json, pathlib, struct, subprocess, tempfile, unittest, warnings, zipfile
import verify_upgrade_pair as v

HERE=pathlib.Path(__file__).resolve().parents[1]/'docs/quality'

# Synthetic metadata controls, never substitute these for cryptographic APK inspection.
def artifact(ver, pkg='org.healthdesk.preview'):
    return {'package':pkg,'version_code':ver,'version_name':f'0.{ver}-synthetic',
            'sha256':str(ver)*64,'signer_sha256':'a'*64,'source_commit':str(ver)*40,
            'source_tree':str(ver+1)*40,'min_sdk':36,'target_sdk':36,
            'permissions':['android.permission.USE_BIOMETRIC',
                           pkg+'.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'],
            'abis':['arm64-v8a','x86_64']}

def badging(code=3):
    return ("package: name='org.healthdesk.preview' versionCode='%d' versionName='0.3-m2' platformBuildVersionName='16'\n" % code +
        "sdkVersion:'36'\ntargetSdkVersion:'36'\nuses-permission: name='android.permission.USE_BIOMETRIC'\n"
        "uses-permission: name='org.healthdesk.preview.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION'\n"
        "application-debuggable\nnative-code: 'arm64-v8a' 'x86_64'\n")

SIGN = ("Verifies\nVerified using v1 scheme (JAR signing): false\n"
        "Verified using v2 scheme (APK Signature Scheme v2): true\n"
        "Verified using v3 scheme (APK Signature Scheme v3): true\n"
        "Number of signers: 1\nSigner #1 certificate DN: CN=Dummy\n"
        "Signer #1 certificate SHA-256 digest: " + "a"*64+"\n")
MAN = """N: android=http://schemas.android.com/apk/res/android
  E: manifest (line=2)
    A: package="org.healthdesk.preview" (Raw: "org.healthdesk.preview")
    E: application (line=4)
      A: android:allowBackup(0x01010280)=(type 0x12)0x0
      A: android:usesCleartextTraffic(0x010104ec)=(type 0x12)0x0
      A: android:debuggable(0x0101000f)=(type 0x12)0xffffffff
      A: android:fullBackupContent(0x010104eb)=@0x7f0d0000
      A: android:dataExtractionRules(0x0101063e)=@0x7f0d0001
      E: activity (line=10)
        A: android:exported(0x01010010)=(type 0x12)0xffffffff
"""
RESOURCE = """      spec resource 0x7f0d0000 org.healthdesk.preview:xml/backup: flags=0x00000000
      config (default):
        resource 0x7f0d0000 org.healthdesk.preview:xml/backup: t=0x03 d=0x00000024 (s=0x0008 r=0x00)
          (string8) "res/xml/backup.xml"
        resource 0x7f0d0001 org.healthdesk.preview:xml/extraction: t=0x03 d=0x00000025 (s=0x0008 r=0x00)
          (string8) "res/xml/extraction.xml"
"""
def rules(root):
    domains=['root','file','database','sharedpref','external','device_root','device_file','device_database','device_sharedpref']
    def exclusions(n):
        return ''.join(' '*n+'E: exclude (line=1)\n'+' '*(n+2)+'A: domain="'+d+'" (Raw: "'+d+'")\n'+' '*(n+2)+'A: path="." (Raw: ".")\n' for d in domains)
    if root=='full-backup-content':
        return 'E: full-backup-content (line=1)\n'+exclusions(2)
    return 'E: data-extraction-rules (line=1)\n  E: cloud-backup (line=2)\n'+exclusions(4)+'  E: device-transfer (line=4)\n'+exclusions(4)

class PairTests(unittest.TestCase):
    def test_synthetic_valid_pair(self):
        self.assertEqual(v.identity_errors(artifact(3),artifact(4)),[])
    def test_version_equal_rejected(self):
        n=artifact(4);n['version_code']=3
        self.assertIn('VERSION_NOT_INCREASING',v.identity_errors(artifact(3),n))
    def test_downgrade_rejected(self):
        n=artifact(4);n['version_code']=2
        self.assertIn('VERSION_NOT_INCREASING',v.identity_errors(artifact(3),n))
    def test_wrong_package_rejected(self):
        self.assertIn('PACKAGE_MISMATCH',v.identity_errors(artifact(3),artifact(4,'org.healthdesk.preview.m5hc')))
    def test_wrong_signer_unknown_lineage_rejected(self):
        n=artifact(4);n['signer_sha256']='b'*64;n['lineage']='unverified'
        self.assertIn('SIGNER_MISMATCH_ROTATION_UNSUPPORTED',v.identity_errors(artifact(3),n))
    def test_same_apk_rejected(self):
        n=artifact(4);n['sha256']=artifact(3)['sha256']
        self.assertIn('APK_BYTES_IDENTICAL',v.identity_errors(artifact(3),n))
    def test_same_source_rejected(self):
        n=artifact(4);n['source_commit']=artifact(3)['source_commit']
        self.assertIn('SOURCE_NOT_DISTINCT',v.identity_errors(artifact(3),n))
    def test_permissions_changed_rejected(self):
        n=artifact(4);n['permissions']+=['android.permission.INTERNET']
        self.assertIn('PERMISSIONS_CHANGED',v.identity_errors(artifact(3),n))
    def test_sdk_or_abi_changed_rejected(self):
        n=artifact(4);n['target_sdk']=35;n['abis']=['x86_64']
        errs=v.identity_errors(artifact(3),n)
        self.assertIn('SDK_NOT_API36',errs);self.assertIn('ABI_MISMATCH',errs)
    def test_real_historical_matrix_all_ordered_pairs_negative(self):
        raw=(HERE/'p5-m8-preflight-apk-evidence-20261228.json').read_bytes()
        self.assertEqual(hashlib.sha256(raw).hexdigest(),
                         'd1003f3026eef6edb292def7ded9aa7ce1123f91d212e6ed928941cd2464530e')
        records=json.loads(raw)['results']
        self.assertEqual(len([r for r in records if r['status']=='MISSING']),1)
        rows=[]
        for r in records:
            if r['status']=='MISSING':continue
            self.assertTrue(r['expected_sha_match'] and r['sha_preserved'])
            b=v.parse_package(r['package'])
            rows.append({'package':b[0],'version_code':b[1],'signer_sha256':r['signer_sha256']})
        self.assertEqual(len(rows),9)
        self.assertEqual(sum(not v.basic_identity_errors(a,b) for a,b in itertools.permutations(rows,2)),0)
        self.assertEqual(sum('PACKAGE_MISMATCH' in v.basic_identity_errors(a,b) for a,b in itertools.permutations(rows,2)),60)
        self.assertEqual(sum('VERSION_NOT_INCREASING' in v.basic_identity_errors(a,b) for a,b in itertools.permutations(rows,2)),72)

class ParseTests(unittest.TestCase):
    def test_badging_exact(self):
        a=v.parse_badging(badging())
        self.assertEqual(a['version_code'],3);self.assertEqual(a['min_sdk'],36)
        self.assertEqual(a['target_sdk'],36)
        self.assertEqual(a['abis'],['arm64-v8a','x86_64'])
    def test_badging_reject_duplicate_version_and_missing_sdk(self):
        for txt in [badging().replace("versionCode='3'","versionCode='3' versionCode='4'"),badging().replace("sdkVersion:'36'\n","")]:
            with self.subTest(txt=txt), self.assertRaises(v.Reject):v.parse_badging(txt)
    def test_signer(self):
        self.assertEqual(v.parse_signer(SIGN),'a'*64)
    def test_signer_missing_multiple_weak(self):
        for txt in [SIGN.replace("Number of signers: 1","Number of signers: 2"),SIGN.replace("true","false"),SIGN.replace("Verifies\n",""),SIGN+'Signer #2 certificate SHA-256 digest: '+'b'*64+'\n']:
            with self.subTest(txt=txt), self.assertRaises(v.Reject):v.parse_signer(txt)
    def test_manifest_exact(self):
        ids=v.parse_manifest(MAN)
        self.assertEqual(ids,('0x7f0d0000','0x7f0d0001'))
    def test_manifest_reject_on_backup_cleartext_or_agent(self):
        for txt in [MAN.replace('allowBackup(0x01010280)=(type 0x12)0x0','allowBackup(0x01010280)=(type 0x12)0xffffffff'),MAN.replace('usesCleartextTraffic(0x010104ec)=(type 0x12)0x0','usesCleartextTraffic(0x010104ec)=(type 0x12)0xffffffff'),MAN.replace('      E: activity','      A: android:backupAgent(0x0101027f)="Foo"\n      E: activity'),MAN.replace('    E: application','    A: split="base"\n    E: application')]:
            with self.subTest(txt=txt), self.assertRaises(v.Reject):v.parse_manifest(txt)
    def test_resource_exact(self):
        self.assertEqual(v.resource_paths(RESOURCE,'0x7f0d0000'),['res/xml/backup.xml'])
    def test_resource_alternate_must_be_examined(self):
        r=RESOURCE+'      config v36:\n        resource 0x7f0d0000 org.healthdesk.preview:xml/backup: t=0x03 d=0x00000026 (s=0x0008 r=0x00)\n          (string16) "res/xml-v36/backup.xml"\n'
        self.assertEqual(v.resource_paths(r,'0x7f0d0000'),['res/xml-v36/backup.xml','res/xml/backup.xml'])
    def test_resource_unresolved_ref_rejected(self):
        with self.assertRaises(v.Reject):v.resource_paths(RESOURCE.replace('(string8) "res/xml/backup.xml"','(reference) 0x7f0d0009'),'0x7f0d0000')
    def test_all_domains(self):
        for root in ['full-backup-content','data-extraction-rules']:
            v.verify_backup_rules(rules(root),root)
    def test_backup_rules_fail_when_transfer_missing_or_include_or_domain_missing(self):
        s=rules('data-extraction-rules')
        for txt in [s.split('  E: device-transfer')[0],s.replace('E: exclude (line=1)','E: include (line=1)',1),s.replace('A: domain="root" (Raw: "root")','A: domain="other" (Raw: "other")',1)]:
            with self.subTest(txt=txt),self.assertRaises(v.Reject):v.verify_backup_rules(txt,'data-extraction-rules')
    def test_freeze_digest_mismatch_or_duplicate_json_keys(self):
        with tempfile.TemporaryDirectory() as td:
            p=pathlib.Path(td)/'freeze.json';p.write_text('{"schema":1,"schema":2}')
            with self.assertRaises(v.Reject):v.read_pinned_json(p,'0'*64)
            with self.assertRaises(v.Reject):v.read_pinned_json(p,hashlib.sha256(p.read_bytes()).hexdigest())
    def test_zip_missing_or_duplicate_manifest(self):
        with tempfile.TemporaryDirectory() as td:
            p=pathlib.Path(td)/'not.apk'
            with zipfile.ZipFile(p,'w') as z:z.writestr('foo','bar')
            with self.assertRaises(v.Reject):v.inspect_zip(p)


class FreezeAndNativeTests(unittest.TestCase):
    def freeze_record(self,code):
        a=artifact(code)
        return {'package':a['package'],'version_code':code,'version_name':a['version_name'],
                'apk_sha256':a['sha256'],'signer_sha256':a['signer_sha256'],
                'source_commit':a['source_commit'],'source_tree':a['source_tree'],
                'build_receipt_sha256':'c'*64}
    def test_freeze_missing_or_unknown_fields(self):
        with tempfile.TemporaryDirectory() as td:
            p=pathlib.Path(td)/'freeze.json'
            a=self.freeze_record(3);b=self.freeze_record(4)
            f={'schema':'hd-m8-08a-pair-v1','scope':'synthetic-debug-only','track':'ordinary','old':a,'new':b}
            def check():
                p.write_text(json.dumps(f))
                return v.load_freeze(p,hashlib.sha256(p.read_bytes()).hexdigest())
            self.assertEqual(check(),f)
            b['lineage']='unverified'
            with self.assertRaises(v.Reject):check()
            del b['lineage'];del b['source_tree']
            with self.assertRaises(v.Reject):check()
    def test_freeze_wrong_track_and_noninteger_code(self):
        with tempfile.TemporaryDirectory() as td:
            p=pathlib.Path(td)/'freeze.json'
            f={'schema':'hd-m8-08a-pair-v1','scope':'synthetic-debug-only','track':'m5Hc',
               'old':self.freeze_record(3),'new':self.freeze_record(4)}
            def check():
                p.write_text(json.dumps(f))
                return v.load_freeze(p,hashlib.sha256(p.read_bytes()).hexdigest())
            with self.assertRaises(v.Reject):check()
            f['track']='ordinary';f['new']['version_code']=True
            with self.assertRaises(v.Reject):check()
    def test_frozen_source_receipt_and_log(self):
        # Local dummy Git source only; no Gradle invocation or APK construction.
        with tempfile.TemporaryDirectory() as td:
            root=pathlib.Path(td)
            source=root/'source';source.mkdir()
            def git(*args):
                return subprocess.check_output(['git','-C',str(source),*args],text=True).strip()
            git('init','-q');git('config','user.name','Synthetic');git('config','user.email','synthetic@example.invalid')
            p=source/'mobile/android/app/build.gradle';p.parent.mkdir(parents=True)
            p.write_text("applicationId 'org.healthdesk.preview'\nversionCode 3\nversionName '0.3-synthetic'\nminSdk 36\ntargetSdk 36\ncompileSdk 36\n")
            git('add','.');git('commit','-qm','synthetic source freeze')
            a=self.freeze_record(3);a.update(source_commit=git('rev-parse','HEAD'),source_tree=git('rev-parse','HEAD^{tree}'))
            log=root/'build.log';log.write_text('BUILD SUCCESSFUL in 1s\n')
            r={k:value for k,value in a.items() if k!='build_receipt_sha256'}
            r.update(schema='hd-m8-debug-build-v1',track='ordinary',build_log_sha256=hashlib.sha256(log.read_bytes()).hexdigest(),
                     argv=['gradle','--offline','--dependency-verification','strict',':app:assembleDebug'],exit_code=0)
            rp=root/'receipt.json'
            def pin():
                rp.write_text(json.dumps(r));a['build_receipt_sha256']=hashlib.sha256(rp.read_bytes()).hexdigest()
            def check():v.validate_source_and_receipt(source,rp,log,a,'ordinary')
            pin();check()
            r['argv']+=['-Pm5Hc=true'];pin()
            with self.assertRaises(v.Reject):check()
            r['argv'].pop();r['argv']+=['-Pkotlin.compiler.execution.strategy=in-process'];pin();check()
            r['argv']+=['--dependency-verification','lenient'];pin()
            with self.assertRaises(v.Reject):check()
            r['argv']=r['argv'][:-2];pin();log.write_text('BUILD FAILED\n')
            with self.assertRaises(v.Reject):check()
            log.write_text('BUILD SUCCESSFUL in 1s\n');(source/'dirty.txt').write_text('dirty')
            with self.assertRaises(v.Reject):check()
            (source/'dirty.txt').unlink()
            git('update-index','--assume-unchanged','mobile/android/app/build.gradle')
            with self.assertRaises(v.Reject):check()
    def elf(self,abi,align=16384):
        # Minimal synthetic ELF header + PT_LOAD, not executable native code.
        data=bytearray(120);data[:6]=b'\x7fELF\x02\x01'
        struct.pack_into('<H',data,18,183 if abi=='arm64-v8a' else 62)
        struct.pack_into('<Q',data,32,64);struct.pack_into('<HH',data,54,56,1)
        struct.pack_into('<IIQQQQQQ',data,64,1,0,0,0,0,120,120,align)
        return bytes(data)
    def test_elf_strict_page_and_machine(self):
        for abi in v.ABIS:v.elf16(self.elf(abi),abi)
        with self.assertRaises(v.Reject):v.elf16(self.elf('x86_64',4096),'x86_64')
        with self.assertRaises(v.Reject):v.elf16(self.elf('x86_64'),'arm64-v8a')
    def test_native_zip_invariants(self):
        # This is an un-installable ZIP of fake strings/headers, never an APK.
        with tempfile.TemporaryDirectory() as td:
            file=pathlib.Path(td)/'synthetic.zip'
            def make(bad_alignment=False):
                with zipfile.ZipFile(file,'w') as z:
                    for name in ('AndroidManifest.xml','resources.arsc','classes.dex'): z.writestr(name,'not an apk')
                    for abi in v.ABIS:
                        for lib in sorted(v.LIBS):
                            name='lib/'+abi+'/'+lib
                            info=zipfile.ZipInfo(name)
                            pad=(-((z.fp.tell()+30+len(name))))%16384
                            if 0<pad<4:pad+=16384
                            if pad and not bad_alignment:info.extra=struct.pack('<HH',0xcaff,pad-4)+b'\0'*(pad-4)
                            z.writestr(info,self.elf(abi))
            make()
            self.assertEqual(len(v.inspect_zip(file)),9)
            make(bad_alignment=True)
            with self.assertRaises(v.Reject):v.inspect_zip(file)
    def test_actual_digest_rejected_prior_to_inspection(self):
        with tempfile.TemporaryDirectory() as td:
            file=pathlib.Path(td)/'synthetic.zip';file.write_bytes(b'wrong bytes')
            with self.assertRaisesRegex(v.Reject,'ACTUAL_APK_DIGEST_MISMATCH'):
                v.inspect_apk(file,self.freeze_record(3),'ordinary',None,None)
    def test_overridden_resource_in_second_config(self):
        r=RESOURCE+'      config v36:\n        resource 0x7f0d0000 org.healthdesk.preview:xml/backup: t=0x01 d=0x7f0d0009 (s=0x0008 r=0x00)\n          (reference) 0x7f0d0009\n'
        with self.assertRaises(v.Reject):v.resource_paths(r,'0x7f0d0000')

if __name__=='__main__':unittest.main(verbosity=2)
