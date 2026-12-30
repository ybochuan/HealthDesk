"""Single-writer, in-memory HK5 specification. No distribution or reader entry point."""
import base64
import errno
import json
import re
import sqlite3
import sys
from contextlib import closing
from dataclasses import dataclass, replace
from hashlib import sha256
from pathlib import Path
from types import MappingProxyType

from cryptography.exceptions import InvalidSignature

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "p1/core/medical-reference"))
import knowledge
from build import unique_pairs
sys.path.pop(0)


def require(condition):
    if not condition:
        raise ValueError("invalid synthetic update")


def fixtures():
    sample = knowledge.candidate(sample=True)
    require(sha256(sample).hexdigest() == "ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a")
    packs = {1: sample}
    for v in (2, 3):
        with closing(sqlite3.connect(":memory:")) as db:
            db.deserialize(sample)
            db.execute("UPDATE manifest SET version=?, sequence=?", (v, v))
            db.commit()
            packs[v] = db.serialize()
    return MappingProxyType(packs)


PACKS = fixtures()
DOMAIN = dict(format=2, channel="hk5-test", family="healthdesk.hk.local",
              schema_version=2, minimum_reader=2, profile="synthetic")
FIELDS = DOMAIN.keys() | set("sequence version pack_sequence issued expires size sha256 summary_zh summary_en revoked".split())


def decode(raw):
    obj = json.loads(raw.decode("utf8"), object_pairs_hook=unique_pairs)
    require(type(obj) is dict)
    return obj


def u32(n):
    return type(n) is int and 0 < n < 2**32


def verify(raw, key, now):
    require(type(raw) is bytes and len(raw) <= 65536)
    try:
        envelope = decode(raw)
        require(envelope.keys() == {"payload", "signature"})
        require(all(type(x) is str for x in envelope.values()))
        body = base64.b64decode(envelope["payload"], validate=True)
        key.verify(base64.b64decode(envelope["signature"], validate=True), body)
        m = decode(body)
    except (InvalidSignature, RecursionError) as exc:
        raise ValueError("invalid envelope") from exc
    require(m.keys() == FIELDS)
    for field, value in DOMAIN.items():
        require(type(m[field]) is type(value) and m[field] == value)
    require(all(u32(m[k]) for k in ("version", "sequence", "pack_sequence", "size")))
    require(m["pack_sequence"] == m["version"] and m["size"] <= 16 * 1024**2)
    require(type(m["sha256"]) is str and re.fullmatch("[0-9a-f]{64}", m["sha256"]))
    require(type(m["revoked"]) is list and len(m["revoked"]) <= 2048 and all(map(u32, m["revoked"])))
    issued, expires = m["issued"], m["expires"]
    require(all(type(t) is int and 0 <= t < 2**63 for t in (issued, expires, now)))
    require(issued <= now + 300 and now < expires and 0 < expires - issued <= 31 * 86400)
    for note in (m["summary_zh"], m["summary_en"]):
        require(type(note) is str and note.strip() and len(note.encode()) <= 1024)
        require(not re.search(r"[\x00-\x1f\x7f-\x9f\u202a-\u202e\u2066-\u2069]", note))
    return m, sha256(body).digest()


@dataclass(frozen=True)
class State:
    sequence: int = 0
    identity: bytes = b""
    latest: int = 1
    digest: str = sha256(PACKS[1]).hexdigest()
    revoked: frozenset = frozenset()
    active: int = 1
    previous: int | None = None


class Store:
    def __init__(self, test_public_key):
        self.key = test_public_key
        self.state = State()

    def read(self):
        s = self.state
        return None if s.active in s.revoked else PACKS[s.active]

    def rollback(self, target):
        s = self.state
        require(u32(target) and target < s.active and target in (1, s.previous))
        require(target not in s.revoked)
        self.state = replace(s, active=target, previous=None)

    def apply(self, raw, package, now, fault=None):
        require(fault in (None, "offline", "interrupted", "full"))
        if raw is None:
            raise ConnectionError()
        m, identity = verify(raw, self.key, now)
        s = self.state
        v, seq = m["version"], m["sequence"]
        require(seq > s.sequence or (seq == s.sequence and identity == s.identity))
        require(v > s.latest or (v == s.latest and m["sha256"] == s.digest))

        # A verified withdrawal survives every subsequent staging failure.
        self.state = replace(s, sequence=seq, identity=identity, latest=v,
                             digest=m["sha256"], revoked=s.revoked.union(m["revoked"]))
        require(v not in self.state.revoked)
        if fault == "offline":
            raise ConnectionError()
        require(type(package) is bytes and len(package) == m["size"])
        require(sha256(package).hexdigest() == m["sha256"])
        # Exact local rebuild binds inner SQLite metadata before parsing any input.
        require(package == PACKS.get(v))
        if fault == "interrupted":
            raise InterruptedError()
        staged = replace(self.state, active=v, previous=s.active if v != s.active else s.previous)
        if fault == "full":
            raise OSError(errno.ENOSPC, "synthetic")
        self.state = staged
