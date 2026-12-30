import errno
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import unittest
from contextlib import closing
from hashlib import sha256

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import governance as g
import test_governance as base
from disk import Ledger


def child():
    path, key, action = sys.argv[1:]
    store = Ledger(Path(path), Ed25519PublicKey.from_public_bytes(bytes.fromhex(key)))
    if action == "read":
        s = store.state()
        data = store.read()
        print(json.dumps([s.sequence, s.latest, sorted(s.revoked), s.active,
                          sha256(data).hexdigest() if data else None]))
    else:
        def crash(stage):
            if stage == action:
                os._exit(73)
        store.apply(sys.stdin.buffer.read(), g.PACKS[3], 1200, crash)


class Disk(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name) / "store"
        self.fixture = base.Synthetic()
        self.fixture.setUp()
        self.manifest = self.fixture.manifest
        self.key = self.fixture.key.public_key()
        self.store = Ledger.create(self.root, self.key)
        self.store.apply(self.manifest(), g.PACKS[2], 1200)
        self.db = self.root / "ledger.db"

    def run_child(self, action, raw=b""):
        return subprocess.run([sys.executable, "-B", __file__, str(self.root),
                               self.key.public_bytes_raw().hex(), action],
                              input=raw, capture_output=True, timeout=15)

    def check(self, seq, latest, revoked, active):
        p = self.run_child("read")
        self.assertEqual(p.returncode, 0, p.stderr)
        digest = None if active in revoked else sha256(g.PACKS[active]).hexdigest()
        self.assertEqual(json.loads(p.stdout), [seq, latest, revoked, active, digest])

    def crash(self, stage, revoked):
        p = self.run_child(stage, self.manifest(3, 3, revoked=revoked))
        self.assertEqual(p.returncode, 73, p.stderr)

    def blocked(self):
        with self.assertRaises((ValueError, sqlite3.Error, OSError)):
            Ledger(self.root, self.key).read()
        with self.assertRaises(FileExistsError):
            Ledger.create(self.root, self.key)

    def edit(self, sql):
        with closing(sqlite3.connect(self.db)) as db, db:
            db.execute(sql)

    def test_before_fence(self):
        self.crash("verified", [2])
        self.blocked()

    def test_head_full(self):
        def fail(stage):
            if stage == "before_head":
                raise OSError(errno.ENOSPC, "synthetic")
        with self.assertRaises(OSError):
            self.store.apply(self.manifest(3, 3, revoked=[2]), g.PACKS[3], 1200, fail)
        self.blocked()

    def test_missing_fence(self):
        next(self.root.glob("head-*")).rmdir()
        self.blocked()

    def test_duplicate_tail(self):
        self.edit("INSERT INTO tail SELECT * FROM tail")
        self.blocked()

    def test_denied_target(self):
        for _ in range(2):
            with self.assertRaises(ValueError):
                self.store.apply(self.manifest(3, 3, revoked=[2, 3]), g.PACKS[3], 1200)
            self.check(3, 3, [2, 3], 2)

    def test_before_head_commit(self):
        self.crash("before_head", [2])
        self.blocked()

    def test_after_head_commit(self):
        self.crash("after_head", [2])
        self.check(3, 3, [2], 2)
        with self.assertRaises(ValueError):
            self.store.apply(self.manifest(), g.PACKS[2], 1200)
        self.store.apply(self.manifest(3, 3, revoked=[2]), g.PACKS[3], 1200)
        self.check(3, 3, [2], 3)

    def test_before_publish(self):
        self.crash("before_publish", [])
        self.check(3, 3, [], 2)

    def test_after_publish(self):
        self.crash("after_publish", [])
        self.check(3, 3, [], 3)

    def test_no_space(self):
        def fail(stage):
            if stage == "before_publish":
                raise OSError(errno.ENOSPC, "synthetic")
        for seq, revoked in [(3, []), (4, [2])]:
            with self.assertRaises(OSError) as caught:
                self.store.apply(self.manifest(3, seq, revoked=revoked), g.PACKS[3], 1200, fail)
            self.assertEqual(caught.exception.errno, errno.ENOSPC)
            self.check(seq, 3, revoked, 2)

    def test_rollback(self):
        self.store.apply(self.manifest(3, 3), g.PACKS[3], 1200)
        self.store.rollback(2)
        self.check(3, 3, [], 2)
        with self.assertRaises(ValueError):
            self.store.rollback(3)
        with self.assertRaises(ValueError):
            self.store.apply(self.manifest(2, 4), g.PACKS[2], 1200)
        self.store.rollback(1)
        self.check(3, 3, [], 1)

    def test_revoked_and_corrupt(self):
        with self.assertRaises(ValueError):
            self.store.apply(self.manifest(3, 3, revoked=[1, 2]), b"bad", 1200)
        self.check(3, 3, [1, 2], 2)
        self.store.apply(self.manifest(3, 4), g.PACKS[3], 1200)
        for v in (1, 2):
            with self.assertRaises(ValueError):
                self.store.rollback(v)
        self.check(4, 3, [1, 2], 3)

    def test_untrusted(self):
        alien = base.Synthetic()
        alien.setUp()
        for raw in (alien.manifest(3, 3), self.manifest(3, 3, channel="healthdesk-medref"),
                    self.manifest(3, 3, family="other"), self.manifest(3, 2),
                    self.manifest(3, 3, expires=1100)):
            with self.assertRaises(ValueError):
                self.store.apply(raw, g.PACKS[3], 1200)
        with self.assertRaises(ValueError):
            Ledger(self.root, alien.key.public_key()).read()
        self.check(2, 2, [], 2)

    def test_missing(self):
        self.db.unlink()
        self.blocked()
        self.assertFalse(self.db.exists())

    def test_corrupt(self):
        self.db.write_bytes(b"bad")
        self.blocked()

    def test_duplicate(self):
        self.edit("INSERT INTO events SELECT * FROM events")
        self.blocked()

    def test_domain(self):
        self.edit("UPDATE events SET kind='V1' WHERE kind='init'")
        self.blocked()

    def test_pack_damage(self):
        self.edit("UPDATE events SET data=x'00' WHERE kind='publish'")
        self.blocked()

    def test_old_snapshot(self):
        old = self.db.read_bytes()
        self.store.apply(self.manifest(3, 3, revoked=[2]), g.PACKS[3], 1200)
        self.db.write_bytes(old)
        self.blocked()


if __name__ == "__main__":
    child()
