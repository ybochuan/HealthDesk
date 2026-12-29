"""Offline, staged H8 command planning and capture assembly. Never invokes commands."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
import types
import zipfile

CHECKER_SHA="fa0af4325ff78c3b823ef0408905204799e600971223373fc2cd7a81f3339c3b"
PLAN_SCHEMA="h8-offline-host-plan/v1"
REQUEST_SCHEMA="h8-offline-test-plan/v1"

def need(condition,reason):
    if not condition:raise ValueError(reason)

def load_checker(path):
    # Exact predecessor source, not an arbitrary plugin or command runner.
    data=Path(path).read_bytes()
    need(hashlib.sha256(data).hexdigest()==CHECKER_SHA,"wrong frozen checker")
    module=types.ModuleType("h8_frozen_evidence_checker")
    exec(compile(data,"h8_frozen_evidence_checker.py","exec"),module.__dict__)
    return module

def json_bytes(value):
    return (json.dumps(value,sort_keys=True,indent=2)+"\n").encode("utf-8")

def write_new(lane,name,value):
    # Exclusive creation: an issued test plan or capture is never overwritten.
    lane=Path(lane).absolute()
    need(lane.is_dir() and not lane.is_symlink(),"unsafe lane")
    with (lane/name).open("xb") as f:f.write(json_bytes(value))

def read_json(c,lane,name):
    return c.strict_json(c.read(lane,name))

def command(serial,arguments,output,**extra):
    return {"args":["adb","-s",serial,*arguments],"output":output,**extra}

def validate_serial_page(c,page,serial):
    need(type(page) is int and page in c.PAGES,"page lane")
    match=c.SERIAL.fullmatch(serial) if type(serial) is str else None
    need(match and 5554<=int(match[1])<=5598 and int(match[1])%2==0,"explicit emulator serial required")

def artifact_build(c,overlay,lane,page):
    # Offline proof: exact archived overlay bytes and separately provided build manifest.
    c.overlay_methods(overlay)
    value=read_json(c,lane,"build.json")
    c.keys(value,{"schema","source_commit","source_tree","overlay_sha256","page_size","image_package",
                  "image_revision","apk_sha256","signer_sha256"},"build manifest fields")
    need(value["schema"]=="h8-host-prep-build/v1" and value["source_commit"]==c.BASE
         and value["source_tree"]==c.TREE and value["overlay_sha256"]==c.OVERLAY_SHA
         and type(value["page_size"]) is int and value["page_size"]==page
         and value["image_package"]==f"system-images;android-36;{c.PAGES[page][2]};x86_64"
         and type(value["image_revision"]) is int and value["image_revision"]==7,"build manifest freeze")
    apk=c.map_hashes(value["apk_sha256"],c.APK)
    signer=c.map_hashes(value["signer_sha256"],c.APK)
    need(apk[c.APP]!=apk[c.TEST] and signer[c.APP]==signer[c.TEST],"APK identity pair")
    for package,name in c.APK.items():
        path=c.safe_file(lane,name,c.LIMIT_APK)
        need(c.file_hash(path)==apk[package],"build APK mismatch")
        with zipfile.ZipFile(path) as z:
            names=z.namelist()
            need(len(names)==len(set(names)) and {"AndroidManifest.xml","classes.dex"}<=set(names),"APK container shape")
        c.verify_signer(c.read(lane,c.SIGN[package]).decode("utf-8-sig"),signer[package])
    return value

def plan_value(c,overlay,lane,page,serial):
    validate_serial_page(c,page,serial)
    need(Path(lane).name==str(page),"new exact numeric evidence lane")
    build=artifact_build(c,overlay,lane,page)
    fixed_files={name:c.digest(c.read(lane,name)) for name in ("build.json",*c.SIGN.values())}
    return {"schema":PLAN_SCHEMA,"page":page,"serial":serial,"build":build,
            "fixed_file_sha256":fixed_files,"checker_sha256":CHECKER_SHA}

def load_plan(c,overlay,lane):
    value=read_json(c,lane,"plan.json")
    c.keys(value,{"schema","page","serial","build","fixed_file_sha256","checker_sha256"},"plan fields")
    need(value==plan_value(c,overlay,lane,value["page"],value["serial"]),"plan or artifact changed")
    return value

def name_command(value,phase):
    return {"status":"NAME_PROBE_ONLY_NOT_EXECUTED",
            "commands":[command(value["serial"],["emu","avd","name"],f"{phase}-name.log")]}

def prepare(c,overlay,lane,page,serial):
    value=plan_value(c,overlay,lane,page,serial)
    expected={"build.json",*c.APK.values(),*c.SIGN.values()}
    need({f.name for f in Path(lane).iterdir()}==expected,"prepare requires new isolated lane with only build artifacts")
    write_new(lane,"plan.json",value)
    return name_command(value,"before")

def guarded_phase(c,overlay,lane,phase):
    need(phase in ("before","after"),"phase")
    value=load_plan(c,overlay,lane)
    if phase=="after":load_test_request(c,overlay,lane,value)
    else:need(not (Path(lane)/"test-plan.json").exists(),"before plan already consumed")
    return value

def name_plan(c,overlay,lane,phase):
    value=guarded_phase(c,overlay,lane,phase)
    return name_command(value,phase)

def check_exits(c,lane,file,names):
    values=read_json(c,lane,file)
    c.keys(values,names,"exit evidence exact coverage")
    need(all(type(v) is int and v==0 for v in values.values()),"command exit failure")

def read_text(c,lane,name):
    return c.read(lane,name).decode("utf-8-sig")

def check_name(c,lane,value,phase):
    name=f"{phase}-name.log"
    check_exits(c,lane,f"{phase}-name-exit.json",{name})
    lines=read_text(c,lane,name).splitlines()
    need(lines in ([c.PAGES[value["page"]][0]],[c.PAGES[value["page"]][0],"OK"]),"wrong dedicated guest name")
    return lines[0]

def observation_commands(c,value,phase):
    serial=value["serial"]
    properties={"guest_name":"ro.boot.qemu.avd_name","sdk":"ro.build.version.sdk","hardware":"ro.hardware",
                "abi":"ro.product.cpu.abi","model":"ro.product.model","boot_complete":"sys.boot_completed"}
    if value["page"]==16384:properties.update(linker_compat="bionic.linker.16kb.app_compat.enabled",
                                             pm_compat_disabled="pm.16kb.app_compat.disabled")
    commands=[command(serial,["shell","getprop",prop],f"{phase}-{name}.log") for name,prop in properties.items()]
    commands.extend((
        command(serial,["shell","getconf","PAGE_SIZE"],f"{phase}-page.log"),
        command(serial,["shell","settings","get","global","airplane_mode_on"],f"{phase}-airplane.log"),
        command(serial,["shell","cat","/proc/sys/kernel/random/boot_id"],f"{phase}-boot_id.log"),
        command(serial,["shell","dumpsys","package",c.APP],f"{phase}-permissions.log"),
        command(serial,["shell","pm","path",c.APP],f"{phase}-app-path.log"),
        command(serial,["shell","pm","path",c.TEST],f"{phase}-test-path.log"),
    ))
    return commands

def observation_plan(c,overlay,lane,phase):
    value=guarded_phase(c,overlay,lane,phase)
    check_name(c,lane,value,phase)
    return {"status":"READ_ONLY_OBSERVATIONS_NOT_EXECUTED","commands":observation_commands(c,value,phase)}

def permissions(c,text):
    need(re.findall(r"(?m)^\s*Package \[([^\]]+)\] \(",text)==[c.APP],"unexpected package dump")
    need(re.findall(r"(?m)^\s*User (\d+):",text)==["0"],"unexpected device users")
    for name in c.PERMISSIONS:
        pattern=r"(?m)^\s*android\.permission\.health\."+name+r": granted=(true|false),[^\r\n]*$"
        need(re.findall(pattern,text)==["false"],"all three runtime permission denials must be observed")
    return dict(c.PERMISSIONS)

def package_path(c,lane,phase,alias,package):
    # Narrow package base APK only; never pull arbitrary private files or split paths.
    out=read_text(c,lane,f"{phase}-{alias}-path.log").splitlines()
    pattern=r"package:(/data/app/(?:~~[A-Za-z0-9_+=-]+/)?"+re.escape(package)+r"-[A-Za-z0-9_+=-]+/base\.apk)"
    m=re.fullmatch(pattern,out[0]) if len(out)==1 else None
    need(m is not None,"unexpected package base path")
    return m[1]

def observations(c,lane,value,phase):
    page=value["page"]
    cmds=observation_commands(c,value,phase)
    check_exits(c,lane,f"{phase}-observations-exit.json",{x["output"] for x in cmds})
    identity={"name":check_name(c,lane,value,phase)}
    props=("guest_name","sdk","hardware","abi","model","boot_complete","page","airplane","boot_id")
    if page==16384:props+=("linker_compat","pm_compat_disabled")
    for name in props:
        raw=read_text(c,lane,f"{phase}-{name}.log")
        lines=raw.splitlines()
        need(len(lines)==1,"ambiguous observation output")
        identity[name]=lines[0]
    perm=permissions(c,read_text(c,lane,f"{phase}-permissions.log"))
    paths={alias:package_path(c,lane,phase,alias,pkg) for alias,pkg in (("app",c.APP),("test",c.TEST))}
    # Validate identity and denials *before* authorizing the read-only pull plan.
    # The exact locally sealed APK hash is a placeholder for this initial state-only check;
    # it is not treated as installed until before/after APK copies are independently hashed.
    provisional={"serial":value["serial"],"identity":identity,"health_permissions":perm,
                 "installed_apk_sha256":value["build"]["apk_sha256"]}
    c.validate_state(provisional,page,value["build"]["apk_sha256"])
    return provisional,paths

def pull_commands(serial,phase,paths):
    return [command(serial,["pull",path,f"{phase}-{alias}-installed.apk"],f"{phase}-{alias}-pull.log")
            for alias,path in paths.items()]

def pull_plan(c,overlay,lane,phase):
    value=guarded_phase(c,overlay,lane,phase)
    _,paths=observations(c,lane,value,phase)
    return {"status":"PACKAGE_BASE_APK_READS_NOT_EXECUTED","commands":pull_commands(value["serial"],phase,paths)}

def observed_state(c,lane,value,phase):
    state,paths=observations(c,lane,value,phase)
    pullnames={f"{phase}-{alias}-pull.log" for alias in paths}
    check_exits(c,lane,f"{phase}-pull-exit.json",pullnames)
    for name in pullnames:c.read(lane,name) # require nonempty archived output
    state["installed_apk_sha256"]={
        pkg:c.file_hash(c.safe_file(lane,f"{phase}-{alias}-installed.apk",c.LIMIT_APK))
        for alias,pkg in (("app",c.APP),("test",c.TEST))}
    c.validate_state(state,value["page"],value["build"]["apk_sha256"])
    return state,paths

def input_hashes(c,lane,value,phase):
    names={x["output"] for x in observation_commands(c,value,phase)}
    names.update({f"{phase}-name.log",f"{phase}-name-exit.json",f"{phase}-observations-exit.json",
                  f"{phase}-pull-exit.json",f"{phase}-app-pull.log",f"{phase}-test-pull.log"})
    result={n:c.digest(c.read(lane,n)) for n in names}
    for alias in ("app","test"):
        name=f"{phase}-{alias}-installed.apk"
        result[name]=c.file_hash(c.safe_file(lane,name,c.LIMIT_APK))
    return result

def test_request(c,lane,value):
    before,paths=observed_state(c,lane,value,"before")
    return {"schema":REQUEST_SCHEMA,"operator_confirmed_isolated_fixture":True,
            "plan_sha256":c.digest(c.read(lane,"plan.json")),"before_sha256":input_hashes(c,lane,value,"before"),
            "before":before,"before_package_paths":paths,
            "commands":[command(value["serial"],c.COMMAND,"instrumentation.log")]}

def test_plan(c,overlay,lane,authorized):
    need(authorized is True,"explicit isolated fixture confirmation required")
    value=guarded_phase(c,overlay,lane,"before")
    request=test_request(c,lane,value)
    write_new(lane,"test-plan.json",request)
    return {"status":"TEST_COMMAND_PREPARED_NOT_EXECUTED","commands":request["commands"]}

def load_test_request(c,overlay,lane,value=None):
    if value is None:value=load_plan(c,overlay,lane)
    saved=read_json(c,lane,"test-plan.json")
    need(saved==test_request(c,lane,value),"test plan or before evidence changed")
    return saved

def finalize(c,overlay,lane):
    value=load_plan(c,overlay,lane)
    request=load_test_request(c,overlay,lane,value)
    after,paths=observed_state(c,lane,value,"after")
    need(after==request["before"] and paths==request["before_package_paths"],"after boot/package/permissions changed")
    check_exits(c,lane,"instrumentation-exit.json",{"instrumentation.log"})
    logs={name:c.digest(c.read(lane,name)) for name in c.LOGS}
    observed=c.verify_transcript(read_text(c,lane,"instrumentation.log"),c.overlay_methods(overlay))
    build=value["build"]
    capture={"schema":"h8-native-evidence/v1",
             **{k:build[k] for k in ("source_commit","source_tree","overlay_sha256","page_size","image_package",
                    "image_revision","apk_sha256","signer_sha256")},
             "before":request["before"],"after":after,"command":c.COMMAND,"exit_code":0,"log_sha256":logs}
    write_new(lane,"capture.json",capture)
    # Reuse exact predecessor for independent one-lane consistency recheck.
    c.verify_lane(Path(lane).parent,value["page"],c.overlay_methods(overlay))
    return {"status":"CAPTURE_ASSEMBLED_NOT_ATTESTED","observed_count":len(observed),
            "capture_sha256":c.digest(c.read(lane,"capture.json"))}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--checker",required=True,type=Path)
    parser.add_argument("--overlay-root",required=True,type=Path)
    parser.add_argument("--lane",required=True,type=Path)
    sub=parser.add_subparsers(dest="action",required=True)
    prep=sub.add_parser("prepare");prep.add_argument("--page",required=True,type=int);prep.add_argument("--serial",required=True)
    for action in ("name","observe","pull"):
        x=sub.add_parser(action);x.add_argument("--phase",required=True,choices=("before","after"))
    test=sub.add_parser("test-plan");test.add_argument("--confirm-isolated-fixture",action="store_true")
    sub.add_parser("finalize")
    args=parser.parse_args()
    try:
        c=load_checker(args.checker);base=(c,args.overlay_root,args.lane)
        if args.action=="prepare":value=prepare(*base,args.page,args.serial)
        elif args.action=="name":value=name_plan(*base,args.phase)
        elif args.action=="observe":value=observation_plan(*base,args.phase)
        elif args.action=="pull":value=pull_plan(*base,args.phase)
        elif args.action=="test-plan":value=test_plan(*base,args.confirm_isolated_fixture)
        else:value=finalize(*base)
    except (OSError,ValueError,TypeError,KeyError,UnicodeError,zipfile.BadZipFile) as exc:
        print(json.dumps({"status":"BLOCKED","reason_type":type(exc).__name__}))
        return 1
    print(json.dumps(value,sort_keys=True,indent=2));return 0

if __name__=="__main__":sys.exit(main())
