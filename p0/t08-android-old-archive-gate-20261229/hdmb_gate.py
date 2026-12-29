"""Synthetic HDMB/1 rejection witnesses only. Never reads user archives or creates a new archive format."""
import argparse
import base64
import copy
import hashlib
import json
from pathlib import Path
import struct
import types
import unittest
from sodium_host_adapter import install_for_frozen_reader,VERSION,CryptoError

SCRIPT_BLOB="b4a9054964318c4aa95d00596071f0a6bfaefcc3"
ASSET_BLOB="5cf10ede8d609aa6e98d3d7d09efdf78d4dbe0ea"
NAMES=("nonempty-same-manifest","nonempty-consistent-manifest","unknown-scope-empty",
       "unknown-manifest-version","extra-authenticated-object")

def blob(data):
    return hashlib.sha1(b"blob "+str(len(data)).encode()+b"\0"+data).hexdigest()

def load_reader(root):
    root=Path(root)
    data=(root/"p0/verify_hdmb_m0.py").read_bytes()
    if blob(data)!=SCRIPT_BLOB:raise ValueError("wrong frozen reader")
    asset=(root/"mobile/android/app/src/androidTest/assets/m0.b64").read_bytes()
    if blob(asset)!=ASSET_BLOB:raise ValueError("wrong frozen reference")
    install_for_frozen_reader()
    reader=types.ModuleType("hdmb_frozen_reader")
    exec(compile(data,"verify_hdmb_m0.py","exec"),reader.__dict__)
    return reader

def canonical(value):return json.dumps(value,sort_keys=True,separators=(",",":")).encode()

def expected_parts(reader,name):
    if name not in NAMES:raise ValueError("unknown synthetic witness")
    manifest=copy.deepcopy(reader.MANIFEST)
    body=reader.BODY
    trailing=()
    if name.startswith("nonempty-"):
        body=b'{"schemaVersion":1,"records":[{"synthetic":"not-a-real-record"}]}'
        if name=="nonempty-consistent-manifest":
            manifest["objects"][0]["length"]=len(body)
            manifest["objects"][0]["sha256"]=hashlib.sha256(body).hexdigest()
    elif name=="unknown-scope-empty":manifest["scope"]="ordinary-only-not-registered"
    elif name=="unknown-manifest-version":manifest["schemaVersion"]=2
    elif name=="extra-authenticated-object":trailing=(b'{"synthetic":"unregistered-extra-frame"}',)
    encoded=canonical(manifest)
    parts=(struct.pack(">I",len(encoded))+encoded,body,*trailing)
    return tuple((part,reader.FINAL if i==len(parts)-1 else reader.MESSAGE) for i,part in enumerate(parts))

def case(reader,name):
    # Hard-coded synthetic negative examples; no arbitrary input payload/key/archive path.
    parts=expected_parts(reader,name)
    sodium=reader.sodium
    salt=reader.random(16)
    state=sodium.crypto_secretstream_xchacha20poly1305_state()
    stream=sodium.crypto_secretstream_xchacha20poly1305_init_push(state,reader.derive(reader.PASSWORD,salt))
    header=reader.FORMAT.pack(*reader.FIXED,salt,stream)
    frames=[]
    for i,(payload,tag) in enumerate(parts):
        length=struct.pack(">I",len(payload)+reader.ABYTES)
        cipher=sodium.crypto_secretstream_xchacha20poly1305_push(
            state,payload,header+struct.pack(">Q",i)+length,tag)
        frames.append(length+cipher)
    wire=header+b"".join(frames)
    if len(wire)>4096:raise ValueError("fixture exceeds old Android limit")
    return wire,parts

def authenticated(reader,wire):
    # Witness cryptographic validity and exact bytes, NOT a permissive portable archive reader.
    if not 99<=len(wire)<=4096:raise ValueError("fixture bound")
    header=wire[:reader.FORMAT.size]
    fields=reader.FORMAT.unpack(header)
    if fields[:5]!=reader.FIXED:raise ValueError("fixture header")
    sodium=reader.sodium
    state=sodium.crypto_secretstream_xchacha20poly1305_state()
    sodium.crypto_secretstream_xchacha20poly1305_init_pull(state,fields[6],reader.derive(reader.PASSWORD,fields[5]))
    pos=reader.FORMAT.size;parts=[]
    while pos<len(wire):
        length=wire[pos:pos+4]
        size=int.from_bytes(length,"big")
        pos+=4
        if len(length)!=4 or not reader.ABYTES<size<=len(wire)-pos:raise ValueError("frame bound")
        part,tag=sodium.crypto_secretstream_xchacha20poly1305_pull(
            state,wire[pos:pos+size],header+struct.pack(">Q",len(parts))+length)
        parts.append((part,tag));pos+=size
        if tag==reader.FINAL:
            if pos!=len(wire):raise ValueError("trailing frame")
            return tuple(parts)
        if tag!=reader.MESSAGE:raise ValueError("unexpected tag")
    raise ValueError("missing final frame")

def generate_assets(root,out):
    reader=load_reader(root)
    out=Path(out)
    out.mkdir(exist_ok=False)
    for name in NAMES:
        wire,expected=case(reader,name)
        if authenticated(reader,wire)!=expected:raise RuntimeError("fixture authenticator mismatch")
        try:reader.verify(wire)
        except ValueError:pass
        else:raise RuntimeError("old fixture reader accepted negative case")
        (out/(name+".b64")).write_bytes(base64.b64encode(wire)+b"\n")

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--frozen-root",required=True,type=Path)
    g=p.add_mutually_exclusive_group(required=True)
    g.add_argument("--generate-assets",type=Path)
    g.add_argument("--old-regression",action="store_true")
    a=p.parse_args()
    print("host native libsodium",VERSION,"through explicit ctypes adapter; not Android/PyNaCl",flush=True)
    if a.old_regression:
        reader=load_reader(a.frozen_root)
        result=unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(reader.HdmbTests))
        return 0 if result.wasSuccessful() else 1
    generate_assets(a.frozen_root,a.generate_assets)
    return 0
if __name__=="__main__":raise SystemExit(main())
