import base64
import json
import unittest
from hashlib import sha256

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

import governance as g


def sign(key, body):
    return json.dumps(dict(payload=base64.b64encode(body).decode(),
                           signature=base64.b64encode(key.sign(body)).decode())).encode()


class Synthetic(unittest.TestCase):
    def setUp(self):
        self.key = Ed25519PrivateKey.generate()
        self.store = g.Store(self.key.public_key())

    def manifest(self, version=2, sequence=2, **changes):
        data = g.PACKS[version]
        fields = dict(format=2, channel="hk5-test", family="healthdesk.hk.local",
                      schema_version=2, minimum_reader=2, profile="synthetic",
                      version=version, sequence=sequence, pack_sequence=version,
                      issued=1000, expires=2000, summary_en="test", summary_zh="测试",
                      size=len(data), sha256=sha256(data).hexdigest(), revoked=[])
        fields.update(changes)
        return sign(self.key, json.dumps(fields).encode())

    def reject(self, raw, data=None):
        before = self.store.state
        with self.assertRaises(ValueError):
            self.store.apply(raw, g.PACKS[2] if data is None else data, 1200)
        self.assertEqual(self.store.state, before)

    def test_independent_stores(self):
        other = g.Store(self.key.public_key())
        self.store.apply(self.manifest(), g.PACKS[2], 1200)
        self.assertEqual((self.store.read(), other.read()), (g.PACKS[2], g.PACKS[1]))

    def test_signed_domain_and_limits(self):
        for name, value in dict(channel="healthdesk-medref", family="other", format=1,
                                schema_version=1, profile="engineering", minimum_reader=3,
                                pack_sequence=1, issued=1501, expires=1200, sequence=True,
                                revoked=[0], summary_en="\u202etest", extra=1).items():
            with self.subTest(name=name):
                self.reject(self.manifest(**{name: value}))
        self.reject(self.manifest(expires=1001 + 31 * 86400))

    def test_signature_and_root(self):
        envelope = json.loads(self.manifest())
        body = base64.b64decode(envelope["payload"])
        envelope["payload"] = base64.b64encode(body + b" ").decode()
        self.reject(json.dumps(envelope).encode())
        self.reject(sign(Ed25519PrivateKey.generate(), body))
        self.reject(sign(self.key, b'{"version":2,' + body[1:]))

    def test_corrupt_or_wrong_bytes(self):
        for data in (b"", g.PACKS[2][:-1], g.PACKS[1], g.knowledge.candidate()):
            with self.assertRaises(ValueError):
                self.store.apply(self.manifest(), data, 1200)
            self.assertEqual(self.store.state.sequence, 2)
            self.assertEqual(self.store.read(), g.PACKS[1])
        self.store = g.Store(self.key.public_key())
        wrong = g.PACKS[1]
        with self.assertRaises(ValueError):
            self.store.apply(self.manifest(size=len(wrong), sha256=sha256(wrong).hexdigest()), wrong, 1200)
        self.assertEqual(self.store.read(), g.PACKS[1])
        self.assertEqual(self.store.state.active, 1)

    def test_monotonic(self):
        self.store.apply(self.manifest(), g.PACKS[2], 1200)
        self.store.apply(self.manifest(), g.PACKS[2], 1200)
        self.reject(self.manifest(sequence=1))
        self.reject(self.manifest(summary_en="changed"))
        self.reject(self.manifest(sequence=3, sha256="0"*64))
        self.store.rollback(1)
        self.assertEqual(self.store.read(), g.PACKS[1])
        self.reject(self.manifest(1, 4), g.PACKS[1])

    def test_faults(self):
        with self.assertRaises(ConnectionError):
            self.store.apply(None, None, 1200)
        for fault in ("offline", "interrupted", "full"):
            with self.assertRaises(OSError):
                self.store.apply(self.manifest(), g.PACKS[2], 1200, fault)
            self.assertEqual(self.store.read(), g.PACKS[1])
            self.assertIsNone(self.store.state.previous)
        self.store.apply(self.manifest(), g.PACKS[2], 1200)
        self.assertEqual(self.store.read(), g.PACKS[2])

    def test_revocation_precedes_install(self):
        self.store.apply(self.manifest(), g.PACKS[2], 1200)
        with self.assertRaises(OSError):
            self.store.apply(self.manifest(3, 3, revoked=[2]), g.PACKS[3], 1200, "full")
        self.assertIsNone(self.store.read())
        self.store.rollback(1)
        self.assertEqual(self.store.read(), g.PACKS[1])
        with self.assertRaises(ValueError):
            self.store.apply(self.manifest(3, 4, revoked=[1, 3]), g.PACKS[3], 1200)
        self.assertIsNone(self.store.read())
        with self.assertRaises(ValueError):
            self.store.apply(self.manifest(3, 5), g.PACKS[3], 1200)
        self.assertIsNone(self.store.read())

    def test_denied_rollback(self):
        self.store.apply(self.manifest(revoked=[1]), g.PACKS[2], 1200)
        for version in (1, 2, 3):
            with self.assertRaises(ValueError):
                self.store.rollback(version)
        self.assertEqual(self.store.read(), g.PACKS[2])

    def test_refresh_and_rollback_previous(self):
        self.store.apply(self.manifest(), g.PACKS[2], 1200)
        self.store.apply(self.manifest(sequence=3), g.PACKS[2], 1200)
        self.store.apply(self.manifest(3, 4), g.PACKS[3], 1200)
        self.store.rollback(2)
        self.assertEqual(self.store.read(), g.PACKS[2])
        self.reject(self.manifest(2, 5))

    def test_corruption_after_revocation(self):
        with self.assertRaises(ValueError):
            self.store.apply(self.manifest(revoked=[1]), b"", 1200)
        self.assertIsNone(self.store.read())
        self.store.apply(self.manifest(revoked=[1]), g.PACKS[2], 1200)
        self.assertEqual(self.store.read(), g.PACKS[2])

    def test_fixed_inputs(self):
        self.assertEqual(g.fixtures(), g.PACKS)
        self.assertEqual(sha256(g.knowledge.candidate()).hexdigest(),
                         "c4496e67c2348126ccda8020243a6a1cdbdb0ebc67b051b8f29a89d5d81de901")
