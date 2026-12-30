"""Replay the same ordered, signed inputs against both frozen Python models."""
import csv
from contextlib import closing
from dataclasses import dataclass
import json
from base64 import b64decode
from hashlib import sha256
from pathlib import Path
import shutil
import sys
import tempfile
import unittest

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE.parent / "persistent")]
import governance as g
from disk import Ledger

# Synthetic input only. Pin independently of each envelope.
PIN = "eRNiCr+aoEl1W0ssqoo7EEUTE8aTakmYJf8bCNRTgjw="


@dataclass(frozen=True)
class Expected:
    # Test oracle only. Never derive this from a restored directory.
    epoch: str
    domain: bytes
    state: g.State
    tail: bytes


def checked_read(ledger, epoch, expected):
    with closing(ledger.connect()) as db:
        store, tail, _ = ledger.replay(db)
        if not epoch or Expected(epoch, ledger.domain, store.state, tail) != expected:
            raise ValueError("re-authorization required")
        return store.read()


class Contract(unittest.TestCase):
    def test_trace(self):
        with (HERE / "trace.tsv").open() as source:
            rows = list(csv.DictReader(source, delimiter="\t"))
        self.assertEqual(len(rows), 15)
        key = Ed25519PublicKey.from_public_bytes(b64decode(PIN, validate=True))
        memory = g.Store(key)
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp) / "db"
            Ledger.create(root, key)
            for row in rows:
                with self.subTest(case=row["case"]):
                    raw = json.dumps({k: row[k] for k in ("payload", "signature")}).encode()
                    package = g.PACKS.get(int(row["pack"]), b"")
                    for store in (memory, Ledger(root, key)):
                        if row["result"] == "ok":
                            store.apply(raw, package, 1200)
                        else:
                            with self.assertRaises(ValueError):
                                store.apply(raw, package, 1200)
                    disk = Ledger(root, key)
                    self.assertEqual(memory.state, disk.state())
                    s = memory.state
                    self.assertEqual([s.sequence, s.latest, sorted(s.revoked), s.active],
                                     json.loads(row["state"]))
                    self.assertEqual(memory.read(), disk.read())
                    data = disk.read()
                    self.assertEqual(sha256(data).hexdigest() if data else "-", row["read_sha256"])

    def test_snapshot_limit(self):
        # Negative control only. The expected state lives in this test process.
        with (HERE / "trace.tsv").open() as source:
            cases = {row["case"]: row for row in csv.DictReader(source, delimiter="\t")}
        def envelope(name):
            return json.dumps({k: cases[name][k] for k in ("payload", "signature")}).encode()

        key = Ed25519PublicKey.from_public_bytes(b64decode(PIN, validate=True))
        with tempfile.TemporaryDirectory() as tmp:
            live = Path(tmp) / "live"
            snapshot = Path(tmp) / "snapshot"
            ledger = Ledger.create(live, key)
            ledger.apply(envelope("install"), g.PACKS[2], 1200)
            shutil.copytree(live, snapshot)
            with self.assertRaises(ValueError):
                ledger.apply(envelope("revoke_bad_pack"), b"", 1200)
            self.assertIsNone(ledger.read())
            old = Ledger(snapshot, key)
            # Preserve the observed limitation of the unmodified phase-2 model.
            self.assertEqual(old.read(), g.PACKS[2])
            with closing(ledger.connect()) as db:
                store, tail, _ = ledger.replay(db)
                expected = Expected("lab-A", ledger.domain, store.state, tail)
            for candidate, epoch, receipt in ((old, "lab-A", expected),
                                               (ledger, "lab-B", expected),
                                               (ledger, "lab-A", None)):
                with self.assertRaisesRegex(ValueError, "re-authorization"):
                    checked_read(candidate, epoch, receipt)
            self.assertIsNone(checked_read(ledger, "lab-A", expected))
            ledger.apply(envelope("retry"), g.PACKS[3], 1200)
            with self.assertRaises(ValueError):
                checked_read(ledger, "lab-A", expected)
            with closing(ledger.connect()) as db:
                store, tail, _ = ledger.replay(db)
                updated = Expected("lab-A", ledger.domain, store.state, tail)
            self.assertEqual(checked_read(ledger, "lab-A", updated), g.PACKS[3])

    def test_original_assets(self):
        repo = HERE.parents[2]
        path = repo / "mobile/hk3/src/main/kotlin/org/healthdesk/hk3/Policy.kt"
        policy = path.read_text()
        for pack in (g.PACKS[1], g.knowledge.candidate()):
            self.assertIn(sha256(pack).hexdigest(), policy)
        v1 = repo / "p1/core/medical-reference/medical-reference.sqlite"
        self.assertEqual(sha256(v1.read_bytes()).hexdigest(),
                         "6c1aa909901f318d3d5214931f16252056007c05b2775766e01ef499f0ea4d08")
