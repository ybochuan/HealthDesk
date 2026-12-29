"""Synthetic fixtures only. Run: python3 -m unittest discover -s p1/core/medical-reference"""
import copy
import contextlib
import json
import sqlite3
import tempfile
import unittest
from pathlib import Path
from build import build, load


def fixture():
    src = dict(id="s", titleZh="来源", titleEn="Source", publisher="Test", version="1", url="https://example.org/study", locator="Table A")
    indicator = dict(id="x", category="lab", nameZh="示例", nameEn="Example", aliases=["EX"], unit="u", summaryZh="合成说明", summaryEn="Synthetic example.",
                     sections=[dict(titleZh="限制", titleEn="Limits", bodyZh="仅用于测试", bodyEn="Synthetic only.")], sourceIds=["s"], rules=[])
    return dict(schemaVersion=1, version=1, sources=[src], indicators=[indicator])


class BuildTests(unittest.TestCase):
    def test_repeatable_and_isolated(self):
        with tempfile.TemporaryDirectory() as d:
            a,b = (Path(d)/n for n in ("a.sqlite","b.sqlite"))
            build(fixture(), a); build(fixture(), b)
            self.assertEqual(a.read_bytes(), b.read_bytes())
            with contextlib.closing(sqlite3.connect(a.resolve().as_uri()+"?mode=ro", uri=True)) as con:
                self.assertEqual(con.execute("PRAGMA integrity_check").fetchone(), ("ok",))
                self.assertEqual(con.execute("SELECT id,category FROM indicators").fetchall(), [("x","lab")])
                self.assertEqual(con.execute("SELECT COUNT(*) FROM indicators WHERE instr(lookup,?)>0", ("ex",)).fetchone(), (1,))
                self.assertEqual(con.execute("SELECT COUNT(*) FROM indicators WHERE instr(lookup,?)>0", ("%",)).fetchone(), (0,))

    def test_invalid_package_cannot_replace_good_database(self):
        with tempfile.TemporaryDirectory() as d:
            path=Path(d)/"test.sqlite"
            base=fixture(); build(base,path); before=path.read_bytes()
            for edit in (lambda p:p.update(schemaVersion=2), lambda p:p["sources"].clear(), lambda p:p["indicators"][0].update(extra="unknown"),
                         lambda p:p["indicators"].append(p["indicators"][0]),lambda p:p["sources"][0].update(url="file:///tmp/private"),
                         lambda p:p["indicators"][0].update(sourceIds=["bad"]),lambda p:p["indicators"][0].update(unit="x\0")):
                p=copy.deepcopy(base); edit(p)
                with self.assertRaises(ValueError): build(p,path)
                self.assertEqual(path.read_bytes(), before)

    def test_duplicate_json_keys_rejected(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/"dup.json"; p.write_text('{"version":1,"version":2}')
            with self.assertRaises(ValueError): load(p)

    def test_comparison_rule_constraints(self):
        base=fixture(); r=dict(id="low",indicatorId="x",status="comparable",unit="u",kind="threshold",
             requiredContext={"ageBand":"adult"},lower={"value":"2.5","inclusive":True},
             labelZh="阈值",labelEn="Example",noteZh="合成示例",noteEn="Synthetic.",sourceId="s",locator="Table A")
        base["indicators"][0]["rules"]=[r]
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/"test.sqlite";build(base,p)
            for patch in (dict(indicatorId="y"),dict(requiredContext={}),dict(lower=None),dict(lower={"value":"nan","inclusive":True}),dict(sourceId="unknown")):
                item=copy.deepcopy(base);item["indicators"][0]["rules"][0].update(patch)
                with self.assertRaises(ValueError): build(item,p)
