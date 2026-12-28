"""Negative fixtures only: exercise exact frozen R0 oracle, not an OD1 wire implementation."""
import copy
import importlib.util
import json
import sys
from pathlib import Path

if len(sys.argv) != 2:
    raise SystemExit("usage: r0_refusal.py <frozen repo root>")
p = Path(sys.argv[1]) / "p0" / "verify_mobile_contract.py"
spec = importlib.util.spec_from_file_location("frozen_r0", p)
r0 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(r0)
schema = r0.Draft202012Validator(r0.load("batch.schema.json"))
base = r0.load("golden.json")[0]["batch"]
cases = {}
for label, alter in (
    ("new_version", lambda b: b.update(schema_version=2)),
    ("new_envelope_field", lambda b: b.update(protocol="OD1")),
    ("new_typed_fact", lambda b: b["events"][0]["payload"].update(kind="blood_pressure")),
    ("new_action", lambda b: b["events"][0].update(operation="tombstone")),
):
    b = copy.deepcopy(base)
    alter(b)
    cases[label] = b
for label, batch in cases.items():
    try:
        r0.validate(r0.wire_json(json.dumps(batch)),schema)
    except r0.Invalid as exc:
        assert str(exc) == "SCHEMA", (label, str(exc))
        print(label + "\tSCHEMA")
    else:
        raise AssertionError(label + " was not rejected")
print(f"PASS {len(cases)}/{len(cases)} exact R0 refusals")
