"""R0 synthetic contract oracle. No database, network, accounts or runtime imports."""
import copy
from datetime import date, datetime, time, timedelta, timezone
from decimal import Decimal
import json
from pathlib import Path
import sys
from zoneinfo import ZoneInfo, ZoneInfoNotFoundError

from jsonschema import Draft202012Validator

HERE = Path(__file__).resolve().parent / "fixtures" / "mobile-ingest-r0"
UTC = timezone.utc
# Test adapter registry only; no claim that a vendor/platform is integrated.
SOURCES = {"fixture.scale", "fixture.sleep", "fixture.pedometer"}


class Invalid(ValueError):
    pass


def require(condition, code):
    if not condition:
        raise Invalid(code)


def unique_keys(pairs):
    obj = {}
    for k, v in pairs:
        require(k not in obj, "DUPLICATE_KEY")
        obj[k] = v
    return obj


def load(name):
    return json.loads((HERE / name).read_text(encoding="utf-8"), object_pairs_hook=unique_keys)


def utc(s):
    try:
        return datetime.strptime(s, "%Y-%m-%dT%H:%M:%S.%fZ").replace(tzinfo=UTC)
    except ValueError:
        raise Invalid("TIME") from None


def stamp(s):
    u = utc(s["utc"])
    offset, zone = s["offset_min"], s["zone"]
    if zone is not None:
        try:
            local = u.astimezone(ZoneInfo(zone))
        except (ValueError, ZoneInfoNotFoundError, OverflowError):
            raise Invalid("TIME") from None
        require(offset is not None and local.utcoffset() == timedelta(minutes=offset), "TIME")
        return u, local
    return u, None if offset is None else u.astimezone(timezone(timedelta(minutes=offset)))


def project(p):
    if p["kind"] == "weight":
        _, local = stamp(p["at"])
        v = None if p["value"] is None else Decimal(p["value"])
        if v is not None:
            v = v / (1000 if p["unit"] == "g" else 1)
        return {"date": local.date().isoformat() if local else None,
                "kilograms": None if v is None else format(v.normalize(), "f")}

    start, local_start = stamp(p["start"])
    end, local_end = stamp(p["end"])
    require(start < end, "INTERVAL")
    minutes = (end - start).total_seconds() / 60
    if p["kind"] == "daily_steps":
        # Exact interval, not 86400 s. Reject a day without the specified midnights.
        zone = p["start"]["zone"]
        require(zone is not None and zone == p["end"]["zone"], "DAY")
        try:
            day = date.fromisoformat(p["date"])
            following = day + timedelta(days=1)
        except (ValueError, OverflowError):
            raise Invalid("DAY") from None
        for actual, target in ((local_start, day), (local_end, following)):
            require(actual.date() == target and actual.time() == time.min and actual.fold == 0, "DAY")
        return {"date": p["date"], "elapsed_minutes": minutes, "count": p["value"]}

    prev, staged = start, 0
    for stage in p["stages"] or []:
        a, b = utc(stage["start"]), utc(stage["end"])
        require(prev <= a < b <= end, "STAGES")
        prev, staged = b, staged + (b - a).total_seconds() / 60
    return {"date": local_end.date().isoformat() if local_end else None, "elapsed_minutes": minutes,
            "staged_minutes": None if p["stages"] is None else staged}


def id_tuple(e):
    return tuple(sorted(e["identity"].items()))


def validate(b, schema):
    require(schema.is_valid(b), "SCHEMA")
    require(b["source"]["namespace"] in SOURCES, "SOURCE")
    ids, views = set(), []
    for e in b["events"]:
        ident = id_tuple(e)
        require(ident not in ids, "DUPLICATE_ID")
        ids.add(ident)
        if "source_modified_utc" in e:
            utc(e["source_modified_utc"])
        views.append(project(e["payload"]))
    return views


def edited(case, by_id):
    b = copy.deepcopy(by_id[case["base"]]["batch"])
    for key, value in [*case.get("set", {}).items(), *((p, Ellipsis) for p in case.get("remove", []))]:
        target = b
        parts = key.split(".")
        for part in parts[:-1]:
            target = target[int(part) if isinstance(target, list) else part]
        last = int(parts[-1]) if isinstance(target, list) else parts[-1]
        if value is Ellipsis:
            del target[last]
        else:
            target[last] = copy.deepcopy(value)
    return b


class Ledger:
    """Small in-memory oracle for the golden vectors; never used to accept real input."""
    def __init__(self):
        self.history = {}
        self.receipts = {}

    def submit(self, member, batch, schema):
        validate(batch, schema)
        src = batch["source"]
        scope = (member, src["namespace"], src["instance"])
        bid = (*scope, batch["batch_id"])
        if bid in self.receipts:
            saved_batch, receipt = self.receipts[bid]
            return ("replayed", receipt) if saved_batch == batch else ("batch_conflict", None)
        changes, outcomes = {}, []
        for e in batch["events"]:
            k = (*scope, id_tuple(e))
            old = self.history[k][-1] if k in self.history else None
            if old is None:
                outcome = "inserted"
            elif old == e:
                outcome = "unchanged"
            elif None in (e["revision"], old["revision"]):
                return "needs_review", None
            elif e["revision"] < old["revision"]:
                return "stale", None
            elif e["revision"] == old["revision"]:
                return "revision_conflict", None
            else:
                outcome = "revised"
            outcomes.append(outcome)
            if outcome != "unchanged":
                changes[k] = e
        for k, e in changes.items():
            self.history.setdefault(k, []).append(e)
        receipt = {"batch_id": batch["batch_id"], "items": outcomes}
        self.receipts[bid] = (batch, receipt)
        return ",".join(outcomes), receipt


def check(actual, expected, case):
    if actual != expected:
        raise AssertionError(f"{case}: {actual!r} != {expected!r}")


def main():
    definition, gold, cases = load("batch.schema.json"), load("golden.json"), load("scenarios.json")
    Draft202012Validator.check_schema(definition)
    schema = Draft202012Validator(definition)
    by_id = {g["id"]: g for g in gold}
    all_ids = [g["id"] for g in [*gold, *cases["invalid"], *cases["sequences"]]]
    check(len(all_ids), len(set(all_ids)), "unique case ids")
    for example in gold:
        check(validate(example["batch"], schema), [example["projection"]], example["id"])
    for case in cases["invalid"]:
        try:
            validate(edited(case, by_id), schema)
        except Invalid as exc:
            check(str(exc), case["expect"], case["id"])
        else:
            raise AssertionError(f"{case['id']}: invalid input accepted")
    for case in cases["sequences"]:
        ledger, originals = Ledger(), {}
        for a in case["attempts"]:
            batch = edited(a, by_id)
            outcome, receipt = ledger.submit(a["context"], batch, schema)
            check(outcome, a["expect"], case["id"])
            src = batch["source"]
            key = (a["context"], src["namespace"], src["instance"], batch["batch_id"])
            if outcome == "replayed":
                check(receipt, originals[key], "original receipt on replay")
            elif receipt is not None:
                originals[key] = copy.deepcopy(receipt)
        counts = dict(entities=len(ledger.history), versions=sum(map(len, ledger.history.values())),
                      receipts=len(ledger.receipts))
        check(counts, case["expected_counts"], case["id"])
    try:
        json.loads('{"unit":"kg","unit":"g"}', object_pairs_hook=unique_keys)
    except Invalid as exc:
        check(str(exc), "DUPLICATE_KEY", "duplicate JSON member")
    else:
        raise AssertionError("duplicate JSON member not rejected")
    print(f"PASS: schema; {len(gold)} projections; {len(cases['invalid'])} invalid batches; "
          f"{len(cases['sequences'])} sequences / {sum(len(c['attempts']) for c in cases['sequences'])} attempts; duplicate JSON member")
    return 0


if __name__ == "__main__":
    sys.exit(main())
