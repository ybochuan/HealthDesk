"""M8-08a synthetic DEBUG app-APK pair gate. Inspect only; never install/build/update.

A successful result means STATIC_PAIR_ELIGIBLE_ONLY (not an upgrade or T08 pass).
Use independently approved manifest + hash and trusted SDK36 local installation.
"""
import argparse
import hashlib
import json
import os
import re
import struct
import subprocess
import sys
import zipfile
from dataclasses import dataclass, field
from pathlib import Path

from apk_candidate_permissions import ordinary_permissions, verify_permissions

PKGS = {
    'ordinary': 'org.healthdesk.preview',
    'm4Lab': 'org.healthdesk.preview.m4',
    'm5Lab': 'org.healthdesk.preview.m5',
    'm5Hc': 'org.healthdesk.preview.m5hc',
    'm6Lab': 'org.healthdesk.preview.m6',
    'm7NativeLab': 'org.healthdesk.preview.m7native',
}
ABIS = ['arm64-v8a', 'x86_64']
LIBS = {'libjnidispatch.so', 'libsodium.so', 'libsqlcipher.so'}
DOMAINS = {'root','file','database','sharedpref','external',
           'device_root','device_file','device_database','device_sharedpref'}
ART_KEYS = {'package','version_code','version_name','apk_sha256','signer_sha256',
            'source_commit','source_tree','build_receipt_sha256'}
FREEZE_KEYS = {'schema','scope','track','old','new'}
RECEIPT_KEYS = (ART_KEYS - {'build_receipt_sha256'}) | {
    'schema','track','build_log_sha256','argv','exit_code'}

class Reject(ValueError):
    pass

def require(condition, label):
    if not condition:
        raise Reject(label)

def pattern(value, n):
    return isinstance(value, str) and re.fullmatch('[0-9a-f]{%d}' % n,value) is not None

def regular(path):
    p = Path(path)
    require(p.is_file() and not p.is_symlink(), 'REGULAR_FILE_REQUIRED')
    return p.resolve(strict=True)

def digest(path):
    with regular(path).open('rb') as f:
        return hashlib.file_digest(f,'sha256').hexdigest()

def no_dup(pairs):
    result = {}
    for k, v in pairs:
        require(k not in result, 'DUPLICATE_JSON_KEY')
        result[k] = v
    return result

def read_pinned_json(path, expected):
    p = regular(path)
    require(pattern(expected,64), 'PIN_MISSING_OR_INVALID')
    require(p.stat().st_size <= 1024*1024, 'JSON_TOO_LARGE')
    raw = p.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == expected, 'PIN_DIGEST_MISMATCH')
    try:
        val = json.loads(raw,object_pairs_hook=no_dup,parse_constant=lambda _: (_ for _ in ()).throw(Reject('JSON_NONFINITE')))
    except (UnicodeError, json.JSONDecodeError) as e:
        raise Reject('INVALID_JSON') from e
    require(type(val) is dict,'JSON_OBJECT_REQUIRED')
    return val

def exact_keys(obj, keys):
    require(type(obj) is dict and set(obj) == keys, 'MISSING_OR_UNKNOWN_FIELDS')

def basic_identity_errors(old,new):
    errors = []
    if old['package'] != new['package']: errors.append('PACKAGE_MISMATCH')
    if new['version_code'] <= old['version_code']: errors.append('VERSION_NOT_INCREASING')
    if old['signer_sha256'] != new['signer_sha256']: errors.append('SIGNER_MISMATCH_ROTATION_UNSUPPORTED')
    return errors

def identity_errors(old,new):
    errors=basic_identity_errors(old,new)
    if old['sha256'] == new['sha256']: errors.append('APK_BYTES_IDENTICAL')
    if old['source_commit'] == new['source_commit'] or old['source_tree'] == new['source_tree']:
        errors.append('SOURCE_NOT_DISTINCT')
    if any(a.get('min_sdk') != 36 or a.get('target_sdk') != 36 for a in (old,new)):
        errors.append('SDK_NOT_API36')
    if any(a.get('abis') != ABIS for a in (old,new)):
        errors.append('ABI_MISMATCH')
    if sorted(old['permissions']) != sorted(new['permissions']): errors.append('PERMISSIONS_CHANGED')
    return errors

def parse_package(line):
    require(line.startswith('package: '),'PACKAGE_MISSING')
    found={}
    for m in re.finditer(r"(\w+)='([^']*)'",line):
        require(m[1] not in found,'DUPLICATE_PACKAGE_FIELD')
        found[m[1]]=m[2]
    require({'name','versionCode','versionName'} <= set(found),'PACKAGE_FIELDS_MISSING')
    require(re.fullmatch(r'[1-9][0-9]{0,9}',found['versionCode']) is not None,'VERSION_INVALID')
    ver=int(found['versionCode'])
    require(ver <= 2147483647 and found['versionName']!='','VERSION_INVALID')
    require('versionCodeMajor' not in found and 'split' not in found,'UNSUPPORTED_VERSION_OR_SPLIT')
    return found['name'],ver,found['versionName']

def parse_badging(text):
    lines=text.splitlines()
    def only(prefix,pat):
        xs=[line for line in lines if line.startswith(prefix)]
        require(len(xs)==1,'MISSING_OR_DUPLICATE_'+prefix.rstrip(':'))
        m=re.fullmatch(pat,xs[0])
        require(m is not None,'INVALID_'+prefix.rstrip(':'))
        return m[1]
    p=[line for line in lines if line.startswith('package:')]
    require(len(p)==1,'PACKAGE_MISSING_OR_DUPLICATE')
    pkg,ver,name=parse_package(p[0])
    mn=int(only('sdkVersion:',r"sdkVersion:'(\d+)'"))
    tg=int(only('targetSdkVersion:',r"targetSdkVersion:'(\d+)'"))
    abi=only('native-code:',r"native-code: ((?:'[^']+'\s*)+)")
    perms=[]
    for line in lines:
        if line.startswith('uses-permission'):
            # badging may include uses-implied-permission separately; do not mistake it for requested.
            m=re.fullmatch(r"uses-permission: name='([^']+)'(?:\s+.*)?",line)
            require(m is not None,'UNKNOWN_REQUESTED_PERMISSION_FORMAT')
            perms.append(m[1])
    require(len(perms)==len(set(perms)), 'DUPLICATE_REQUESTED_PERMISSION')
    abi_list=sorted(re.findall(r"'([^']+)'",abi))
    return {'package':pkg,'version_code':ver,'version_name':name,'min_sdk':mn,
            'target_sdk':tg,'abis':abi_list,'permissions':sorted(perms)}

def parse_signer(text):
    ls=text.splitlines()
    require(ls.count('Verifies')==1,'SIGNATURE_NOT_VERIFIED')
    require([l for l in ls if l.startswith('Number of signers:')]==['Number of signers: 1'],
            'SIGNER_COUNT_NOT_ONE')
    # Current signer at API36, official apksigner verification exit must also be 0.
    require(any(re.fullmatch(r'Verified using v(?:2|3|3\.1) scheme \([^)]*\): true',l) for l in ls),
            'MODERN_SIGNATURE_REQUIRED')
    found=[l for l in ls if re.match(r'Signer #\d+ certificate SHA-256 digest:',l)]
    require(len(found)==1,'SIGNER_DIGEST_MISSING_OR_AMBIGUOUS')
    m=re.fullmatch(r'Signer #1 certificate SHA-256 digest: ([0-9a-fA-F]{64})',found[0])
    require(m is not None,'SIGNER_DIGEST_FORMAT')
    return m[1].lower()

@dataclass
class Element:
    name: str
    attrs: dict=field(default_factory=dict)
    children: list=field(default_factory=list)

def parse_xmltree(text):
    root=None
    stack=[]
    for line in text.splitlines():
        if not line.strip(): continue
        indent=len(line)-len(line.lstrip(' '))
        s=line.lstrip(' ')
        if s.startswith('N: '):
            require(root is None,'UNSUPPORTED_XML_NAMESPACE_POSITION')
            continue
        m=re.fullmatch(r'E: ([^\s]+)(?: \(line=\d+\))?',s)
        if m:
            while stack and stack[-1][0]>=indent: stack.pop()
            e=Element(m[1])
            if stack: stack[-1][1].children.append(e)
            else:
                require(root is None,'MULTIPLE_XML_ROOTS')
                root=e
            stack.append((indent,e));continue
        m=re.fullmatch(r'A: ([^\s(=]+)(?:\(0x[0-9a-fA-F]+\))?=(.+)',s)
        if m:
            require(stack and indent>stack[-1][0],'XML_ATTR_WITHOUT_PARENT')
            a=stack[-1][1].attrs
            require(m[1] not in a,'DUPLICATE_XML_ATTRIBUTE')
            a[m[1]]=m[2];continue
        raise Reject('UNSUPPORTED_XMLTREE_OUTPUT')
    require(root is not None,'XML_ROOT_MISSING')
    return root

def one_child(e,name):
    children=[c for c in e.children if c.name==name]
    require(len(children)==1,'MISSING_OR_MULTIPLE_'+name)
    return children[0]

def bool_attr(attrs,key,target):
    val=attrs.get(key,'')
    m=re.fullmatch(r'\(type 0x12\)0x([0-9a-fA-F]+)',val)
    require(m is not None and int(m[1],16)==(0xffffffff if target else 0),
            'MANIFEST_BOOL_'+key)

def parse_manifest(text):
    root=parse_xmltree(text)
    require(root.name=='manifest' and not ({'split','android:isFeatureSplit','android:versionCodeMajor',
                                           'android:sharedUserId'} & set(root.attrs)), 'SPLIT_OR_UNSUPPORTED_MANIFEST')
    require(not any(c.name=='instrumentation' for c in root.children),'TEST_APK_NOT_APP')
    attrs=one_child(root,'application').attrs
    for key,target in [('android:allowBackup',False),('android:usesCleartextTraffic',False),('android:debuggable',True)]:
        bool_attr(attrs,key,target)
    require('android:backupAgent' not in attrs, 'CUSTOM_BACKUP_AGENT_UNSUPPORTED')
    vals=[]
    for k in ('android:fullBackupContent','android:dataExtractionRules'):
        m=re.fullmatch(r'@(0x[0-9a-fA-F]{8})',attrs.get(k,''))
        require(m is not None,'BACKUP_RESOURCE_REQUIRED')
        vals.append(m[1].lower())
    require(vals[0]!=vals[1],'BACKUP_RESOURCES_NOT_DISTINCT')
    return tuple(vals)

def resource_paths(text,rid):
    results=[]
    # AOSP ResTable::print(true) emits typed resource line, then its decoded string.
    # Resolve every configuration, including a required unqualified default.
    lines=text.splitlines()
    config=None
    default=False
    for idx,line in enumerate(lines):
        if re.match(r'^\s*type \d+ ',line):
            config=None
        c=re.match(r'^\s*config (.+):\s*$',line)
        if c:
            config=c[1]
        require(not re.search(r'INVALID (?:TYPE CONFIG FOR )?RESOURCE\s+'+re.escape(rid)+r'\b',line,re.I),
                'INVALID_BACKUP_RESOURCE_TABLE_ENTRY')
        if not re.match(r'^\s*resource '+re.escape(rid)+r'\b',line,re.I):
            continue
        m=re.fullmatch(r'\s*resource (0x[0-9a-fA-F]{8}) \S+:xml/\S+: t=0x03 d=0x[0-9a-fA-F]{8} \(s=0x[0-9a-fA-F]{4} r=0x00\)(?: \(PUBLIC\))?',line)
        require(m is not None and config is not None and idx+1<len(lines),'UNRESOLVED_BACKUP_RESOURCE')
        decoded=re.fullmatch(r'\s*\(string(?:8|16)\) "([^"]+)"\s*',lines[idx+1])
        require(decoded is not None,'NON_STRING_BACKUP_RESOURCE')
        p=decoded[1]
        require(re.fullmatch(r'res/[A-Za-z0-9_/-]+\.xml',p) is not None and '..' not in p.split('/'),
                'UNSAFE_BACKUP_RESOURCE_PATH')
        if config.startswith('(default)'):default=True
        results.append(p)
    require(results and default,'BACKUP_RESOURCE_OR_DEFAULT_NOT_FOUND')
    return sorted(set(results))

def xml_literal(value):
    m=re.fullmatch(r'"([^"]*)"(?: \(Raw: "\1"\))?',value)
    require(m is not None,'NON_LITERAL_RULE_ATTRIBUTE')
    return m[1]

def check_exclusions(e):
    require(not e.attrs,'UNSUPPORTED_BACKUP_RULE_ATTRIBUTES')
    domains=[]
    for c in e.children:
        require(c.name=='exclude' and not c.children and set(c.attrs)=={'domain','path'},
                'NOT_FULL_EXCLUSION_RULE')
        require(xml_literal(c.attrs['path'])=='.','PARTIAL_BACKUP_RULE')
        domains.append(xml_literal(c.attrs['domain']))
    require(len(domains)==len(DOMAINS) and set(domains)==DOMAINS,'MISSING_OR_EXTRA_BACKUP_DOMAIN')

def verify_backup_rules(text,expected_root):
    root=parse_xmltree(text)
    require(root.name==expected_root,'BACKUP_WRONG_ROOT')
    if expected_root=='full-backup-content':
        check_exclusions(root)
    elif expected_root=='data-extraction-rules':
        require(not root.attrs and sorted(c.name for c in root.children)==['cloud-backup','device-transfer'],
                'MISSING_OR_EXTRA_EXTRACTION_MODE')
        for child in root.children:check_exclusions(child)
    else: raise Reject('UNSUPPORTED_BACKUP_ROOT')

def elf16(data,abi):
    require(len(data)>=64 and data[:6]==b'\x7fELF\x02\x01','NATIVE_NOT_ELF64_LE')
    require(struct.unpack_from('<H',data,18)[0]==({'arm64-v8a':183,'x86_64':62}[abi]),'NATIVE_WRONG_MACHINE')
    phoff=struct.unpack_from('<Q',data,32)[0]
    entsize,num=struct.unpack_from('<HH',data,54)
    require(entsize==56 and 0<num<=1024 and phoff+entsize*num<=len(data),'NATIVE_PROGRAM_HEADERS_INVALID')
    loads=0
    for i in range(num):
        typ,flags,o,v,p,fs,ms,align=struct.unpack_from('<IIQQQQQQ',data,phoff+i*entsize)
        if typ!=1:continue
        loads+=1
        require(align>=16384 and align & (align-1)==0 and (v-o)%16384==0
                and fs<=ms and o+fs<=len(data),'NATIVE_NOT_16K_COMPATIBLE')
    require(loads>0,'NATIVE_NO_LOAD_SEGMENT')

def inspect_zip(path):
    p=regular(path)
    with zipfile.ZipFile(p) as z,p.open('rb') as f:
        entries=z.infolist()
        names=[i.filename for i in entries]
        require(0<len(entries)<=20000 and len(names)==len(set(names)), 'ZIP_DUPLICATES_OR_LIMIT')
        require({'AndroidManifest.xml','resources.arsc','classes.dex'} <= set(names),'NOT_FULL_BASE_APK')
        require(not any('\\' in name or name.startswith('/') or '..' in name.split('/') for name in names),
                'INVALID_ZIP_PATH')
        require(sum(i.file_size for i in entries)<=2*1024**3,'ZIP_UNCOMPRESSED_LIMIT')
        libs={}
        for i in entries:
            if not i.filename.startswith('lib/') or i.is_dir(): continue
            parts=i.filename.split('/')
            require(len(parts)==3 and parts[1] in ABIS and parts[2] in LIBS,'UNEXPECTED_NATIVE_LIBRARY')
            require(i.compress_type==zipfile.ZIP_STORED and i.file_size<=128*1024**2,'NATIVE_STORAGE_OR_SIZE')
            f.seek(i.header_offset)
            h=f.read(30)
            require(len(h)==30 and h[:4]==b'PK\x03\x04','ZIP_LOCAL_HEADER_INVALID')
            length,extra=struct.unpack_from('<HH',h,26)
            offset=i.header_offset+30+length+extra
            require(offset%16384==0,'NATIVE_ZIP_NOT_16K_ALIGNED')
            elf16(z.read(i),parts[1])
            libs.setdefault(parts[1],set()).add(parts[2])
        require(set(libs)==set(ABIS) and all(libs[a]==LIBS for a in ABIS),'NATIVE_INVENTORY_MISMATCH')
        return set(names)

def cmd(args, timeout=90, env=None):
    p=subprocess.run([str(v) for v in args],check=False,capture_output=True,
                     text=True,encoding='utf-8',errors='strict',timeout=timeout,env=env)
    require(p.returncode==0,'INSPECTION_COMMAND_FAILED')
    return p.stdout

def load_freeze(path,sha):
    x=read_pinned_json(path,sha)
    exact_keys(x,FREEZE_KEYS)
    require(x['schema']=='hd-m8-08a-pair-v1' and x['scope']=='synthetic-debug-only'
            and isinstance(x['track'],str) and x['track'] in PKGS,'UNSUPPORTED_SCOPE_OR_TRACK')
    for which in ('old','new'):
        a=x[which];exact_keys(a,ART_KEYS)
        require(a['package']==PKGS[x['track']],'WRONG_TRACK_PACKAGE')
        require(type(a['version_code']) is int and 1<=a['version_code']<=2147483647
                and isinstance(a['version_name'],str) and len(a['version_name'])>0,'VERSION_INVALID')
        require(all(pattern(a[k],64) for k in ('apk_sha256','signer_sha256','build_receipt_sha256')),
                'FREEZE_SHA256_MISSING')
        require(all(pattern(a[k],40) for k in ('source_commit','source_tree')),'FREEZE_GIT_ID_MISSING')
    return x

def validate_source_and_receipt(source,receipt_path,log_path,artifact,track):
    receipt=read_pinned_json(receipt_path,artifact['build_receipt_sha256'])
    exact_keys(receipt,RECEIPT_KEYS)
    require(receipt['schema']=='hd-m8-debug-build-v1' and receipt['track']==track
            and type(receipt['exit_code']) is int and receipt['exit_code']==0,'STRICT_BUILD_RECEIPT_REQUIRED')
    for key in ART_KEYS - {'build_receipt_sha256'}:
        require(type(receipt[key]) is type(artifact[key]) and receipt[key]==artifact[key],'RECEIPT_ARTIFACT_MISMATCH')
    argv=receipt['argv']
    require(type(argv) is list and all(isinstance(s,str) for s in argv),'BUILD_COMMAND_MISSING')
    required={'--offline','--dependency-verification','strict',':app:assembleDebug'}
    require(required<=set(argv) and argv.count('--offline')==1 and argv.count(':app:assembleDebug')==1
            and sum(s.startswith('--dependency-verification') for s in argv)==1
            and any(argv[i:i+2]==['--dependency-verification','strict'] for i in range(len(argv)))
            and not any(s.startswith(('--write-verification-metadata','--init-script','--build-file','--settings-file','--no-offline')) or s in ('-I','-b','-c') for s in argv),
            'STRICT_OFFLINE_BUILD_REQUIRED')
    props=[s for s in argv if s.startswith('-P')]
    expected_props=[] if track=='ordinary' else ['-P'+track+'=true']
    if track=='m7NativeLab':expected_props+=['-Pm7Lab=true']
    if '-Pkotlin.compiler.execution.strategy=in-process' in props:expected_props+=['-Pkotlin.compiler.execution.strategy=in-process']
    require(sorted(props)==sorted(expected_props),'WRONG_OR_EXTRA_BUILD_PROPERTIES')
    require(regular(log_path).stat().st_size<=64*1024**2,'BUILD_LOG_TOO_LARGE')
    log_raw=regular(log_path).read_bytes()
    require(pattern(receipt['build_log_sha256'],64) and hashlib.sha256(log_raw).hexdigest()==receipt['build_log_sha256'],
            'BUILD_LOG_HASH_MISMATCH')
    log=log_raw.decode('utf-8-sig')
    require(re.search(r'^BUILD SUCCESSFUL(?: in .*)?\s*$',log,re.M) is not None
            and re.search(r'^BUILD FAILED\b',log,re.M) is None,'BUILD_LOG_NOT_SUCCESSFUL')
    source=Path(source).resolve(strict=True)
    env={**os.environ,'GIT_OPTIONAL_LOCKS':'0'}
    def git(*args):
        return cmd(['git','-C',source,'-c','core.fsmonitor=false','-c','core.untrackedCache=false',*args],env=env)
    require(Path(git('rev-parse','--show-toplevel').strip()).resolve()==source,'SOURCE_ROOT_MISMATCH')
    require(git('rev-parse','HEAD').strip()==artifact['source_commit']
            and git('rev-parse','HEAD^{tree}').strip()==artifact['source_tree'],'SOURCE_FREEZE_MISMATCH')
    require(not git('status','--porcelain=v1','--untracked-files=all'),'SOURCE_NOT_CLEAN')
    require(not any(line and (line[0]=='S' or line[0].islower()) for line in git('ls-files','-v').splitlines()),
            'SOURCE_HIDDEN_INDEX_FLAGS')
    gradle=regular(source/'mobile/android/app/build.gradle').read_text(encoding='utf-8')
    # Limited to actual literal v3 style currently used; unknown source shape is not a pass.
    for pattern_,expected in [
        (r"^\s*applicationId '([^']+)'\s*$",'org.healthdesk.preview'),
        (r'^\s*versionCode\s+(\d+)\s*$',str(artifact['version_code'])),
        (r"^\s*versionName '([^']+)'\s*$",artifact['version_name']),
        (r'^\s*minSdk\s+(\d+)\s*$','36'),(r'^\s*targetSdk\s+(\d+)\s*$','36'),
        (r'^\s*compileSdk\s+(\d+)\s*$','36')]:
        require(re.findall(pattern_,gradle,re.M)==[expected],'SOURCE_GRADLE_METADATA_MISMATCH')

def inspect_apk(apk,artifact,track,java,sdk):
    apk=regular(apk)
    before=digest(apk)
    require(before==artifact['apk_sha256'],'ACTUAL_APK_DIGEST_MISMATCH')
    names=inspect_zip(apk)
    aapt=regular(sdk/('aapt.exe' if os.name=='nt' else 'aapt'))
    zipalign=regular(sdk/('zipalign.exe' if os.name=='nt' else 'zipalign'))
    signer=regular(sdk/'lib/apksigner.jar')
    def inspect(*args):
        return cmd([aapt,'dump',*args,apk] if args[0]!='xmltree' else [aapt,'dump','xmltree',apk,args[1]])
    sig=parse_signer(cmd([java,'-jar',signer,'verify','--verbose','--print-certs',
                          '--min-sdk-version','36','--max-sdk-version','36','-Werr',apk]))
    meta=parse_badging(inspect('badging'))
    require(sig==artifact['signer_sha256'],'FROZEN_SIGNER_MISMATCH')
    for key in ('package','version_code','version_name'):
        require(meta[key]==artifact[key],'FROZEN_APK_METADATA_MISMATCH')
    require(meta['min_sdk']==36 and meta['target_sdk']==36 and meta['abis']==ABIS,'APK_SDK_OR_ABI_MISMATCH')
    allowed=ordinary_permissions(artifact['package'])
    if track=='m4Lab':allowed|={'android.permission.INTERNET','android.permission.ACCESS_NETWORK_STATE','android.permission.NEARBY_WIFI_DEVICES'}
    if track=='m5Hc':allowed|={'android.permission.health.READ_WEIGHT','android.permission.health.READ_SLEEP','android.permission.health.READ_STEPS'}
    require(set(meta['permissions'])==allowed,'BADGING_PERMISSION_ALLOWLIST_MISMATCH')
    # Existing HealthDesk helper independently runs real aapt permissions + badging.
    verify_permissions(aapt,apk,artifact['package'],allowed)
    ids=parse_manifest(inspect('xmltree','AndroidManifest.xml'))
    table=inspect('--values','resources')
    for i,root in zip(ids,('full-backup-content','data-extraction-rules')):
        for filename in resource_paths(table,i):
            require(filename in names,'BACKUP_RESOURCE_NOT_IN_APK')
            verify_backup_rules(inspect('xmltree',filename),root)
    cmd([zipalign,'-c','-P','16','4',apk])
    require(digest(apk)==before,'APK_BYTES_CHANGED')
    meta.update(sha256=before,signer_sha256=sig,
                source_commit=artifact['source_commit'],source_tree=artifact['source_tree'],
                allow_backup=False,cleartext=False,backup_all_domains_excluded=True,
                debug=True,zip_elf16=True)
    return meta

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--freeze',required=True,type=Path)
    parser.add_argument('--freeze-sha256',required=True)
    parser.add_argument('--sdk-build-tools',required=True,type=Path)
    parser.add_argument('--java',required=True,type=Path)
    for role in ('old','new'):
        for field_ in ('apk','source','receipt','build-log'):
            parser.add_argument('--'+role+'-'+field_,required=True,type=Path)
    a=parser.parse_args()
    try:
        require(sys.flags.optimize==0,'OPTIMIZED_ASSERTIONS_UNSUPPORTED')
        f=load_freeze(a.freeze,a.freeze_sha256)
        sdk=a.sdk_build_tools.resolve(strict=True)
        props=regular(sdk/'source.properties').read_text(encoding='utf-8')
        require(re.findall(r'^Pkg\.Revision\s*=\s*(\S+)\s*$',props,re.M)==['36.0.0'],'OFFICIAL_BUILD_TOOLS_36_REQUIRED')
        java=regular(a.java)
        tool_hashes={'java':digest(java),'aapt':digest(sdk/('aapt.exe' if os.name=='nt' else 'aapt')),
                     'zipalign':digest(sdk/('zipalign.exe' if os.name=='nt' else 'zipalign')),
                     'apksigner_jar':digest(sdk/'lib/apksigner.jar')}
        meta=[]
        for role in ('old','new'):
            artifact=f[role]
            validate_source_and_receipt(getattr(a,role+'_source'),getattr(a,role+'_receipt'),
                                        getattr(a,role+'_build_log'),artifact,f['track'])
            meta.append(inspect_apk(getattr(a,role+'_apk'),artifact,f['track'],java,sdk))
        for role in ('old','new'):
            validate_source_and_receipt(getattr(a,role+'_source'),getattr(a,role+'_receipt'),
                                        getattr(a,role+'_build_log'),f[role],f['track'])
        errors=identity_errors(*meta)
        require(not errors,','.join(errors))
        # Re-read both artifacts after the complete pair inspection.
        require(digest(a.old_apk)==f['old']['apk_sha256'] and digest(a.new_apk)==f['new']['apk_sha256'],
                'PAIR_APK_BYTES_CHANGED')
        print(json.dumps({'status':'STATIC_PAIR_ELIGIBLE_ONLY','scope':f['scope'],'track':f['track'],
                          'approved_freeze_sha256':a.freeze_sha256,'inspection_tool_sha256':tool_hashes,
                          'old':meta[0],'new':meta[1],
                          'not_verified':['in-place upgrade','nonempty preservation','system signature evolution',
                                          'physical runtime','release']},sort_keys=True,indent=2))
        return 0
    except (ValueError,OSError,subprocess.SubprocessError,zipfile.BadZipFile,struct.error,KeyError,UnicodeError) as e:
        # Avoid echoing absolute local paths or arbitrary diagnostics into evidence.
        print(json.dumps({'status':'REJECTED','reason':str(e) if isinstance(e,Reject) else type(e).__name__},
                         sort_keys=True),file=sys.stderr)
        return 2

if __name__=='__main__':
    raise SystemExit(main())
