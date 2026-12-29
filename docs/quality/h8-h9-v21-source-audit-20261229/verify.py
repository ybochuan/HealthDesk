"""Validate captured static lock reconciliation; not a native or security gate."""
import csv
import json
import re
from pathlib import Path
ROOT = Path(__file__).parent
SHA = re.compile(r"[0-9a-f]{40}\Z")
def verify(meta, rows):
    def require(condition, name):
        if not condition:
            raise ValueError(name)
    require(meta["main_diff"]["ahead_by"] == 1 and meta["main_diff"]["behind_by"] == 0, "main parent delta")
    delta = meta["main_diff"]["files"]
    require(len(delta) == 1 and delta[0]["filename"] == "PROGRESS.md" and delta[0]["additions"] == 7 and delta[0]["deletions"] == 0, "main product drift")
    require(len(rows) == 106 and meta["actual_unique"] == 106, "unique ref/path count")
    keys = {(r["normalized_ref"], r["path"]) for r in rows}
    require(len(keys) == len(rows), "duplicate reference")
    require(all(SHA.fullmatch(r["expected_blob"]) and r["expected_blob"] == r["observed_blob"] and SHA.fullmatch(r["normalized_ref"]) for r in rows), "source hash mismatch")
    require(sum(len(r["lock_entries"].split(",")) for r in rows) == 123, "lock row count")
    require(sum(r["normalized_ref"] == meta["product"] and r["method"] == "recursive_product_tree" for r in rows) == 71, "product path count")
    require(sum(r["normalized_ref"] != meta["product"] and r["method"] == "exact_ref_file" for r in rows) == 35, "other path count")
    require(sum(1 for r in rows if any(x == "H8" for x in r["lock_entries"].split(",")) and any(x.startswith("H9:") for x in r["lock_entries"].split(","))) == 17, "shared source count")
    reg = meta["registry"]
    require((reg["domains"], reg["profiles"], reg["vectors"], reg["vectors_not_run"]) == (20, 30, 40, 40), "registry denominator")
    require(reg["domain_send"] == reg["profile_send"] == reg["privateNamed"] == 0 and not reg["unresolved"] and not reg["orphan"], "registry declared boundary")
    require(reg["prepared"] == ["native.self-manual.weight"], "first scope")
    require(meta["production_admission"] == "BLOCKED" and meta["runtime_tests_executed_in_this_recheck"] == 0, "false completion")
if __name__ == "__main__":
    meta = json.loads((ROOT / "audit.json").read_text(encoding="utf-8"))
    with (ROOT / "source-recheck.tsv").open(encoding="utf-8", newline="") as fh:
        rows = list(csv.DictReader(fh, delimiter="\t"))
    verify(meta, rows)
    print("Static artifact consistency OK: 123 lock entries / 106 distinct ref/path; 0 runtime cases run.")
