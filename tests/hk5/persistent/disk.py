"""Offline, single-writer fixture. Only use fresh test directories."""
from contextlib import closing
from hashlib import sha256
import os
import sqlite3
import sys
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import governance as g
sys.path.pop(0)


def checksum(previous, kind, value, data):
    return sha256(previous + kind.encode("ascii") + b"\0" +
                  value.to_bytes(8, "big") + data).digest()


def remember(store, raw, now):
    # Reuse the frozen model's verification, high-water and cumulative deny set.
    # No package can be activated at this step.
    before = store.state
    try:
        store.apply(raw, None, now, "offline")
    except ConnectionError:
        pass
    except ValueError:
        # The model also rejects installation of a just-revoked target.
        if store.state == before:
            raise
    g.require(store.state.sequence > 0)


class Ledger:
    def __init__(self, root, key):
        g.require(isinstance(key, Ed25519PublicKey))
        self.root = root
        self.key = key
        self.domain = b"hk5-test/healthdesk.hk.local/synthetic/2/" + key.public_bytes_raw()

    @classmethod
    def create(cls, root, key):
        obj = cls(root, key)
        root.mkdir()
        with closing(sqlite3.connect(root / "ledger.db")) as db, db:
            db.execute("CREATE TABLE events(kind TEXT, value INTEGER, data BLOB, digest BLOB) STRICT")
            db.execute("CREATE TABLE tail(digest BLOB) STRICT")
            digest = obj.append(db, b"", "init", 0, obj.domain)
            db.commit()
            obj.fence(None, digest)
        return obj

    def connect(self):
        uri = (self.root / "ledger.db").absolute().as_uri() + "?mode=rw"
        db = sqlite3.connect(uri, uri=True)
        db.execute("PRAGMA trusted_schema=OFF")
        db.execute("PRAGMA synchronous=FULL")
        db.execute("BEGIN IMMEDIATE")
        return db

    def fence(self, old, new):
        marker = self.root / ("head-" + new.hex())
        if old is None:
            marker.mkdir()
        else:
            (self.root / ("head-" + old.hex())).rename(marker)
        fd = os.open(self.root, os.O_DIRECTORY)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)

    @staticmethod
    def append(db, previous, kind, value, data):
        digest = checksum(previous, kind, value, data)
        db.execute("INSERT INTO events VALUES(?,?,?,?)", (kind, value, data, digest))
        db.execute("DELETE FROM tail")
        db.execute("INSERT INTO tail VALUES(?)", (digest,))
        return digest

    def replay(self, db):
        g.require(db.execute("PRAGMA integrity_check").fetchall() == [("ok",)])
        store = g.Store(self.key)
        previous = b""
        raw = None
        head = None
        for kind, value, data, digest in db.execute("SELECT * FROM events ORDER BY rowid"):
            g.require(type(value) is int and 0 <= value < 2**63 and type(data) is bytes)
            g.require(kind in ("init", "head", "publish", "rollback"))
            g.require(digest == checksum(previous, kind, value, data))
            if not previous:
                g.require((kind, value, data) == ("init", 0, self.domain))
                head = digest
            elif kind == "head":
                g.require(value > store.state.sequence)
                raw, at = data[: -8], int.from_bytes(data[-8:], "big")
                remember(store, raw, at)
                g.require(value == store.state.sequence)
                head = digest
            elif kind == "publish":
                g.require(raw is not None and value == store.state.latest)
                store.apply(raw, data, at)
            else:
                g.require(kind == "rollback" and data == b"")
                store.rollback(value)
            previous = digest
        g.require(head is not None and db.execute("SELECT * FROM tail").fetchall() == [(previous,)])
        markers = list(self.root.glob("head-*"))
        g.require(markers == [self.root / ("head-" + head.hex())] and markers[0].is_dir())
        return store, previous, head

    def state(self):
        with closing(self.connect()) as db:
            return self.replay(db)[0].state

    def read(self):
        with closing(self.connect()) as db:
            return self.replay(db)[0].read()

    def apply(self, raw, package, now, boundary=lambda stage: None):
        g.require(type(raw) is bytes)
        with closing(self.connect()) as db, db:
            store, previous, head = self.replay(db)
            seq = store.state.sequence
            # Reserve a durable unreadable state BEFORE accepting new metadata.
            # A failed reservation stops the operation before verification.
            self.fence(head, b"")
            try:
                remember(store, raw, now)
            except ValueError:
                self.fence(b"", head)
                raise
            boundary("verified")
            if store.state.sequence > seq:
                event = raw + now.to_bytes(8, "big")
                digest = checksum(previous, "head", store.state.sequence, event)
                # If the transaction fails after this rename, all later reads block.
                self.fence(b"", digest)
                self.append(db, previous, "head", store.state.sequence, event)
                boundary("before_head")
            else:
                self.fence(b"", head)
        boundary("after_head")
        with closing(self.connect()) as db, db:
            store, previous, _ = self.replay(db)
            store.apply(raw, package, now)
            self.append(db, previous, "publish", store.state.active, package)
            boundary("before_publish")
        boundary("after_publish")

    def rollback(self, target):
        with closing(self.connect()) as db, db:
            store, previous, _ = self.replay(db)
            store.rollback(target)
            self.append(db, previous, "rollback", target, b"")
