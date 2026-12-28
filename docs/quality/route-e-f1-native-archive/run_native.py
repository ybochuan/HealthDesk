#!/usr/bin/env python3
"""F1 preflight and isolated native tests. Never writes the source checkout."""
import argparse, hashlib, json, os, pathlib, shutil, subprocess, sys, tarfile, tempfile, tomllib

HERE=pathlib.Path(__file__).resolve().parent
MANIFEST=json.loads((HERE/"frozen-sources.json").read_text(encoding="utf-8"))
COMMIT=MANIFEST["sourceCommit"]
PARENT_LOCK="98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79"
SLICE_LOCK="3dc90b1604e83193da64eecbbfde387f8c578f3ceac233105b3a35bb85f20966"
SLICE_LIB="c42a0bc1638b3e03dcde03bb153a5b8f50f2209cb869e37ce86f72c630fda01e"
SLICE_TEST="bd6f289428b4ae46046418d1bf5bfbd8d79c867b6a46e13430e68c46e8eb3778"
TOOL={"rustc":"f7e796f38a878f4be6f05a8cea03f77e5eee535c0a0746589d6f93d1a534526b",
      "cargo":"94932ba64f36893d35c9045b92e0e2412dd99f2d088af9398e5e44bbb347278b"}
def require(ok,msg):
    if not ok:raise ValueError(msg)
def digest(data):return hashlib.sha256(data).hexdigest()
def git_blob(data):return hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()
def read_regular(root,p):
    path=root/p
    require(path.is_file() and not path.is_symlink() and path.resolve().is_relative_to(root.resolve()),"nonregular file "+p)
    return path.read_bytes()
def source_reader(args):
    if args.source_repo:
        repo=args.source_repo.resolve()
        def read(p):
            return subprocess.check_output(["git","-C",str(repo),"show",COMMIT+":"+p])
        return read
    root=args.source_root.resolve()
    return lambda p:read_regular(root,p)
def frozen(read):
    result={}
    for spec in MANIFEST["files"]:
        p=spec["path"];data=read(p)
        require(len(data)==spec["size"] and digest(data)==spec["sha256"] and git_blob(data)==spec["git_blob"],"frozen input differs: "+p)
        result[p]=data
    return result
def make_slice(src):
    slices={}
    for spec in MANIFEST["slices"]:
        raw=src[spec["path"]].decode("utf-8").split("\n")
        b=("\n".join(raw[spec["start"]-1:spec["end"]])+"\n").encode()
        require(digest(b)==spec["sha256"],"source slice differs: "+spec["name"])
        slices[spec["name"]]=b.decode()
    def join(*names):return "\n".join(slices[n] for n in names)
    raw=("#![allow(dead_code)]\nuse rusqlite::{params,Connection,OpenFlags};\n"
         "use std::{fs,path::{Path,PathBuf}};\nuse serde::{Serialize,Deserialize};\n"
         "use sha2::{Digest,Sha256};\nuse crate::error_codes as ec;\nmod error_codes;\n"
        +join("lib-result-storage","lib-id-pass","lib-discard-created","lib-encrypted-db","lib-schema-objects","lib-regular-path")
        +"\nmod legacy_scope {\nuse crate::{error_codes as ec, Result, Storage};\nuse rusqlite::Connection;\n"
        +join("scope-reserve","scope-header","scope-layout")+"}\nmod legacy_intent {\nuse crate::{error_codes as ec, Result};\n"
        +join("scope-bad","scope-intent")+"}\n"
        +join("ledger-ddl","ledger-origin","ledger-names","r3-denied","r3-hash","r3-historical")
        +"\n#[cfg(test)] mod tests;\n").encode()
    require(digest(raw)==SLICE_LIB,"generated native source does not match tested slice")
    return raw
def repo_lock_check(src):
    old=src["p1/core/Cargo.lock"]
    require(digest(old)==PARENT_LOCK,"parent lock differs")
    lock=read_regular(HERE,"Cargo.lock")
    require(digest(lock)==SLICE_LOCK,"slice lock differs")
    orig={(x["name"],x["version"]):(x.get("source"),x.get("checksum")) for x in tomllib.loads(old.decode())["package"]}
    packages=[x for x in tomllib.loads(lock.decode())["package"] if x["name"]!="healthdesk-f1-native-slice"]
    require(len(packages)==37 and all(orig.get((x["name"],x["version"]))==(x.get("source"),x.get("checksum")) and x.get("checksum") for x in packages),"slice lock must be exact parent subset")
    return packages
def verify_vendor(root):
    items=json.loads((HERE/"dependencies.json").read_text(encoding="utf-8"))
    allowed={x["name"]+"-"+x["version"] for x in items}
    actual={x.name for x in (root/"vendor").iterdir()}
    require(actual==allowed and len(items)==40,"vendor not the exact reviewed closure")
    for i in items:
        key=i["name"]+"-"+i["version"];archive=read_regular(root,"crates/"+key+".crate")
        require(digest(archive)==i["sha"],"unverified crate "+key)
        target=(root/"vendor"/key).resolve()
        manifest=json.loads(read_regular(target,".cargo-checksum.json"))
        require(manifest["package"]==i["sha"],"vendor package checksum mismatch "+key)
        found={}
        with tarfile.open(root/"crates"/(key+".crate"),"r:gz") as t:
            for entry in t:
                p=pathlib.PurePosixPath(entry.name)
                require(p.parts[0]==key and ".." not in p.parts and not p.is_absolute(),"unsafe crate entry")
                if entry.isdir():continue
                require(entry.isfile() and len(p.parts)>1,"unsupported crate entry")
                rel=str(pathlib.PurePosixPath(*p.parts[1:]))
                member=t.extractfile(entry);require(member is not None,"missing crate bytes")
                data=member.read();h=digest(data)
                require(digest(read_regular(target,rel))==h,"vendor bytes differ "+key+"/"+rel)
                found[rel]=h
        actual_files={p.relative_to(target).as_posix() for p in target.rglob("*") if p.is_file()}
        require(found==manifest["files"] and actual_files==set(found)|{".cargo-checksum.json"},"vendor file set differs "+key)
    return len(items)
def verify_tool_payload(bin_dir):
    root=bin_dir.parent.parent;prefix=bin_dir.parent.resolve()
    manifest=read_regular(root,"stable.toml")
    require(digest(manifest)=="b750ac42a1da37e4f7cb272b27926dccfd7832a5c502ec5706a4bb9c6e1f441f","official Rust manifest differs")
    data=tomllib.loads(manifest.decode());require(data["date"]=="2026-12-24","Rust date differs")
    target="x86_64-unknown-linux-gnu"
    components={"rustc":("rustc","e4b015cbd2cc8abd44ab79e97f813e9f6053069ef1cb3093829d2f25e1a6baed"),
        "cargo":("cargo","3e345d27736d3fd84da125f6d9023c493bceaa3a8a6d5007cb3988a28fbca20e"),
        "rust-std":("rust-std-"+target,"6114df92459b012144a6cdefd7779549344a115cb145d55541a51cba7719b3b4")}
    count=0
    for package,(component,sha) in components.items():
        record=data["pkg"][package]["target"][target]
        require(record["xz_hash"]==sha and "1.101.0-" in record["xz_url"],"Rust component lock differs")
        name=record["xz_url"].split("/")[-1]
        require(digest(read_regular(root,name))==sha,"Rust archive hash differs")
        with tarfile.open(root/name,"r:xz") as archive:
            for entry in archive:
                parts=pathlib.PurePosixPath(entry.name).parts
                if len(parts)<4 or parts[1]!=component or parts[2] not in ("bin","lib","libexec") or not entry.isfile():continue
                require(".." not in parts,"unsafe tool path")
                src=archive.extractfile(entry);require(src is not None,"missing tool bytes")
                require(digest(src.read())==digest(read_regular(prefix,str(pathlib.PurePosixPath(*parts[2:])))),"installed Rust payload differs")
                count+=1
    require(count==87,"installed Rust payload count differs")
def tool_check(bin_dir,exact=True):
    if exact:verify_tool_payload(bin_dir)
    suffix=".exe" if os.name=="nt" else ""
    tools={}
    for name in TOOL:
        p=(bin_dir/(name+suffix)).resolve()
        require(p.is_file(),"tool unavailable: "+name)
        if exact:require(os.name!="nt" and digest(p.read_bytes())==TOOL[name],"unreviewed slice tool payload "+name)
        tools[name]=p
    return tools
def clean_env(tools,cargo_home,target):
    env=os.environ.copy()
    for k in list(env):
        if k in ("RUSTFLAGS","RUSTDOCFLAGS","CARGO_ENCODED_RUSTFLAGS","RUSTC_WRAPPER","RUSTC_WORKSPACE_WRAPPER","RUSTUP_TOOLCHAIN") or k.startswith(("OPENSSL_","SQLCIPHER_","LIBSQLITE3_","PKG_CONFIG_","CARGO_TARGET_","CARGO_BUILD_")):
            env.pop(k,None)
    env.update(RUSTC=str(tools["rustc"]),CARGO_HOME=str(cargo_home),CARGO_TARGET_DIR=str(target),CARGO_NET_OFFLINE="true")
    env["PATH"]=str(tools["cargo"].parent)+os.pathsep+env["PATH"]
    return env
def run_logged(cmd,cwd,env,output):
    with output.open("xb") as log:
        rc=subprocess.run(cmd,cwd=cwd,env=env,stdout=log,stderr=subprocess.STDOUT).returncode
    raw=output.read_bytes()
    print(raw.decode("utf-8",errors="replace")[-8000:])
    return rc,raw
def available_core_linux():
    if not sys.platform.startswith("linux"):return []
    return [p for p in ("gtk+-3.0","webkit2gtk-4.1","libsoup-3.0","javascriptcoregtk-4.1")
            if not shutil.which("pkg-config") or subprocess.run(["pkg-config","--exists",p]).returncode!=0]
def run_slice(args,src,output):
    require(args.tool_bin and args.vendor_root,"slice requires exact tool bin and verified vendor root")
    tools=tool_check(args.tool_bin.resolve())
    require(verify_vendor(args.vendor_root.resolve())==40,"vendor incomplete")
    packages=repo_lock_check(src)
    native=make_slice(src)
    tests=read_regular(HERE,"slice_tests.rs")
    require(digest(tests)==SLICE_TEST,"slice tests differ from reviewed run")
    with tempfile.TemporaryDirectory(prefix="hd-f1-native-slice-") as t:
        root=pathlib.Path(t);(root/"src").mkdir();(root/".cargo").mkdir()
        (root/"src/lib.rs").write_bytes(native);(root/"src/error_codes.rs").write_bytes(src["p1/core/src/error_codes.rs"])
        (root/"src/tests.rs").write_bytes(tests)
        for p in ("Cargo.toml","Cargo.lock"):(root/p).write_bytes(read_regular(HERE,p))
        directory=(args.vendor_root.resolve()/"vendor").as_posix()
        (root/".cargo/config.toml").write_text('[source.crates-io]\nreplace-with = "verified-parent-lock"\n[source.verified-parent-lock]\ndirectory = '+json.dumps(directory)+'\n[net]\noffline = true\n')
        home=root/"cargo-home";target=root/"target";home.mkdir();target.mkdir()
        env=clean_env(tools,home,target)
        cmd=[str(tools["cargo"]),"test","--offline","--locked","-j","4","--lib","--","--test-threads=1","--nocapture"]
        rc,raw=run_logged(cmd,root,env,output/"slice.log")
        require(digest((root/"Cargo.lock").read_bytes())==SLICE_LOCK,"slice lock changed")
        native_archives={}
        for name in ("libsqlcipher.a","libcrypto.a","libssl.a"):
            paths=list(target.rglob(name));require(len(paths)==1 or rc!=0,"native bundled archive missing or ambiguous")
            if len(paths)==1:native_archives[name]=digest(paths[0].read_bytes())
        passed=rc==0 and b"5 passed; 0 failed; 0 ignored" in raw and b"bundled native cipher_version=" in raw and len(native_archives)==3
        evidence={"source":COMMIT,"kind":"RUST_SOURCE_SLICE_NATIVE_SQLCIPHER","actualTests":5 if passed else None,
                  "lockedPackages":len(packages),"exit":rc,"result":"PASS_NATIVE_SLICE_ONLY" if passed else "FAILED",
                  "logSha256":digest(raw),"nativeArchives":native_archives,"fullCore":False}
        (output/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
        return 0 if passed else 1
def run_full(args,src,output):
    require(args.source_repo and args.tool_bin and args.cargo_home,"full native test needs exact Git repository, tools and dedicated offline Cargo home")
    missing=available_core_linux()
    require(not missing,"complete Core host dependencies missing: "+", ".join(missing))
    tools=tool_check(args.tool_bin.resolve(),exact=False)
    require(args.cargo_home.resolve().is_dir(),"dedicated offline Cargo cache unavailable")
    with tempfile.TemporaryDirectory(prefix="hd-f1-full-core-only-") as t:
        root=pathlib.Path(t)
        # Read only a tracked snapshot. Never run tests in the user's checkout.
        p=subprocess.Popen(["git","-C",str(args.source_repo.resolve()),"archive",COMMIT],stdout=subprocess.PIPE)
        try:
            with tarfile.open(fileobj=p.stdout,mode="r|*") as archive:archive.extractall(path=root,filter="data")
        finally:
            p.stdout.close();require(p.wait()==0,"exact Git archive failed")
        frozen(lambda p:read_regular(root,p))
        core=root/"p1/core";lib=core/"src/lib.rs"
        base=lib.read_bytes()
        marker=b'\n#[cfg(test)]\n#[path = "f1_native_archive_tests.rs"]\nmod f1_native_archive_gate;\n'
        require(marker not in base,"unexpected test module already exists")
        (core/"src/f1_native_archive_tests.rs").write_bytes(read_regular(HERE,"native_archive_tests.rs"))
        lib.write_bytes(base+marker)
        env=clean_env(tools,args.cargo_home.resolve(),root/"target-isolated")
        cmd=[str(tools["cargo"]),"test","--locked","--offline","--no-default-features","--features","rusqlite/hooks","--lib","f1_native_archive_gate::","--","--test-threads=1","--nocapture"]
        rc,raw=run_logged(cmd,core,env,output/"full-core.log")
        require(lib.read_bytes()==base+marker,"copy's production lib changed unexpectedly")
        require(digest((core/"Cargo.lock").read_bytes())==PARENT_LOCK,"original Core dependency lock changed")
        passed=rc==0 and b"3 passed; 0 failed; 0 ignored" in raw
        evidence={"source":COMMIT,"kind":"ISOLATED_FULL_CORE_TEST_ONLY","exit":rc,"result":"PASS_FULL_CORE_SYNTHETIC_ONLY" if passed else "FAILED",
                  "actualTests":3 if passed else None,"logSha256":digest(raw),"device":False,"production":False}
        (output/"evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
        return 0 if passed else 1
def main():
    p=argparse.ArgumentParser(description=__doc__)
    src=p.add_mutually_exclusive_group(required=True);src.add_argument("--source-repo",type=pathlib.Path);src.add_argument("--source-root",type=pathlib.Path)
    p.add_argument("--mode",choices=("preflight","slice","full-core"),default="preflight")
    p.add_argument("--tool-bin",type=pathlib.Path);p.add_argument("--vendor-root",type=pathlib.Path)
    p.add_argument("--cargo-home",type=pathlib.Path);p.add_argument("--out",type=pathlib.Path)
    a=p.parse_args()
    data=frozen(source_reader(a));make_slice(data);repo_lock_check(data)
    print(json.dumps({"source":COMMIT,"verifiedFiles":len(data),"verifiedSlices":len(MANIFEST["slices"]),
        "pathCargo":shutil.which("cargo") is not None,"coreLinuxMissing":available_core_linux(),"mode":a.mode}))
    if a.mode=="preflight":return 0
    require(a.out is not None,"native modes require a new explicit evidence directory")
    output=a.out.resolve();output.mkdir(parents=True,exist_ok=False)
    if a.mode=="slice":return run_slice(a,data,output)
    return run_full(a,data,output)
if __name__=="__main__":
    try:sys.exit(main())
    except (ValueError,FileNotFoundError,subprocess.CalledProcessError,tarfile.TarError) as e:
        print("BLOCKED_OR_FAILED:",str(e),file=sys.stderr);sys.exit(1)
