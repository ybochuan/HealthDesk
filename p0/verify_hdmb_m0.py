"""HDMB/1 synthetic wire exercise only. No files, real records, or device credentials."""
import hashlib
import json
import struct
import unittest

from nacl import bindings as sodium
from nacl.exceptions import CryptoError
from nacl.utils import random

FORMAT = struct.Struct(">4sHHII16s24s")
FIXED = (b"HDMB", 1, 1, 3, 67108864)
FINAL = sodium.crypto_secretstream_xchacha20poly1305_TAG_FINAL
MESSAGE = sodium.crypto_secretstream_xchacha20poly1305_TAG_MESSAGE
ABYTES = sodium.crypto_secretstream_xchacha20poly1305_ABYTES
PASSWORD = "synthetic-only-合成".encode()
BODY = b'{"schemaVersion":1,"records":[]}'
MANIFEST = {
    "schemaVersion": 1, "snapshotId": "m0-synthetic",
    "createdUtc": "2026-12-26T00:00:00.000Z", "scope": "single-space-fixture",
    "objects": [{"id": "one", "type": "fixture", "version": 1,
                 "length": len(BODY), "sha256": hashlib.sha256(BODY).hexdigest()}],
}


def derive(password, salt):
    return sodium.crypto_pwhash_alg(32, password, salt, *FIXED[3:], sodium.crypto_pwhash_ALG_ARGON2ID13)


def encode():
    salt = random(16)
    state = sodium.crypto_secretstream_xchacha20poly1305_state()
    stream = sodium.crypto_secretstream_xchacha20poly1305_init_push(state, derive(PASSWORD, salt))
    header = FORMAT.pack(*FIXED, salt, stream)
    manifest = json.dumps(MANIFEST, sort_keys=True, separators=(",", ":")).encode()
    frames = []
    for i, data in enumerate((struct.pack(">I", len(manifest)) + manifest, BODY)):
        length = struct.pack(">I", len(data) + ABYTES)
        aad = header + struct.pack(">Q", i) + length
        cipher = sodium.crypto_secretstream_xchacha20poly1305_push(
            state, data, aad, FINAL if i else MESSAGE)
        frames.append(length + cipher)
    return header, *frames


def require(valid):
    if not valid:
        raise ValueError("invalid fixture")


def verify(wire, password=PASSWORD):
    # This reader accepts only the exact synthetic manifest and payload.
    require(FORMAT.size < len(wire) <= 512 * 1024 * 1024)
    header = wire[:FORMAT.size]
    fields = FORMAT.unpack(header)
    require(fields[:5] == FIXED)
    state = sodium.crypto_secretstream_xchacha20poly1305_state()
    sodium.crypto_secretstream_xchacha20poly1305_init_pull(
        state, fields[6], derive(password, fields[5]))
    pos, index = FORMAT.size, 0
    plain = bytearray()
    while True:
        length = wire[pos:pos+4]
        size = int.from_bytes(length, "big")
        pos += 4
        require(ABYTES < size <= 65536 + ABYTES and pos + size <= len(wire))
        aad = header + struct.pack(">Q", index) + length
        part, tag = sodium.crypto_secretstream_xchacha20poly1305_pull(
            state, wire[pos:pos+size], aad)
        plain.extend(part)
        pos += size
        index += 1
        if tag == FINAL:
            require(pos == len(wire))
            break
        require(tag == MESSAGE)
    count = int.from_bytes(plain[:4], "big")
    require(0 < count <= 1048576)
    expected = json.dumps(MANIFEST, sort_keys=True, separators=(",", ":")).encode()
    require(plain[4:4+count] == expected and plain[4+count:] == BODY)


class HdmbTests(unittest.TestCase):
    def test_round_trip(self):
        wire = b"".join(encode())
        verify(wire)
        self.assertNotEqual(wire, b"".join(encode()))
        with self.assertRaises(CryptoError):
            verify(wire, b"wrong")

    def test_invalid(self):
        head, first, final = encode()
        wire = head + first + final
        for name, damaged in {
            "cut-header": head[:-1], "unknown-version": b"HDMB\x00\x02" + wire[6:],
            "missing-final": head + first, "cut-frame": wire[:-1],
            "reordered": head + final + first, "duplicated": head + first + first + final,
            "tampered": wire[:-1] + bytes([wire[-1] ^ 1]), "trailing": wire + b"x",
        }.items():
            with self.subTest(case=name), self.assertRaises((ValueError, CryptoError)):
                verify(damaged)


if __name__ == "__main__":
    unittest.main()

