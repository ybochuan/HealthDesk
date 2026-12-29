import json
import sqlite3
import unittest
from contextlib import closing
from pathlib import Path
from tempfile import TemporaryDirectory

import knowledge as hk


class Compatibility(unittest.TestCase):
    def test_projection(self):
        with TemporaryDirectory() as tmp:
            legacy = Path(tmp)/"legacy.sqlite"
            package = hk.compile_pair(legacy)
            with closing(sqlite3.connect(legacy.as_uri()+"?mode=ro", uri=True)) as db:
                original = db.execute("select id,payload from indicators order by id").fetchall()
                self.assertEqual(len(original), 33)
            with closing(hk.open_candidate(package)) as db:
                self.assertEqual(db.execute("pragma user_version").fetchone(), (2,))
                self.assertEqual(db.execute("select id,legacy from entries order by id").fetchall(), original)
                self.assertEqual(db.execute("select count(*) from sources").fetchone(), (34,))
                self.assertEqual(db.execute("select count(*) from categories").fetchone(), (8,))
                self.assertEqual(dict(db.execute("select status,count(*) from sections group by status")),
                                 {"pending":88,"rights-hold":5})
                self.assertEqual(db.execute("select count(*) from rules where matched=0").fetchone(), (2,))
                self.assertEqual(db.execute("select count(*) from sources where distribution!='blocked'").fetchone(), (0,))
                with self.assertRaises(sqlite3.OperationalError):
                    db.execute("delete from entries")
            self.assertEqual(package, hk.candidate())
            with self.assertRaises(ValueError):
                hk.open_candidate(legacy.read_bytes())

    def test_untrusted_bytes(self):
        package = hk.candidate()
        for raw in (b"", b"x"*(hk.build.MAX+1), package[:-1], package+b"x"):
            with self.assertRaises(ValueError):
                hk.open_candidate(raw)
        for sql in ("pragma user_version=1", "pragma application_id=0",
                    "update manifest set minimum_reader=3", "update manifest set sequence=0",
                    "update manifest set family='other'", "update sources set distribution='approved'",
                    "update sections set content='<script>'", "delete from entry_sources",
                    "update rules set matched=1", "drop table lookup",
                    "create view extra as select * from entries",
                    "create trigger extra after delete on entries begin delete from sections; end"):
            with self.subTest(sql=sql), closing(sqlite3.connect(":memory:")) as db:
                db.deserialize(package)
                db.execute(sql)
                db.commit()
                with self.assertRaises(ValueError):
                    hk.open_candidate(db.serialize())

    def test_search(self):
        with closing(hk.open_candidate(hk.candidate())) as db:
            before = db.serialize()
            for query in ("", "  ", "%", "_", "*", "x"*129, "\0", None, "ＯＲ １＝１"):
                self.assertEqual(hk.search(db, query), [])
            self.assertIn("bp", hk.search(db, "ｂｐ"))
            self.assertIn("bp", hk.search(db, "xueya"))
            self.assertIn("bp", hk.search(db, "血压", source="aha-home-bp"))
            self.assertEqual(hk.search(db, "血压", domain="sexual"), [])
            self.assertEqual(hk.search(db, "血压", kind="article"), [])
            self.assertEqual(hk.search(db, "血压", limit=-1), [])
            self.assertNotIn("temp", hk.search(db, "腋温"))
            ids = hk.search(db, "血")
            self.assertGreater(len(ids), 2)
            self.assertEqual(ids, sorted(set(ids)))
            self.assertEqual(ids[1:3], hk.search(db, "血", offset=1, limit=2))
            self.assertEqual(db.serialize(), before)

    def test_topics(self):
        topics = hk.topics()
        self.assertEqual([len(topics[k]) for k in ("metrics","literacy","sexual")], [144,9,12])
        self.assertEqual(len(set(t["id"] for group in topics.values() for t in group)),165)
        self.assertTrue(all(t["status"]=="proposed" for group in topics.values() for t in group))

    def test_evidence(self):
        with closing(hk.open_candidate(hk.candidate())) as db:
            self.assertEqual(dict(db.execute("select stage,count(*) from sources group by stage")),
                             {"initial":9,"title-only":23,"unavailable":2})
            self.assertEqual(db.execute("select count(*) from sections where confirmed_locator is not null").fetchone(), (0,))
            self.assertEqual(db.execute("pragma foreign_key_check").fetchall(), [])

    def test_article_contract(self):
        draft = hk.sample()
        with closing(hk.open_candidate(hk.candidate())) as db:
            self.assertEqual(hk.search(db,"样例"), [])
        with closing(hk.open_candidate(hk.candidate(sample=True), sample=True)) as db:
            self.assertEqual(hk.search(db,"样例", domain="sexual", kind="faq"), ["demo-privacy"])
            self.assertEqual(db.execute("select target from relations").fetchall(), [("bp",)])
        with self.assertRaises(ValueError):
            hk.open_candidate(hk.candidate(sample=True))
        for change in (dict(id="bp"),dict(kind="metric"),dict(domain="unknown"),dict(source="missing"),
                       dict(related=["none"]),dict(related=["bp","bp"]),dict(review="approved"),
                       dict(bodyZh="<script>"),dict(bodyEn="https://example.org"),dict(memberId="x"),
                       dict(bodyEn=""),dict(bodyEn="a"*8193),dict(license="approved")):
            with self.subTest(change=list(change)), self.assertRaises(ValueError):
                hk.validate_sample(draft | change, {"bp"}, {"nlm-results"})
