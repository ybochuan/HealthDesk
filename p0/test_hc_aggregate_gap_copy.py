"""Static resource and manual-consent-chain guard for the isolated HC Debug UI.

This does not execute Android, SDK reads, or confirm provider readiness.
"""
import re
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HC = ROOT / "mobile/android/app/src/m5Hc"


class HcAggregateGapCopyTest(unittest.TestCase):
    def resources(self, locale):
        doc = ET.parse(HC / "res" / locale / "strings.xml")
        return {item.attrib["name"]: item.text for item in doc.getroot()}

    def entry(self):
        return (HC / "kotlin/org/healthdesk/preview/HcEntry.kt").read_text(encoding="utf-8")

    def test_gap_count_placeholder_is_identical(self):
        for locale in ("values", "values-zh"):
            with self.subTest(locale=locale):
                text = self.resources(locale)["hc_aggregate_gap"]
                self.assertEqual(["%1$d"], re.findall(r"%(?:\d+\$)?[a-zA-Z%]", text))
                self.assertEqual(1, text.count("%"))

    def test_english_guides_manual_read_without_attributing_cause(self):
        strings = self.resources("values")
        text = strings["hc_aggregate_gap"]
        self.assertIn("Health Connect has not yet provided a total", text)
        self.assertIn("No total was generated", text)
        self.assertIn("review Steps access again later", text)
        self.assertIn(strings["hc_once"], text)
        self.assertNotIn("Check source priority", text)

    def test_chinese_guides_manual_read_without_attributing_cause(self):
        strings = self.resources("values-zh")
        text = strings["hc_aggregate_gap"]
        self.assertIn("健康连接暂未提供", text)
        self.assertIn("未生成合计", text)
        self.assertIn("稍后重新核对步数读取范围", text)
        self.assertIn(strings["hc_once"], text)
        self.assertNotIn("请检查来源优先级", text)

    def test_gap_notice_is_not_no_record_or_generic_error(self):
        entry = self.entry()
        self.assertRegex(entry, r"if\s*\(it\.stepAggregateGaps\s*>\s*0\)\s*"
                         r"HdStatus\(stringResource\(R\.string\.hc_aggregate_gap,it\.stepAggregateGaps\)\)")
        self.assertRegex(entry, r"R\.string\.hc_result,[^\n]*it\.stepNoRecord\)")
        self.assertEqual(1, entry.count("R.string.hc_aggregate_gap"))

    def test_existing_confirmation_requires_explicit_click(self):
        entry = self.entry()
        self.assertRegex(entry, r"HcAccess\.READY\s*->\s*HdButton\(stringResource"
                         r"\(R\.string\.hc_sdk_review,label\),!busy\)\s*\{\s*"
                         r"progress\s*=\s*null\s+pending\s*=\s*kind\s*\}")
        self.assertRegex(entry, r"pending\?\.let\s*\{\s*kind\s*->\s*"
                         r"Text\(stringResource\(R\.string\.hc_confirm,[^\n]+\)\)\s*"
                         r"HdButton\(stringResource\(R\.string\.hc_once\),!busy\)"
                         r"\s*\{\s*work\(kind\)\s*\}\s*"
                         r"HdButton\(stringResource\(R\.string\.hc_reset\),!busy\)"
                         r"\s*\{\s*work\(kind,true\)\s*\}")
        self.assertEqual(1, entry.count("platform.read("))
        self.assertEqual(1, entry.count("work(kind)"))
        self.assertEqual(1, entry.count("work(kind,true)"))
        self.assertNotIn("LaunchedEffect", entry)
        self.assertIn("Never chain a read here.", entry)


if __name__ == "__main__":
    unittest.main()
