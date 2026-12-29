"""Read-only maintenance inventory of catalog JSON; not a clinical/rights validation."""
import argparse
import hashlib
import json
from pathlib import Path


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def canonical_hash(value):
    return hashlib.sha256(json.dumps(value, ensure_ascii=False, sort_keys=True,
                                     separators=(",", ":")).encode("utf-8")).hexdigest()


def required_text(row, key):
    value = row.get(key)
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"missing text: {key}")
    return value


def index_by_id(rows):
    result = {}
    for row in rows:
        key = required_text(row, "id")
        if key in result:
            raise ValueError(f"duplicate id: {key}")
        result[key] = row
    return result


def inventory(raw):
    catalog = json.loads(raw, object_pairs_hook=unique_object)
    if catalog.get("schemaVersion") != 1:
        raise ValueError("unsupported catalog schema")
    sources = index_by_id(catalog["sources"])
    indicators = index_by_id(catalog["indicators"])
    rows, rules = [], []
    inverse = {key: [] for key in sources}
    direct = {key: [] for key in sources}
    rule_ids = set()
    for iid, indicator in indicators.items():
        refs = indicator["sourceIds"]
        if not isinstance(refs, list) or not refs or len(refs) != len(set(refs)):
            raise ValueError(f"invalid source IDs: {iid}")
        if any(sid not in sources for sid in refs):
            raise ValueError(f"unknown source ID: {iid}")
        for sid in refs:
            inverse[sid].append(iid)
        for n, section in enumerate(indicator["sections"], 1):
            if set(section) != {"titleZh", "titleEn", "bodyZh", "bodyEn"}:
                raise ValueError(f"unsupported/missing section fields: {iid}:{n}")
            for key in ("titleZh", "titleEn", "bodyZh", "bodyEn"):
                required_text(section, key)
            content_hash = canonical_hash(section)
            rows.append({"key": f"{iid}:{n}", "indicatorId": iid, "position": n,
                         "titleZh": section["titleZh"], "titleEn": section["titleEn"],
                         "contentSha256": content_hash, "indicatorSourceIds": refs,
                         "review": {"confirmedSourceIds": None, "exactLocator": None,
                                    "clinicalReviewer": None, "clinicalReviewDate": None,
                                    "clinicalStatus": None}})
        for rule in indicator["rules"]:
            rid = required_text(rule, "id")
            sid = required_text(rule, "sourceId")
            if rid in rule_ids or rule["indicatorId"] != iid or sid not in refs:
                raise ValueError(f"invalid rule mapping: {rid}")
            rule_ids.add(rid)
            direct[sid].append(rid)
            rules.append({"id": rid, "indicatorId": iid, "status": required_text(rule, "status"),
                          "declaredSourceId": sid, "declaredLocator": required_text(rule, "locator"),
                          "contentSha256": canonical_hash(rule),
                          "review": {"confirmedSourceId": None, "exactLocator": None,
                                     "clinicalReviewer": None, "clinicalReviewDate": None,
                                     "clinicalStatus": None}})
    source_rows = []
    for sid, source in sources.items():
        metadata = {key: required_text(source, key) for key in
                    ("titleZh", "titleEn", "publisher", "version", "url", "locator")}
        source_rows.append({"id": sid, "declared": metadata, "metadataSha256": canonical_hash(source),
                            "indicatorIds": inverse[sid], "declaredRuleIds": direct[sid],
                            "review": {"checkedAtUtc": None, "checkedBy": None,
                                       "sourceRevisionState": None, "replacementSourceId": None,
                                       "licenseEvidenceUrl": None, "distributionScope": None,
                                       "licenseStatus": None}})
    return {"inventoryVersion": 1, "catalogSchemaVersion": catalog["schemaVersion"],
            "catalogVersion": catalog["version"], "catalogSha256": hashlib.sha256(raw).hexdigest(),
            "counts": {"sources": len(sources), "indicators": len(indicators),
                       "sections": len(rows), "rules": len(rules),
                       "webEditionSources": sum(s["version"].startswith("Web edition") for s in sources.values()),
                       "explicitRuleSources": sum(bool(items) for items in direct.values())},
            "sources": source_rows, "sections": rows, "rules": rules}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--catalog", type=Path, default=Path(__file__).with_name("catalog.json"))
    args = parser.parse_args()
    result = inventory(args.catalog.read_bytes())
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
