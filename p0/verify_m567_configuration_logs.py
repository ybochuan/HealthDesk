import sys,re,json,hashlib,itertools
from pathlib import Path
d=Path(sys.argv[1]);report=[]
positive={'ordinary':True,'m4':False,'m5-synthetic':False,'m5-readiness':False,'m5-hc':False,'m6':False,'m7':False}
negative={f'reject-{a}-{b}':'Android application experiments are mutually exclusive' for a,b in itertools.combinations(('m4Lab','m5Lab','m5Readiness','m5Hc','m6Lab','m7NativeLab'),2)}
negative.update({'reject-m7-without-module':'M7 native fixture requires m7Lab','reject-readiness-abi-unbound':'Only an explicit readiness ABI may be selected','reject-readiness-abi-invalid':'Only an explicit readiness ABI may be selected'})
def check(name,good,release=None,pattern=None):
 log=d/(name+'.log');t=log.read_text(encoding='utf-8-sig',errors='strict');e=int((d/(name+'-exit.txt')).read_text(encoding='utf-8-sig').strip())
 if good:
  assert e==0 and 'BUILD SUCCESSFUL' in t and bool(re.search(r'(?m)^assembleRelease(?:[ \t]|$)',t))==release and re.search(r'(?m)^assembleDebug(?:[ \t]|$)',t),name
 else:assert e!=0 and pattern in t and 'BUILD FAILED' in t,name
 report.append({'name':name,'actual_exit':e,'expected_success':good,'sha256':hashlib.sha256(log.read_bytes()).hexdigest()})
for name,r in positive.items():check('matrix-'+name,True,r)
for name,r in negative.items():check(name,False,pattern=r)
j={'status':'PASS','positive':len(positive),'negative':len(negative),'source':'cf7d6b142590347fc516cceff0432e5660388d1e','matrix_wrapper_exit':1,'wrapper_note':'Last expected negative Gradle exit propagated by wrapper; independently validated all 25 exact logs and exit files here.','cases':report}
print(json.dumps(j,indent=2))
print('PASS actual configuration gates 7/7 + 18/18; independent aggregate exit=0')
