"""Test-only narrow PyNaCl API bridge to actual system libsodium; not production or Android JNA."""
import ctypes as C
import ctypes.util
import os
import sys
import types

class CryptoError(Exception):pass

library=ctypes.util.find_library("sodium")
if not library:raise RuntimeError("native libsodium unavailable")
lib=C.CDLL(library)
lib.sodium_init.restype=C.c_int
if lib.sodium_init()<0:raise RuntimeError("sodium initialization failed")
lib.sodium_version_string.restype=C.c_char_p
VERSION=lib.sodium_version_string().decode("ascii")
def constant(name,typ=C.c_size_t):
    f=getattr(lib,name);f.argtypes=[];f.restype=typ;return f()
PREFIX="crypto_secretstream_xchacha20poly1305_"
ABYTES=constant(PREFIX+"abytes")
HEADERBYTES=constant(PREFIX+"headerbytes")
KEYBYTES=constant(PREFIX+"keybytes")
STATEBYTES=constant(PREFIX+"statebytes")
TAG_FINAL=constant(PREFIX+"tag_final",C.c_ubyte)
TAG_MESSAGE=constant(PREFIX+"tag_message",C.c_ubyte)
ARGON2=constant("crypto_pwhash_alg_argon2id13",C.c_int)

def configure(name,*args):
    f=getattr(lib,name);f.argtypes=list(args);f.restype=C.c_int;return f
P=C.c_void_p;U=C.c_ulonglong;S=C.c_size_t;B=C.c_ubyte
pwhash=configure("crypto_pwhash",P,U,P,U,P,U,S,C.c_int)
init_push=configure(PREFIX+"init_push",P,P,P)
init_pull=configure(PREFIX+"init_pull",P,P,P)
push=configure(PREFIX+"push",P,P,C.POINTER(U),P,U,P,U,B)
pull=configure(PREFIX+"pull",P,P,C.POINTER(U),C.POINTER(B),P,U,P,U)

def check(result):
    if result!=0:raise CryptoError("native libsodium rejected fixture")

def derive(size,password,salt,ops,mem,alg):
    if (size,len(salt),ops,mem,alg)!=(32,16,3,67108864,ARGON2):
        raise ValueError("only frozen HDMB test KDF")
    result=C.create_string_buffer(size)
    try:
        check(pwhash(result,size,password,len(password),salt,ops,mem,alg))
        return result.raw
    finally:C.memset(result,0,size)

def state():return C.create_string_buffer(STATEBYTES)
def start_push(st,key):
    if len(key)!=KEYBYTES:raise ValueError("key")
    header=C.create_string_buffer(HEADERBYTES)
    check(init_push(st,header,key));return header.raw
def start_pull(st,header,key):
    if len(header)!=HEADERBYTES or len(key)!=KEYBYTES:raise ValueError("stream")
    check(init_pull(st,header,key))
def encrypt(st,data,aad,tag):
    out=C.create_string_buffer(len(data)+ABYTES);length=U(0)
    check(push(st,out,C.byref(length),data,len(data),aad,len(aad),tag))
    if length.value!=len(data)+ABYTES:raise CryptoError("unexpected ciphertext size")
    return out.raw
def decrypt(st,data,aad):
    if len(data)<=ABYTES:raise CryptoError("frame too short")
    out=C.create_string_buffer(len(data)-ABYTES);length=U(0);tag=B(0)
    check(pull(st,out,C.byref(length),C.byref(tag),data,len(data),aad,len(aad)))
    if length.value!=len(data)-ABYTES:raise CryptoError("unexpected plaintext size")
    return out.raw,tag.value

def install_for_frozen_reader():
    """Make only the exact frozen reader's imports available in this test process."""
    package=types.ModuleType("nacl");bindings=types.ModuleType("nacl.bindings")
    exceptions=types.ModuleType("nacl.exceptions");utils=types.ModuleType("nacl.utils")
    for name,value in {
        PREFIX+"TAG_FINAL":TAG_FINAL,PREFIX+"TAG_MESSAGE":TAG_MESSAGE,PREFIX+"ABYTES":ABYTES,
        PREFIX+"state":state,PREFIX+"init_push":start_push,PREFIX+"init_pull":start_pull,
        PREFIX+"push":encrypt,PREFIX+"pull":decrypt,
        "crypto_pwhash_alg":derive,"crypto_pwhash_ALG_ARGON2ID13":ARGON2}.items():
        setattr(bindings,name,value)
    exceptions.CryptoError=CryptoError;utils.random=os.urandom
    package.bindings=bindings;package.exceptions=exceptions;package.utils=utils
    sys.modules.update({"nacl":package,"nacl.bindings":bindings,"nacl.exceptions":exceptions,"nacl.utils":utils})
