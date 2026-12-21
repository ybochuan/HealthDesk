"""R0 synthetic contract oracle. No database, network, accounts or runtime imports."""
import copy
from datetime import date, datetime, time, timedelta, timezone
from decimal import Decimal, InvalidOperation
from functools import lru_cache
from importlib.resources import files
import json
from pathlib import Path
import sys
from zoneinfo import ZoneInfo

from jsonschema import Draft202012Validator
import tzdata

HERE = Path(__file__).resolve().parent / "fixtures" / "mobile-ingest-r0"
UTC = timezone.utc
MAX_SAFE_INTEGER = 9_007_199_254_740_991
MAX_WIRE_BYTES = 2 * 1024 * 1024
TZDATA_VERSION = "2026.6"
IANA_VERSION = "2026f"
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
    # The outer fixture envelopes also contain EXPECTED floating display values.
    # Protocol inputs themselves use wire_json(), never the fixture loader.
    return json.loads((HERE / name).read_text(encoding="utf-8"), object_pairs_hook=unique_keys)


def exact_integer(token):
    # JSON has already validated the number syntax. Exact zero stays zero
    # even when the exponent does not fit Decimal's implementation limits.
    coefficient, exponent_marker, _ = token.lower().partition("e")
    if exponent_marker and not coefficient.strip("-0."):
        return 0
    try:
        value = Decimal(token)
    except InvalidOperation:
        raise Invalid("SCHEMA") from None
    require(-MAX_SAFE_INTEGER <= value <= MAX_SAFE_INTEGER and value == value.to_integral_value(), "SCHEMA")
    return int(value)


def reject_constant(_token):
    raise Invalid("JSON")


def wire_json(raw):
    try:
        # json.loads accepts UTF-16/32 if passed bytes. The wire contract does not.
        wire = raw.encode("utf-8") if isinstance(raw, str) else raw
        require(len(wire) <= MAX_WIRE_BYTES, "TOO_LARGE")
        value = json.loads(wire.decode("utf-8"), object_pairs_hook=unique_keys, parse_float=exact_integer,
                           parse_int=exact_integer, parse_constant=reject_constant)
        # Escaping an invalid Unicode scalar does not make it valid UTF-8 text.
        json.dumps(value, ensure_ascii=False).encode("utf-8")
    except (json.JSONDecodeError, UnicodeError, RecursionError):
        raise Invalid("JSON") from None
    return value


@lru_cache(maxsize=1)
def packaged_zones():
    if (tzdata.__version__, tzdata.IANA_VERSION) != (TZDATA_VERSION, IANA_VERSION):
        raise SystemExit(f"Expected Python tzdata {TZDATA_VERSION} / IANA {IANA_VERSION}")
    return frozenset(files("tzdata").joinpath("zones").read_text(encoding="utf-8").splitlines())


@lru_cache(maxsize=64)
def iana_zone(name):
    require(name in packaged_zones(), "TIME")
    path = files("tzdata.zoneinfo").joinpath(*name.split("/"))
    with path.open("rb") as stream:
        return ZoneInfo.from_file(stream, key=name)


def utc(s):
    try:
        return datetime.strptime(s, "%Y-%m-%dT%H:%M:%S.%fZ").replace(tzinfo=UTC)
    except ValueError:
        raise Invalid("TIME") from None


def stamp(s):
    u = utc(s["utc"])
    offset, zone = s["offset_min"], s["zone"]
    try:
        if zone is not None:
            local = u.astimezone(iana_zone(zone))
            require(offset is not None and local.utcoffset() == timedelta(minutes=offset), "TIME")
        else:
            local = None if offset is None else u.astimezone(timezone(timedelta(minutes=offset)))
    except (ValueError, OverflowError):
        raise Invalid("TIME") from None
    return u, local


def elapsed_ms(start, end):
    delta = end - start
    return delta.days * 86_400_000 + delta.seconds * 1000 + delta.microseconds // 1000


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
    minutes = elapsed_ms(start, end) / 60_000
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
        prev, staged = b, staged + elapsed_ms(a, b)
    return {"date": local_end.date().isoformat() if local_end else None, "elapsed_minutes": minutes,
            "staged_minutes": None if p["stages"] is None else staged / 60_000}


def id_tuple(e):
    return tuple(sorted(e["identity"].items()))


def validate_shape(b, schema):
    require(schema.is_valid(b), "SCHEMA")
    require(b["source"]["namespace"] in SOURCES, "SOURCE")
    # Validate batch metadata before receipt lookup or measurement projection,
    # in the same order as Rust read_batch. Historical replays skip projection.
    ids = set()
    for e in b["events"]:
        ident = id_tuple(e)
        require(ident not in ids, "DUPLICATE_ID")
        ids.add(ident)
        if "source_modified_utc" in e:
            utc(e["source_modified_utc"])


def project_batch(b):
    return [project(e["payload"]) for e in b["events"]]


def validate(b, schema):
    validate_shape(b, schema)
    return project_batch(b)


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
        validate_shape(batch, schema)
        src = batch["source"]
        scope = (member, src["namespace"], src["instance"])
        bid = (*scope, batch["batch_id"])
        if bid in self.receipts:
            saved_batch, receipt = self.receipts[bid]
            return ("replayed", receipt) if saved_batch == batch else ("batch_conflict", None)
        project_batch(batch)
        changes, outcomes = {}, []
        for e in batch["events"]:
            k = (*scope, id_tuple(e))
            old = self.history[k][-1] if k in self.history else None
            if old is None:
                outcome = "inserted"
            elif old["payload"]["kind"] != e["payload"]["kind"]:
                return "needs_review", None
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
    packaged_zones()
    definition, gold, cases = load("batch.schema.json"), load("golden.json"), load("scenarios.json")
    raw_cases = load("raw-cases.json")
    Draft202012Validator.check_schema(definition)
    schema = Draft202012Validator(definition)
    by_id = {g["id"]: g for g in gold}
    all_ids = [g["id"] for g in [*gold, *cases["invalid"], *cases["sequences"], *raw_cases]]
    check(len(all_ids), len(set(all_ids)), "unique case ids")
    ledger = Ledger()
    for example in gold:
        batch = wire_json(json.dumps(example["batch"], ensure_ascii=False))
        check(validate(batch, schema), [example["projection"]], example["id"])
        result, receipt = ledger.submit("all-positive-fixtures", batch, schema)
        check(result, "inserted", example["id"] + " coexistence")
        check(receipt, {"batch_id": batch["batch_id"], "items": ["inserted"]}, example["id"] + " receipt")
    # Byte encodings and the exact 2 MiB boundary, also checked in Rust.
    source = json.dumps(gold[0]["batch"]).encode("utf-8")
    boundary = source.rjust(MAX_WIRE_BYTES, b" ")
    for name, raw, expected in (
        ("utf8-limit", boundary, "accepted"),
        ("utf8-over-limit", b" " + boundary, "TOO_LARGE"),
        ("utf8-bom", b"\xef\xbb\xbf" + source, "JSON"),
        ("utf16", source.decode("utf-8").encode("utf-16"), "JSON"),
        ("utf32", source.decode("utf-8").encode("utf-32"), "JSON"),
    ):
        try:
            validate(wire_json(raw), schema)
            result = "accepted"
        except Invalid as exc:
            result = str(exc)
        check(result, expected, name)
    for case in raw_cases:
        try:
            batch = wire_json(case["source"])
            validate(batch, schema)
            actual = "accepted"
        except Invalid as exc:
            actual = str(exc)
        check(actual, case["expect"], case["id"])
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
    print(f"PASS: IANA {IANA_VERSION}; schema; {len(gold)} coexisting projections; "
          f"{len(cases['invalid'])} invalid batches; {len(raw_cases)} raw JSON vectors + 5 wire cases; "
          f"{len(cases['sequences'])} sequences / {sum(len(c['attempts']) for c in cases['sequences'])} attempts")
    return 0


if __name__ == "__main__":
    sys.exit(main())
