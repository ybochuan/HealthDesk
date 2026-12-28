"""M8-08a isolated, ordinary Debug synthetic build preparation. No device or release.
Run only with the exact trusted, already installed toolchain and already cached dependencies.
The output freeze is a review candidate, NOT externally approved.
"""
import argparse, hashlib, json, os, pathlib, re, secrets, shutil, stat, subprocess, sys, zipfile
import verify_upgrade_pair as verify

Path=pathlib.Path
GRADLE='mobile/android/app/build.gradle'
WRAPPER='mobile/android/gradle/wrapper/gradle-wrapper.properties'
DIST_SHA='f397b287023acdba1e9f6fc5ea72d22dd63669d59ed4a289a29b1a76eee151c6'
COMMON={
    WRAPPER:'5b6dcc2d2c4fa76511b5bd6d308b92dbaef5595f',
    'mobile/android/app/gradle.lockfile':'e7dca7b0debbd22a42f23f49a34426e4f4057300',
    'mobile/android/contract/gradle.lockfile':'836625a126406855ebfb099b434e41c1d727f3eb',
    'mobile/android/app/src/main/AndroidManifest.xml':'87c3f4ca00c18fb1fbe5c99232feb84a1a3e3f17'}
META='mobile/android/gradle/verification-metadata.xml'
SPECS={
 'old':dict(commit='2d732ca3e932f6676a501e0c8a59658ba9d59e62',gradle='7bdabca678f08a72de658618bc20e55dbd690274',metadata='39497d66f3ecc8bbb44c6bb54791ac42e1fad9de',version=3,name='0.3-m2'),
 'new':dict(commit='cae76e58754a0efd96514ecf2ce5a293b0126c17',gradle='e1d2fd5cf794fdad53813adb948369a6dc84e172',metadata='437527ed19fadd5661ad0f4e363d32507d924443',version=4,name='0.4-m8-synthetic')}
OVERLAY=b"""
// Disposable synthetic-only local overlay. Never commit to the production repository.
if (gradle.startParameter.taskNames != [':app:assembleDebug'])
    throw new GradleException('M8 synthetic upgrade overlay allows only assembleDebug')
def m8SyntheticKey = System.getenv('HD_M8_SYNTHETIC_KEYSTORE')
def m8SyntheticPassword = System.getenv('HD_M8_SYNTHETIC_PASSWORD')
if (!m8SyntheticKey || !m8SyntheticPassword)
    throw new GradleException('M8 synthetic-only signing fixture is required')
android {
    signingConfigs {
        m8SyntheticUpgrade {
            storeFile file(m8SyntheticKey)
            storePassword m8SyntheticPassword
            keyAlias 'hd-m8-upgrade'
            keyPassword m8SyntheticPassword
            storeType 'PKCS12'
        }
    }
    buildTypes.debug.signingConfig = signingConfigs.m8SyntheticUpgrade
}
"""
class Rejected(ValueError):pass
def require(condition,error):
    if not condition:raise Rejected(error)
def sha(path):
    with Path(path).open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def blob(raw):return hashlib.sha1(b'blob '+str(len(raw)).encode()+b'\0'+raw).hexdigest()
def sensitive(path):
    if path.is_symlink() or bool(getattr(path,"is_junction",lambda:False)()):return True
    if os.name=='nt' and path.exists():
        return bool(getattr(path.lstat(),'st_file_attributes',0)&getattr(stat,'FILE_ATTRIBUTE_REPARSE_POINT',0x400))
    return False
def regular(path,reason='SDK_TOOL_OR_FILE_MISSING'):
    require(path.is_file() and not sensitive(path),reason)
    return path
def overlay(raw,spec):
    require(blob(raw)==spec['gradle'],'SOURCE_GRADLE_BLOB')
    require(raw.count(b'        versionCode 3\n')==1 and raw.count(b"        versionName '0.3-m2'\n")==1
            and raw.count(b"        applicationId 'org.healthdesk.preview'\n")==1,'SOURCE_GRADLE_BASELINE')
    if spec['version']==4:
        raw=raw.replace(b'        versionCode 3\n',b'        versionCode 4\n').replace(b"        versionName '0.3-m2'\n",b"        versionName '0.4-m8-synthetic'\n")
    return raw+OVERLAY
def new_root(root):
    require(not root.exists() and not sensitive(root),'SCRATCH_MUST_BE_NEW')
    root.mkdir(mode=0o700)
def isolated_env(root,sdk,jdk,inherited=None):
    inherited=os.environ if inherited is None else inherited
    keep={'PATH','SYSTEMROOT','WINDIR','COMSPEC','SYSTEMDRIVE','PATHEXT','LANG','LC_ALL','TZ','NUMBER_OF_PROCESSORS','PROCESSOR_ARCHITECTURE','OS'}
    env={k:v for k,v in inherited.items() if k.upper() in keep}
    # Remove inherited Gradle/Android/Java injection and personal homes/configuration.
    env.update(HOME=str(root/'home'),USERPROFILE=str(root/'home'),JAVA_HOME=str(jdk),
               GRADLE_USER_HOME=str(root/'gradle-user'),ANDROID_HOME=str(sdk),ANDROID_SDK_ROOT=str(sdk),
               ANDROID_USER_HOME=str(root/'android-user'),ANDROID_AVD_HOME=str(root/'no-avd'),
               TMP=str(root/'tmp'),TEMP=str(root/'tmp'),TMPDIR=str(root/'tmp'),
               GIT_CONFIG_NOSYSTEM='1',GIT_CONFIG_GLOBAL=os.devnull,GIT_ATTR_NOSYSTEM='1',
               GIT_OPTIONAL_LOCKS='0',GIT_TERMINAL_PROMPT='0')
    return env
def tool_files(sdk,jdk):
    exe='.exe' if os.name=='nt' else ''
    bt=sdk/'build-tools/36.0.0'
    files={'java':jdk/'bin'/('java'+exe),'javac':jdk/'bin'/('javac'+exe),'keytool':jdk/'bin'/('keytool'+exe),
           'jdk_release':jdk/'release','android_jar':sdk/'platforms/android-36/android.jar',
           'platform_props':sdk/'platforms/android-36/source.properties','build_tools_props':bt/'source.properties',
           'aapt':bt/('aapt'+exe),'aapt2':bt/('aapt2'+exe),'zipalign':bt/('zipalign'+exe),'apksigner':bt/'lib/apksigner.jar'}
    for f in files.values():regular(f)
    plat=files['platform_props'].read_text(encoding='utf-8');btp=files['build_tools_props'].read_text(encoding='utf-8')
    require(re.findall(r'^AndroidVersion\.ApiLevel\s*=\s*(\d+)\s*$',plat,re.M)==['36']
            and re.findall(r'^Pkg\.Revision\s*=\s*(\S+)\s*$',plat,re.M)==['2']
            and re.findall(r'^Pkg\.Revision\s*=\s*(\S+)\s*$',btp,re.M)==['36.0.0'],'SDK36_REVISION_REQUIRED')
    release=files['jdk_release'].read_text(encoding='utf-8')
    require(re.search(r'^JAVA_VERSION="17(?:[."]|$)',release,re.M) is not None,'JDK17_REQUIRED')
    return files
def unpack_gradle(archive,dst):
    require(regular(archive,'GRADLE_DIST_MISSING').is_file() and sha(archive)==DIST_SHA,'GRADLE_DIST_SHA256')
    with zipfile.ZipFile(archive) as z:
        entries=z.infolist()
        require(0<len(entries)<15000 and sum(x.file_size for x in entries)<1024**3
                and len({x.filename for x in entries})==len(entries),'GRADLE_DIST_ARCHIVE_INVALID')
        for entry in entries:
            parts=entry.filename.rstrip('/').split('/')
            require(parts[0]=='gradle-8.11.1' and not any(x in ('','.','..') or '\\' in x or ':' in x for x in parts)
                    and stat.S_IFMT(entry.external_attr>>16)!=stat.S_IFLNK,'GRADLE_DIST_PATH_INVALID')
        z.extractall(dst)
    launcher=dst/'gradle-8.11.1/lib/gradle-launcher-8.11.1.jar'
    return regular(launcher,'GRADLE_LAUNCHER_MISSING')
def disk_guard(path,additional=0):
    # Never clean anything automatically. Windows reserves at least 30GiB, cloud Linux 5GiB.
    reserve=(30 if os.name=='nt' else 5)*1024**3
    require(shutil.disk_usage(path).free>=reserve+additional,'INSUFFICIENT_FREE_SPACE')
def copy_cache(src,dst):
    require(src.name=='modules-2' and src.is_dir() and not sensitive(src)
            and (src/'files-2.1').is_dir() and any(x.is_dir() and x.name.startswith('metadata-2.') for x in src.iterdir()),'CACHE_MODULES2_REQUIRED')
    # Copy only the dependency cache, not Gradle credentials, settings, init scripts, daemon state or user projects.
    parts=[x for x in src.iterdir() if x.name=='files-2.1' or x.name.startswith('metadata-2.')]
    for part in parts:
        require(not sensitive(part),'CACHE_SYMLINK')
        for base,dirs,files in os.walk(part,followlinks=False):
            require(not any(sensitive(Path(base)/x) for x in dirs+files),'CACHE_SYMLINK')
    require(not any(sensitive(x) for x in src.iterdir()),'CACHE_SYMLINK')
    total=sum((Path(base)/name).stat().st_size for part in parts for base,_,files in os.walk(part,followlinks=False)
              for name in files if not name.endswith('.lock') and name!='gc.properties')
    # Original profile is read-only; copy only when the isolated workspace can keep its reserve.
    dst.mkdir(parents=True)
    disk_guard(dst,total)
    for part in parts:
        shutil.copytree(part,dst/part.name,ignore=shutil.ignore_patterns('*.lock','gc.properties'))
def run(args,env,cwd=None,log=None,timeout=1200):
    args=[str(x) for x in args]
    try:
        proc=subprocess.run(args,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=timeout,check=False)
    except subprocess.TimeoutExpired as e:
        if log is not None:
            with log.open('xb') as f:f.write((e.stdout or b'')+b'\nM8: timeout; no successful receipt\n')
        raise
    if log is not None:
        with log.open('xb') as f:f.write(proc.stdout)
    require(proc.returncode==0,'COMMAND_FAILED_PRESERVE_LOG')
    return proc.stdout.decode('utf-8',errors='strict')
def git(repo,env,*args):
    return run(['git','-C',repo,'-c','core.autocrlf=false','-c','core.fsmonitor=false',
                '-c','core.hooksPath='+str(Path(env['HOME'])/'empty-hooks'),
                '-c','commit.gpgsign=false','-c','user.name=HealthDesk Synthetic Fixture',
                '-c','user.email=synthetic-only@example.invalid',*args],env,timeout=600).strip()
def source_clean(repo,env):
    require(not git(repo,env,'status','--porcelain=v1','--untracked-files=all'),'SOURCE_NOT_CLEAN')
    require(not any(line and (line[0]=='S' or line[0].islower()) for line in git(repo,env,'ls-files','-v').splitlines()),'SOURCE_HIDDEN_INDEX_FLAGS')
def object_blob(repo,env,commit,path):return git(repo,env,'rev-parse',commit+':'+path)
def source_identity(repo,env,spec):
    commit=spec['commit']
    require(git(repo,env,'rev-parse',commit+'^{commit}')==commit,'BASE_COMMIT_MISMATCH')
    pinned={**COMMON,GRADLE:spec['gradle'],META:spec['metadata']}
    for path,h in pinned.items():require(object_blob(repo,env,commit,path)==h,'BASE_LOCK_OR_SOURCE_BLOB_MISMATCH')
    return {'base_commit':commit,'base_tree':git(repo,env,'rev-parse',commit+'^{tree}'),'base_blobs':pinned}
def check_overlay_commit(repo,env,spec,expected):
    source_clean(repo,env)
    require(git(repo,env,'rev-parse','HEAD^')==spec['commit'],'OVERLAY_PARENT_MISMATCH')
    require(git(repo,env,'diff','--name-only',spec['commit'],'HEAD')==GRADLE,'OVERLAY_CHANGED_OTHER_PATHS')
    require((repo/GRADLE).read_bytes()==expected and object_blob(repo,env,'HEAD',GRADLE)==blob(expected),'OVERLAY_BYTES_MISMATCH')
    return git(repo,env,'rev-parse','HEAD'),git(repo,env,'rev-parse','HEAD^{tree}')
def prepare_source(repo_input,dst,env,spec):
    dst.mkdir(mode=0o700)
    git(dst,env,'init','--quiet')
    # Fetch only committed objects from the provided local repository; no remote/network.
    git(dst,env,'-c','protocol.file.allow=always','fetch','--no-tags','--no-recurse-submodules',str(repo_input),spec['commit'])
    initial=source_identity(dst,env,spec)
    git(dst,env,'checkout','--detach',spec['commit'])
    source_clean(dst,env)
    path=dst/GRADLE;original=path.read_bytes();expected=overlay(original,spec)
    path.write_bytes(expected)
    require(git(dst,env,'diff','--name-only')==GRADLE,'OVERLAY_CHANGED_OTHER_PATHS')
    git(dst,env,'add','--',GRADLE)
    git(dst,env,'commit','--quiet','-m','test: disposable M8 synthetic signing/version overlay [skip ci]')
    commit,tree=check_overlay_commit(dst,env,spec,expected)
    return initial,expected,commit,tree
def build_args(java,launcher,home):
    return [str(java),'-Duser.home='+str(home),'-Dorg.gradle.appname=gradle','-classpath',str(launcher),
            'org.gradle.launcher.GradleMain','--no-daemon','--no-build-cache','--console=plain','--offline',
            '--dependency-verification','strict','--max-workers','2','-Pkotlin.compiler.execution.strategy=in-process',':app:assembleDebug']
def write_json(path,obj):
    with path.open('x',encoding='utf-8',newline='\n') as f:json.dump(obj,f,sort_keys=True,indent=2);f.write('\n')
def child_path(a,b):
    try:a.relative_to(b);return True
    except ValueError:return False

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for n in ('repo','scratch','sdk','jdk17','gradle-dist-zip','modules-cache'):
        p.add_argument('--'+n,required=True,type=Path)
    p.add_argument('--confirm-synthetic-build',action='store_true',required=True,
                   help='Only creates fresh synthetic candidate artifacts. Never installs or updates.')
    a=p.parse_args()
    try:
        require(sys.flags.optimize==0,'OPTIMIZED_ASSERTIONS_UNSUPPORTED')
        root=a.scratch.absolute()
        require(not sensitive(root),'SCRATCH_MUST_BE_NEW')
        root=root.resolve()
        repo,sdk,jdk,dist,cache=(x.resolve(strict=True) for x in (a.repo,a.sdk,a.jdk17,a.gradle_dist_zip,a.modules_cache))
        require(not any(child_path(root,x) or child_path(x,root) for x in (repo,sdk,jdk,dist,cache)),'SCRATCH_NOT_ISOLATED')
        tools=tool_files(sdk,jdk)
        initial_tool_hashes={n:sha(f) for n,f in tools.items()}
        require(sha(dist)==DIST_SHA,'GRADLE_DIST_SHA256')
        env=isolated_env(root,sdk,jdk)
        # Verify exact local objects and all frozen lock/Gradle identities before creating any scratch material.
        require(Path(git(repo,env,'rev-parse','--show-toplevel')).resolve()==repo,'INPUT_REPO_NOT_ROOT')
        for spec in SPECS.values():source_identity(repo,env,spec)
        disk_guard(root.parent,6*1024**3)
        new_root(root)
        for n in ('home','gradle-user','android-user','no-avd','tmp','home/empty-hooks'):
            (root/n).mkdir(mode=0o700)
        launcher=unpack_gradle(dist,root/'dist')
        copy_cache(cache,root/'gradle-user/caches/modules-2')
        # Disable toolchain/SDK acquisition instead of relying on a network fallback.
        (root/'gradle-user/gradle.properties').write_text(
            'org.gradle.java.installations.auto-download=false\norg.gradle.java.installations.auto-detect=false\n'
            +'org.gradle.java.installations.paths='+jdk.as_posix()+'\nandroid.builder.sdkDownload=false\n',encoding='utf-8')
        require(re.search(r'\bjavac 17(?:\.\d+)*',run([tools['javac'],'-version'],env)) is not None,'JDK17_EXECUTABLE_REQUIRED')
        ver=run([tools['java'],'-Duser.home='+str(root/'home'),'-classpath',launcher,'org.gradle.launcher.GradleMain','--version'],env,log=root/'gradle-version.log')
        require(re.search(r'^Gradle 8\.11\.1\s*$',ver,re.M) is not None,'GRADLE_8_11_1_REQUIRED')
        # Random password only in the subprocess environment, never in command/log/receipt/repository.
        build_env={**env,'HD_M8_SYNTHETIC_KEYSTORE':str(root/'synthetic-only.p12'),
                   'HD_M8_SYNTHETIC_PASSWORD':secrets.token_urlsafe(32)}
        k=tools['keytool'];key=Path(build_env['HD_M8_SYNTHETIC_KEYSTORE'])
        require(not key.exists(),'SIGNING_KEY_ALREADY_EXISTS')
        run([k,'-genkeypair','-alias','hd-m8-upgrade','-keyalg','RSA','-keysize','2048','-validity','365',
             '-storetype','PKCS12','-keystore',key,'-storepass:env','HD_M8_SYNTHETIC_PASSWORD',
             '-keypass:env','HD_M8_SYNTHETIC_PASSWORD','-dname','CN=HealthDesk M8 SYNTHETIC ONLY'],build_env,log=root/'keytool-create.log')
        # Export binary DER certificate with keytool; password never written.
        cert=root/'synthetic-only-cert.der'
        run([k,'-exportcert','-alias','hd-m8-upgrade','-storetype','PKCS12','-keystore',key,
             '-storepass:env','HD_M8_SYNTHETIC_PASSWORD','-file',cert],build_env,log=root/'keytool-cert.log')
        if os.name!='nt':key.chmod(0o600)
        signer=sha(cert)
        artifacts={};metas=[];origins={}
        for role,spec in SPECS.items():
            disk_guard(root,4*1024**3)
            require(initial_tool_hashes=={n:sha(f) for n,f in tools.items()},'TOOLCHAIN_CHANGED')
            source=root/(role+'-source')
            origin,expected,commit,tree=prepare_source(repo,source,env,spec)
            args=build_args(tools['java'],launcher,root/'home')
            log=root/(role+'-build.log')
            result=run(args,build_env,cwd=source/'mobile/android',log=log)
            require(re.search(r'^BUILD SUCCESSFUL(?: in .*)?\s*$',result,re.M) is not None and not re.search(r'^BUILD FAILED\b',result,re.M),'BUILD_SUCCESS_REQUIRED')
            require(check_overlay_commit(source,env,spec,expected)==(commit,tree),'BUILD_SOURCE_CHANGED')
            apk=regular(source/'mobile/android/app/build/outputs/apk/debug/app-debug.apk','BUILD_APK_MISSING')
            frozen=root/(role+'-app.apk');shutil.copyfile(apk,frozen)
            require(sha(apk)==sha(frozen),'FROZEN_COPY_MISMATCH')
            row={'package':'org.healthdesk.preview','version_code':spec['version'],'version_name':spec['name'],
                 'apk_sha256':sha(frozen),'signer_sha256':signer,'source_commit':commit,'source_tree':tree}
            receipt={**row,'schema':'hd-m8-debug-build-v1','track':'ordinary','build_log_sha256':sha(log),'exit_code':0,'argv':args}
            receipt_path=root/(role+'-build-receipt.json');write_json(receipt_path,receipt)
            row['build_receipt_sha256']=sha(receipt_path)
            # Reuse original real SDK gate, never fabricate aapt/zipalign/apksigner output.
            # Only sanitized environment is visible to the official tools and Git in verifier.
            prior=dict(os.environ)
            try:
                os.environ.clear();os.environ.update(env)
                verify.validate_source_and_receipt(source,receipt_path,log,row,'ordinary')
                actual=verify.inspect_apk(frozen,row,'ordinary',tools['java'],sdk/'build-tools/36.0.0')
            finally:
                os.environ.clear();os.environ.update(prior)
            require(actual['signer_sha256']==signer,'SYNTHETIC_SIGNER_MISMATCH')
            metas.append(actual);artifacts[role]=row
            origins[role]={**origin,'overlay_commit':commit,'overlay_tree':tree,'overlay_blob':blob(expected),'overlay_paths':[GRADLE]}
        require(not verify.identity_errors(*metas),'REVIEW_PAIR_IDENTITY_REJECTED')
        for role in SPECS:
            row=artifacts[role]
            require(sha(root/(role+'-app.apk'))==row['apk_sha256'],'APK_CHANGED_BEFORE_FREEZE')
            require(git(root/(role+'-source'),env,'rev-parse','HEAD')==row['source_commit'],'SOURCE_CHANGED_BEFORE_FREEZE')
            source_clean(root/(role+'-source'),env)
        require(initial_tool_hashes=={n:sha(f) for n,f in tools.items()} and sha(dist)==DIST_SHA,'TOOLCHAIN_CHANGED')
        disk_guard(root)
        freeze={'schema':'hd-m8-08a-pair-v1','scope':'synthetic-debug-only','track':'ordinary',**artifacts}
        fp=root/'candidate-unapproved-freeze.json';write_json(fp,freeze)
        proof={'status':'BUILT_STATIC_PAIR_REVIEW_REQUIRED','approved':False,'origins':origins,'metas':metas,
               'candidate_freeze_sha256':sha(fp),'tool_file_sha256':initial_tool_hashes,
               'gradle_distribution_sha256':DIST_SHA,'signer_cert_sha256':signer,
               'not_verified':['independent freeze approval','device installation','in-place upgrade','nonempty data preservation','release']}
        write_json(root/'preparation-result.json',proof)
        print(json.dumps({'status':proof['status'],'candidate_freeze_sha256':proof['candidate_freeze_sha256'],'approved':False},sort_keys=True))
        return 0
    except (Rejected,verify.Reject,OSError,subprocess.SubprocessError,UnicodeError,ValueError,KeyError,zipfile.BadZipFile) as e:
        print(json.dumps({'status':'REJECTED_NO_PAIR_APPROVAL','reason':str(e) if isinstance(e,(Rejected,verify.Reject)) else type(e).__name__},sort_keys=True),file=sys.stderr)
        return 2
if __name__=='__main__':raise SystemExit(main())

