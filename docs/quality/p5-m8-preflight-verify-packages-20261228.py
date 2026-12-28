"""M8 package preflight; read-only on explicitly scoped existing synthetic APKs.
No builds, devices, real data, credentials, installation or network."""
import hashlib,json,os,re,struct,subprocess,zipfile
from pathlib import Path
BASE=Path(r'D:\HealthDesk-worktrees');SDK=Path(r'D:\Android\Sdk\build-tools\36.0.0')
os.environ['JAVA_HOME']=str(BASE/'p5-android-v11/.p0/jdk-17.0.21.1+2')
old=BASE/'p5-m567-composition-audit-20261228/full-candidate';dual=BASE/'p5-m567-dual-review-local-20261228';new=BASE/'p5-m567-m5hc-compose-dex-local-20261228'
def pp(path):return path/'checkout/mobile/android/app/build'
cases=[
('M1/M2 joint historical',BASE/'p5-android-v11/mobile/android/app/build/outputs/apk/debug/app-debug.apk','64dad40cb23558e5e851c83b630ff3d64de167f8444179ddf6186de5279460bc'),
('M4 historical 6beaa5d',BASE/'p5-m4/mobile/android/app/build/outputs/apk/debug/app-debug.apk','8d5a55d1d87c15953e69428228cbfced00825a8f8aacf916a855228265d289dd'),
('cf7d6b1 ordinary',pp(old)/'outputs/apk/debug/app-debug.apk','895c54f57338a3161dd13749db49b7766774458c5e006e33bdda4b3cedd7b220'),
('b1eda4f ordinary',pp(dual)/'outputs/apk/debug/app-debug.apk','232f97232ce841eec43df16eb5c2c2454d3da16ebb1cdc95ced9099b58a50c6c'),
('80098c9 ordinary',pp(new)/'outputs/apk/debug/app-debug.apk',None)]
for n,v in [('m4','m4Lab'),('m5-synthetic','m5Lab'),('m6','m6Lab'),('m7','m7NativeLab')]:
 ev=json.loads((dual/'evidence'/f'{n}-apks.json').read_text(encoding='utf-8-sig'));cases.append(('b1eda4f '+n,pp(dual)/v/'outputs/apk/debug/app-debug.apk',ev[0]['sha256']))
cases.append(('80098c9 m5HC',pp(new)/'m5Hc/outputs/apk/debug/app-debug.apk','d128501bff0147a80500376b527226eb6e982f065a957ef1c5c78e4720b467d2'))
def sha(p):
 with open(p,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def cmd(*args):
 p=subprocess.run(list(map(str,args)),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,encoding='utf-8',errors='replace');return p.returncode,p.stdout
def elf(blob):
 assert blob[:6]==b'\x7fELF\x02\x01'
 phoff=struct.unpack_from('<Q',blob,32)[0];entsize,num=struct.unpack_from('<HH',blob,54); a=[]
 for i in range(num):
  typ,flags,o,v,p,fs,ms,align=struct.unpack_from('<IIQQQQQQ',blob,phoff+i*entsize)
  if typ==1:a.append((align,(v-o)%16384==0))
 assert a
 return a
results=[]
for label,apk,expected in cases:
 if not apk.is_file():
  results.append({'label':label,'status':'MISSING'});continue
 digest=sha(apk)
 a,s=cmd(SDK/'apksigner.bat','verify','--print-certs',apk);cert=re.search(r'certificate SHA-256 digest:\s*([a-f0-9]+)',s)
 b,bad=cmd(SDK/'aapt.exe','dump','badging',apk);pkg=bad.splitlines()[0] if bad.splitlines() else ''
 m,man=cmd(SDK/'aapt.exe','dump','xmltree',apk,'AndroidManifest.xml')
 attrs={k:next((l.strip() for l in man.splitlines() if 'android:'+k+'(' in l),'missing') for k in ('allowBackup','usesCleartextTraffic','fullBackupContent','dataExtractionRules','debuggable')}
 zc,zt=cmd(SDK/'zipalign.exe','-c','-P','16','4',apk);libs={}
 with zipfile.ZipFile(apk) as z:
  for i in z.infolist():
   if i.filename.startswith('lib/') and i.filename.endswith('.so'):
    abi=i.filename.split('/')[1];load=elf(z.read(i))
    with apk.open('rb') as f:f.seek(i.header_offset);length,extra=struct.unpack_from('<HH',f.read(30),26)
    offset=i.header_offset+30+length+extra
    libs.setdefault(abi,[]).append({'file':i.filename.rsplit('/',1)[-1],'min_PT_LOAD':min(a for a,c in load),'16k_elf':all(a>=16384 and c for a,c in load),'stored':i.compress_type==0,'zip16_aligned':offset%16384==0 if i.compress_type==0 else None})
 # Verify bytes didn't change through these read-only checks.
 second=sha(apk)
 results.append({'label':label,'status':'READ_ONLY_CHECKED','package':pkg.split(' platformBuild')[0],'sha256':digest,'expected_sha_match':expected is not None and digest==expected,'sha_preserved':digest==second,'signer_sha256':cert[1] if cert else None,'apksigner_exit':a,'aapt_exit':b,'manifest_exit':m,'api36':"sdkVersion:'36'" in bad and "targetSdkVersion:'36'" in bad,'manifest_attributes':attrs,'zipalign_exit':zc,'elf':libs})
print(json.dumps({'mode':'static_candidate_preflight_only','not_verified':['same-signature authorized version-incremented upgrade pair','real in-place database upgrade','Android AAB/production signing','arm64 physical runtime','real health data','Windows same-source artifact','release'], 'results':results},indent=2))
