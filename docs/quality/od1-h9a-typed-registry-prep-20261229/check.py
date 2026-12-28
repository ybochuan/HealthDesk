#!/usr/bin/env python3
"""Documentation boundary checks and actual frozen R0 oracle only.
No OD1 encoder/parser, authority, storage, transport, product or ACK.
"""
import copy
import csv
import importlib.util
import json
import pathlib
import re
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
EXPECTED_DOMAINS = {
  "measurement.weight": [
    "DRAFT_MAPPING_ONLY",
    "PREPARE_FIRST_READONLY",
    "weight",
    "POINT_ORIGINAL",
    "single native ADD fact+revision+op"
  ],
  "sleep.session": [
    "UNFROZEN",
    "NATIVE_REVIEW",
    "sleep_session",
    "SPAN_ORIGINAL",
    "whole source interval+ordered original stages or explicit absence"
  ],
  "activity.daily_steps": [
    "UNFROZEN",
    "NATIVE_REVIEW",
    "daily_steps",
    "DAY_WINDOW_ORIGINAL",
    "one proved closed local day; no workout totals"
  ],
  "measurement.blood_pressure": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "POINT_GROUP",
    "same original systolic/diastolic/MAP/pulse group"
  ],
  "measurement.oxygen_saturation": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "POINT_OR_SERIES",
    "complete point or original ordered samples and method"
  ],
  "measurement.body_fat": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "POINT_GROUP",
    "measured bodyfat and declared original group"
  ],
  "measurement.temperature": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "POINT_ORIGINAL",
    "original unit/site/method/clock basis and native context"
  ],
  "measurement.heart_rate": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "POINT_OR_SERIES",
    "point or original ordered samples; RR/contact/energy"
  ],
  "measurement.glucose": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "POINT_OR_SERIES",
    "point or original complete CGM series; specimen/context"
  ],
  "exercise.session": [
    "UNFROZEN",
    "NATIVE_REVIEW",
    "NONE",
    "SESSION_GROUP",
    "session laps/timer/series/route original group"
  ],
  "body.dimensions": [
    "UNFROZEN",
    "NATIVE_REVIEW",
    "NONE",
    "POINT_GROUP",
    "original declared grouped dimensions, not bodyfat"
  ],
  "care.medication": [
    "UNFROZEN",
    "NATIVE_REVIEW",
    "NONE",
    "FACT_REACTION_PLAN",
    "typed fact/reaction/plan and original complete journal operation"
  ],
  "cycle.period": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "DATE_RANGE",
    "inclusive date span+original revision/link/unlink"
  ],
  "oral.care": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "WALL_LOCAL",
    "original event tooth scope/timing/vocabulary/refs"
  ],
  "nutrition.meal": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "SESSION_GROUP",
    "one meal and original 1..40 food/group entries"
  ],
  "lifestyle.record": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "VALUE_TEMPLATE_GROUP",
    "immutable template ref/readings/whole original import operation"
  ],
  "report.document": [
    "UNFROZEN",
    "BLOCKED_REFERENCE_MEDIA",
    "NONE",
    "DOCUMENT_GROUP",
    "source original bytes/declared attachments+confirmed decision refs"
  ],
  "care.episode": [
    "UNFROZEN",
    "CONTRACT_ONLY",
    "NONE",
    "COURSE_EVENT_GROUP",
    "parent course and exact event/version refs; no implicit delete"
  ],
  "care.encounter": [
    "UNFROZEN",
    "BLOCKED_REFERENCE_MEDIA",
    "NONE",
    "ENCOUNTER_GROUP",
    "same-member exact encounter+references"
  ],
  "care.follow_plan": [
    "UNFROZEN",
    "NATIVE_REVIEW",
    "NONE",
    "PLAN_REFERENCE_GROUP",
    "plan and exact target revision, real completion evidence"
  ]
}
EXPECTED_PROFILES = {
  "native.self-manual.weight": [
    "measurement.weight",
    "PREPARE_FIRST_READONLY"
  ],
  "native.delegate-manual.weight": [
    "measurement.weight",
    "BLOCKED_PROOF"
  ],
  "native.desktop.weight": [
    "measurement.weight",
    "NATIVE_REVIEW"
  ],
  "fixture.hc-complete.weight": [
    "measurement.weight",
    "F0_FIXTURE_ONLY"
  ],
  "native.hc.weight": [
    "measurement.weight",
    "BLOCKED_PROOF"
  ],
  "native.manual.sleep": [
    "sleep.session",
    "NATIVE_REVIEW"
  ],
  "native.hc.sleep": [
    "sleep.session",
    "BLOCKED_PROOF"
  ],
  "native.hc.steps": [
    "activity.daily_steps",
    "BLOCKED_PROOF"
  ],
  "fixture.p2.bp": [
    "measurement.blood_pressure",
    "F0_FIXTURE_ONLY"
  ],
  "native.manual.bp": [
    "measurement.blood_pressure",
    "NATIVE_REVIEW"
  ],
  "fixture.p2.spo2": [
    "measurement.oxygen_saturation",
    "F0_FIXTURE_ONLY"
  ],
  "fixture.p2.bodyfat": [
    "measurement.body_fat",
    "F0_FIXTURE_ONLY"
  ],
  "fixture.p2.temp": [
    "measurement.temperature",
    "F0_FIXTURE_ONLY"
  ],
  "native.manual.temp": [
    "measurement.temperature",
    "NATIVE_REVIEW"
  ],
  "fixture.p2.heart": [
    "measurement.heart_rate",
    "F0_FIXTURE_ONLY"
  ],
  "native.manual.heart": [
    "measurement.heart_rate",
    "NATIVE_REVIEW"
  ],
  "fixture.p2.glucose": [
    "measurement.glucose",
    "F0_FIXTURE_ONLY"
  ],
  "native.manual.glucose": [
    "measurement.glucose",
    "NATIVE_REVIEW"
  ],
  "native.manual.exercise": [
    "exercise.session",
    "NATIVE_REVIEW"
  ],
  "candidate.selected-file.exercise": [
    "exercise.session",
    "BLOCKED_PROOF"
  ],
  "native.manual.dimensions": [
    "body.dimensions",
    "NATIVE_REVIEW"
  ],
  "native.care.medication": [
    "care.medication",
    "NATIVE_REVIEW"
  ],
  "candidate.ordinary.cycle": [
    "cycle.period",
    "F0_FIXTURE_ONLY"
  ],
  "candidate.ordinary.oral": [
    "oral.care",
    "F0_FIXTURE_ONLY"
  ],
  "candidate.ordinary.meal": [
    "nutrition.meal",
    "F0_FIXTURE_ONLY"
  ],
  "candidate.ordinary.life": [
    "lifestyle.record",
    "BLOCKED_PROOF"
  ],
  "candidate.ordinary.report": [
    "report.document",
    "BLOCKED_PROOF"
  ],
  "candidate.ordinary.episode": [
    "care.episode",
    "F0_FIXTURE_ONLY"
  ],
  "candidate.ordinary.encounter": [
    "care.encounter",
    "BLOCKED_PROOF"
  ],
  "native.care.follow": [
    "care.follow_plan",
    "NATIVE_REVIEW"
  ]
}
OLD_IDS = ("weight", "sleep", "steps-spring")
R0_LOCK_IDS = ("R0-ORACLE", "R0-SCHEMA", "R0-GOLD", "R0-SCEN", "R0-RAW")

def require(condition, reason):
    if not condition:
        raise ValueError(reason)

def rows(name):
    with (HERE / name).open(encoding="utf-8", newline="") as stream:
        result = list(csv.DictReader(stream, delimiter="\t"))
    require(all(None not in x and all(v is not None and v != "" for v in x.values()) for x in result),
            "MALFORMED_TABLE")
    return result

def index(records, key):
    result = {row[key]: row for row in records}
    require(len(result) == len(records), "DUPLICATE_KEY")
    return result

def check_manifest(domains, profiles, vectors, locks):
    ds, ps, vs, ls = (index(domains, "domain_id"), index(profiles, "profile_id"),
                     index(vectors, "id"), index(locks, "id"))
    require(len(ls) == 89, "SOURCE_LOCK_COUNT")
    for row in locks:
        require(re.fullmatch("[0-9a-f]{40}", row["commit"]) and
                re.fullmatch("[0-9a-f]{40}", row["git_blob"]) and
                ".." not in pathlib.PurePosixPath(row["path"]).parts and
                not row["path"].startswith("/"), "INVALID_SOURCE_LOCK")
    require(set(ds) == set(EXPECTED_DOMAINS), "UNAPPROVED_DOMAIN")
    fields = ("schema_status", "preparation_state", "legacy_r0_shape_label_only", "body_family", "atomic_group")
    for key, row in ds.items():
        require(set(row) == {"domain_id", *fields, "evidence", "production_send", "production_receive"},
                "UNAPPROVED_FIELD")
        require([row[x] for x in fields] == EXPECTED_DOMAINS[key], "FROZEN_DOMAIN_SCOPE")
        require(row["production_send"] == row["production_receive"] == "false", "PRODUCTION_MUST_OFF")
    require(set(ps) == set(EXPECTED_PROFILES), "UNAPPROVED_PROFILE")
    for key, row in ps.items():
        require(set(row) == {"profile_id", "domain_id", "preparation_state", "authority_and_stop",
                              "evidence", "production_send", "production_receive"}, "UNAPPROVED_FIELD")
        require([row[x] for x in ("domain_id", "preparation_state")] == EXPECTED_PROFILES[key],
                "FROZEN_SOURCE_SCOPE")
        require(row["domain_id"] in ds and row["production_send"] == row["production_receive"] == "false",
                "PRODUCTION_MUST_OFF")
    require(set(vs) == {f"V{i:02d}" for i in range(1, 41)}, "PLANNED_VECTOR_COUNT")
    for key, row in vs.items():
        require(row["domain_id"] in {*ds, "ALL"} and row["status"] == "NOT_RUN", "UNRUN_VECTOR_SCOPE")
        require(row["planned_phase"] == ("NATIVE_READ_ONLY" if int(key[1:]) <= 5 else "F1_LATER"),
                "UNRUN_VECTOR_PHASE")
        if int(key[1:]) <= 5:
            require(row["domain_id"] == "measurement.weight", "UNRUN_VECTOR_SCOPE")
    for row in [*domains, *profiles, *vectors]:
        refs = row["evidence"].split(",")
        require(len(refs) == len(set(refs)) and set(refs) <= set(ls), "UNRESOLVED_EVIDENCE")
    require([x["domain_id"] for x in domains if x["preparation_state"] == "PREPARE_FIRST_READONLY"] ==
            ["measurement.weight"], "FIRST_SCOPE")
    require([x["profile_id"] for x in profiles if x["preparation_state"] == "PREPARE_FIRST_READONLY"] ==
            ["native.self-manual.weight"], "FIRST_SCOPE")
    return True

def check_mutations(tables):
    checks = [
        ("domain_send_on", 0, 0, "production_send", "true", "PRODUCTION_MUST_OFF"),
        ("domain_receive_on", 0, 0, "production_receive", "true", "PRODUCTION_MUST_OFF"),
        ("invent_wire_version", 0, 0, "schema_status", "1", "FROZEN_DOMAIN_SCOPE"),
        ("fallback_to_r0", 0, 3, "legacy_r0_shape_label_only", "weight", "FROZEN_DOMAIN_SCOPE"),
        ("split_original_bp_group", 0, 3, "atomic_group", "one component split", "FROZEN_DOMAIN_SCOPE"),
        ("unknown_domain", 0, 0, "domain_id", "unsupported.anything", "UNAPPROVED_DOMAIN"),
        ("wrong_typed_profile", 1, 0, "domain_id", "care.medication", "FROZEN_SOURCE_SCOPE"),
        ("promote_synthetic_hc", 1, 3, "preparation_state", "PREPARE_FIRST_READONLY", "FROZEN_SOURCE_SCOPE"),
        ("profile_production_on", 1, 3, "production_receive", "true", "PRODUCTION_MUST_OFF"),
        ("unknown_profile", 1, 0, "profile_id", "unsupported.route", "UNAPPROVED_PROFILE"),
        ("claim_planned_pass", 2, 0, "status", "PASS", "UNRUN_VECTOR_SCOPE"),
        ("wrong_initial_domain", 2, 0, "domain_id", "care.medication", "UNRUN_VECTOR_SCOPE"),
        ("premature_later_phase", 2, 6, "planned_phase", "NATIVE_READ_ONLY", "UNRUN_VECTOR_PHASE"),
        ("bad_evidence_alias", 2, 0, "evidence", "NOT_A_LOCK", "UNRESOLVED_EVIDENCE"),
        ("add_second_protocol", 0, 0, "extra_protocol", "OTHER", "UNAPPROVED_FIELD"),
    ]
    results = []
    for name, tbl, idx, key, value, expected in checks:
        xs = copy.deepcopy(tables)
        xs[tbl][idx][key] = value
        try:
            check_manifest(*xs)
        except ValueError as e:
            require(str(e) == expected, f"{name} expected {expected}, got {e}")
            results.append(f"manifest-negative {name}: {e}")
        else:
            raise AssertionError(f"mutation unexpectedly accepted: {name}")
    xs = copy.deepcopy(tables)
    xs[0].append(copy.deepcopy(xs[0][0]))
    try:
        check_manifest(*xs)
    except ValueError as e:
        require(str(e) == "DUPLICATE_KEY", str(e))
        results.append("manifest-negative duplicate_domain: DUPLICATE_KEY")
    else:
        raise AssertionError("duplicate accepted")
    return results

def check_r0(frozen_root, lock, domains):
    ls = index(lock, "id")
    for key in R0_LOCK_IDS:
        s = ls[key]
        path = frozen_root / s["commit"] / s["path"]
        actual = subprocess.check_output(["git", "hash-object", "--no-filters", str(path)], text=True).strip()
        require(actual == s["git_blob"], f"frozen R0 blob mismatch: {key}")
        print(f"r0-blob {key}: {actual}")
    s = ls["R0-ORACLE"]
    spec = importlib.util.spec_from_file_location("frozen_r0", frozen_root / s["commit"] / s["path"])
    r0 = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(r0)
    r0.packaged_zones()  # exact embedded old tzdata requirement
    schema = r0.Draft202012Validator(r0.load("batch.schema.json"))
    gold = {case["id"]: case for case in r0.load("golden.json")}
    for name in OLD_IDS:
        fixture = gold[name]
        actual = r0.validate(r0.wire_json(json.dumps(fixture["batch"])), schema)
        require(actual == [fixture["projection"]], f"positive control mismatch: {name}")
        print(f"legacy-control {name}: exact projection")
    def reject(batch, expected, label):
        try:
            r0.validate(r0.wire_json(json.dumps(batch)), schema)
        except r0.Invalid as exc:
            require(str(exc) == expected, f"{label}: {exc} != {expected}")
            print(f"legacy-negative {label}: {exc}")
        else:
            raise AssertionError(f"legacy unexpectedly accepted {label}")
    for d in domains:
        base = gold["weight"]["batch"]
        domain = d["domain_id"]
        batch = copy.deepcopy(base)
        batch["events"][0]["payload"]["kind"] = domain
        reject(batch, "SCHEMA", f"kind/{domain}")
        batch = copy.deepcopy(base)
        batch["source"]["namespace"] = domain
        reject(batch, "SOURCE", f"namespace/{domain}")
    # This generic oracle deliberately does not implement the exact device=true
    # Rust policy. The test is not a claim about native R3 device admission.
    b = copy.deepcopy(gold["weight"]["batch"])
    b["source"]["namespace"] = "android.manual.weight"
    b["source"]["channel"] = "device_bridge"
    reject(b, "SOURCE", "generic-oracle-not-r3")
    print(f"LEGACY_RESULT {len(OLD_IDS)} positive controls; {len(domains)*2} new registry-label negatives; 1 generic-only policy-boundary negative")

def main():
    require(len(sys.argv) == 2, "usage: python check.py <frozen-root>")
    tables = [rows(n) for n in ("registry-domains.tsv", "source-profiles.tsv", "future-vectors.tsv", "source-lock.tsv")]
    require(check_manifest(*tables), "manifest invalid")
    print(f"MANIFEST frozen domains={len(tables[0])}, profiles={len(tables[1])}, future-NOT_RUN={len(tables[2])}, source-lock rows={len(tables[3])}, all send/receive false")
    results = check_mutations(tables)
    print("\n".join(results))
    print(f"MANIFEST_NEGATIVE_RESULT {len(results)}/{len(results)} rejected")
    check_r0(pathlib.Path(sys.argv[1]), tables[3], tables[0])
    print("BOUNDARY: documentation/static and frozen generic R0 oracle only; OD1 future native vectors NOT_RUN")

if __name__ == "__main__":
    main()
