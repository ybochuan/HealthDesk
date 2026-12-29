"""HK1 local engineering fixture. No installer, signing path or publishing mode."""
from contextlib import closing
from hashlib import sha256
import json
import sqlite3
import unicodedata

import build
from maintenance_inventory import canonical_hash, index_by_id, inventory

HERE = build.HERE
DOCS = HERE.parents[2] / "docs"
CATALOG = "0717f2fa177689fb31b109765edd88311695e40567c69e43d0ee1537c4b2e8d3"
AUDIT = "9084ab0bb7a1c5c16f21c1d85982c9abce8da27167eba045f35a713833b80f2d"
DOMAINS = [
    ("metrics", "健康指标", "Metrics"), ("prevention", "疾病与预防", "Disease and prevention"),
    ("training", "运动与训练", "Exercise and training"), ("nutrition", "营养与代谢", "Nutrition and metabolism"),
    ("sleep", "睡眠与心理", "Sleep and mental health"), ("men", "男性健康", "Men's health"),
    ("women", "女性健康", "Women's health"), ("sexual", "两性与性健康", "Sexual health"),
]
SCHEMA = """
PRAGMA application_id=0x48444B32;
PRAGMA user_version=2;
PRAGMA foreign_keys=ON;
CREATE TABLE manifest(family TEXT, schema_version INTEGER, version INTEGER, minimum_reader INTEGER,
 sequence INTEGER, profile TEXT, catalog_hash TEXT, audit_hash TEXT);
CREATE TABLE categories(id TEXT PRIMARY KEY, zh TEXT, en TEXT) WITHOUT ROWID;
CREATE TABLE sources(id TEXT PRIMARY KEY, metadata TEXT, evidence TEXT, distribution TEXT, stage TEXT) WITHOUT ROWID;
CREATE TABLE entries(id TEXT PRIMARY KEY, domain TEXT REFERENCES categories, kind TEXT,
 title_zh TEXT, title_en TEXT, legacy TEXT, revision TEXT) WITHOUT ROWID;
CREATE TABLE entry_sources(entry TEXT REFERENCES entries, source TEXT REFERENCES sources,
 PRIMARY KEY(entry,source)) WITHOUT ROWID;
CREATE TABLE sections(id TEXT PRIMARY KEY, entry TEXT REFERENCES entries, position INTEGER,
 digest TEXT, status TEXT, content TEXT, confirmed_locator TEXT, clinical_reviewer TEXT,
 UNIQUE(entry,position)) WITHOUT ROWID;
CREATE TABLE relations(entry TEXT REFERENCES entries, target TEXT REFERENCES entries,
 PRIMARY KEY(entry,target)) WITHOUT ROWID;
CREATE TABLE lookup(entry TEXT PRIMARY KEY REFERENCES entries, terms TEXT) WITHOUT ROWID;
CREATE TABLE rules(id TEXT PRIMARY KEY, entry TEXT, source TEXT, matched INTEGER, evidence TEXT,
 FOREIGN KEY(entry,source) REFERENCES entry_sources) WITHOUT ROWID;
"""


def frozen(path, digest):
    build.need(path.stat().st_size <= build.MAX, "author size")
    raw = path.read_bytes().replace(b"\r\n", b"\n")
    build.need(sha256(raw).hexdigest() == digest, "author revision")
    return raw


def author():
    raw = frozen(HERE / "catalog.json", CATALOG)
    audit = json.loads(frozen(DOCS / "quality/medical-reference-source-audit-20261229.json", AUDIT))
    data = json.loads(raw, object_pairs_hook=build.unique_pairs)
    build.validate(data)
    inv = inventory(raw)
    build.need(audit["catalogSha256"] == inv["catalogSha256"] and not audit["releaseApproved"], "audit")
    for group, key, digest in (("sources", "sourceId", "metadataSha256"), ("rules", "ruleId", "contentSha256")):
        rows = index_by_id(inv[group])
        for item in audit[group]:
            build.need(rows[item[key]][digest] == item[digest], "evidence revision")
    return data, audit


def populate(db, data, audit):
    db.executescript(SCHEMA)
    db.execute("INSERT INTO manifest VALUES('healthdesk.hk.local',2,1,2,1,'engineering',?,?)", (CATALOG, AUDIT))
    db.executemany("INSERT INTO categories VALUES(?,?,?)", DOMAINS)
    checks = {s["sourceId"]: s for s in audit["sources"]}
    rules = {r["ruleId"]: r for r in audit["rules"]}
    build.need(set(TITLES).isdisjoint(checks) and set(TITLES) | set(checks) == set(index_by_id(data["sources"])), "source coverage")
    for source in data["sources"]:
        sid = source["id"]
        stage = "initial" if sid in checks else "title-only" if TITLES[sid] else "unavailable"
        evidence = checks.get(sid, {"attempted": "2026-12-29", "pageTitle": TITLES.get(sid),
                                    "metadataSha256": canonical_hash(source), "rights": "unknown"})
        db.execute("INSERT INTO sources VALUES(?,?,?,'blocked',?)",
                   (sid, build.encoded(source), build.encoded(evidence), stage))
    for row in data["indicators"]:
        iid = row["id"]
        db.execute("INSERT INTO entries VALUES(?,'metrics','metric',?,?,?,?)",
                   (iid, row["nameZh"], row["nameEn"], build.encoded(row), canonical_hash(row)))
        db.executemany("INSERT INTO entry_sources VALUES(?,?)", [(iid, s) for s in row["sourceIds"]])
        hold = {"nlm-temperature", "nlm-urine-sg"}.intersection(row["sourceIds"])
        for n, section in enumerate(row["sections"], 1):
            db.execute("INSERT INTO sections VALUES(?,?,?,?,?,?,NULL,NULL)",
                       (f"{iid}:{n}", iid, n, canonical_hash(section),
                        "rights-hold" if hold else "pending", build.encoded(section)))
        terms = [iid, row["nameZh"], row["nameEn"], *row["aliases"], *PINYIN.get(iid, [])]
        if not hold:
            terms.extend(value for section in row["sections"] for value in section.values())
        db.execute("INSERT INTO lookup VALUES(?,?)", (iid, fold("\x1f".join(terms))))
        for rule in row["rules"]:
            check = rules[rule["id"]]
            build.need(rule["status"] == "informational" and rule["sourceId"] == check["sourceId"], "rule")
            db.execute("INSERT INTO rules VALUES(?,?,?,?,?)", (rule["id"], iid, rule["sourceId"],
                       check["sourceMatch"] == "numeric_boundary_unit_core_context_match", build.encoded(check)))


def candidate(*, sample=False):
    with closing(sqlite3.connect(":memory:")) as db:
        data, audit = author()
        populate(db, data, audit)
        if sample:
            add_sample(db, data)
        db.commit()
        package = db.serialize()
        build.need(len(package) <= build.MAX, "size")
        return package


def compile_pair(legacy):
    build.need(not legacy.exists(), "existing output")
    build.build(author()[0], legacy)
    return candidate()


def open_candidate(package, *, sample=False):
    # Only accept a byte-identical rebuild from pinned local inputs before SQLite parses anything.
    build.need(type(package) is bytes and 0 < len(package) <= build.MAX and package == candidate(sample=sample), "unknown package")
    db = sqlite3.connect(":memory:")
    try:
        db.deserialize(package)
        db.execute("PRAGMA trusted_schema=OFF")
        db.execute("PRAGMA query_only=ON")
        return db
    except Exception:
        db.close()
        raise

# URL and publisher are already in the pinned catalog. No authorization implied.
TITLES = {
    "aha-home-bp": "Home Blood Pressure Monitoring | American Heart Association",
    "nlm-lipid": "Cholesterol Levels: MedlinePlus Medical Test",
    "nlm-tg": "Triglycerides Test: MedlinePlus Medical Test",
    "nlm-plt": "Platelet Tests: MedlinePlus Medical Test",
    "nlm-liver": "Liver Function Tests: MedlinePlus Medical Test",
    "nlm-alt": "ALT Blood Test: MedlinePlus Medical Test",
    "nlm-ast": "AST Test: MedlinePlus Medical Test",
    "nlm-ggt": "Gamma-glutamyl Transferase (GGT) Test: MedlinePlus Medical Test",
    "nlm-creatinine": "Creatinine Test: MedlinePlus Medical Test",
    "niddk-egfr": "eGFR Equations for Adults - NIDDK",
    "niddk-uacr": "Assess Urine Albumin - NIDDK",
    "nlm-uric": "Uric Acid Test: MedlinePlus Medical Test",
    "nlm-uprot": "Protein in Urine: MedlinePlus Medical Test",
    "nlm-ublood": "Blood in Urine: MedlinePlus Medical Test",
    "nhlbi-diary": "Sleep Diary | NHLBI, NIH",
    "aasm-tracker": "Consumer Sleep Technology: An American Academy of Sleep Medicine Position Statement - PubMed",
    "who-activity": "WHO guidelines on physical activity and sedentary behaviour",
    "aha-pulse": "All About Heart Rate | American Heart Association",
    "nhs-weight": None,
    "nlm-hgb": "Hemoglobin Test: MedlinePlus Medical Test",
    "nlm-rbc": "Red Blood Cell (RBC) Count: MedlinePlus Medical Test",
    "nlm-wbc": "White Blood Count (WBC): MedlinePlus Medical Test",
    "nlm-hct": "Hematocrit Test: MedlinePlus Medical Test",
    "cn-physical-activity": "中国人群身体活动指南（2021）",
    "cn-sleep-literacy": None
}
PINYIN = {"bp": ["xueya"], "weight": ["tizhong"], "temp": ["tiwen"], "pulse": ["maibo"]}


def fold(text):
    return unicodedata.normalize("NFKC", text).casefold().strip()


def search(db, query, *, domain=None, kind=None, source=None, offset=0, limit=30):
    if type(query) is not str or len(query) > 128 or not query.isprintable():
        return []
    term = fold(query)
    if not term or len(term) > 128 or not any(c.isalnum() for c in term):
        return []
    if type(limit) is not int or not 1 <= limit <= 50 or type(offset) is not int or not 0 <= offset < 4096:
        return []
    for value in (domain, kind, source):
        if value is not None and (type(value) is not str or len(value) > 96 or not value.isascii()):
            return []
    rows = db.execute("""
        SELECT e.id FROM entries e JOIN lookup l ON e.id=l.entry
        WHERE instr(l.terms, :term)>0 AND (:domain IS NULL OR e.domain=:domain)
        AND (:kind IS NULL OR e.kind=:kind)
        AND (:source IS NULL OR EXISTS(SELECT 1 FROM entry_sources s WHERE s.entry=e.id AND s.source=:source))
        ORDER BY e.id LIMIT :limit OFFSET :offset
    """, dict(term=term, domain=domain, kind=kind, source=source, limit=limit, offset=offset))
    return [row[0] for row in rows]


def topics():
    """Editorial backlog only. Freeze order and compound labels, never infer metric identity."""
    path = DOCS / "health-knowledge/02-medical-indicator-and-sexual-health-expansion-v1.1.md"
    raw = frozen(path, "0f087a11c69a6c845a1e0dbd673da5612a5b4ac8fccef7c562199f9929303fb3")
    result = {"metrics": [], "literacy": [], "sexual": []}
    for line in raw.decode().splitlines():
        if not line.startswith("| "):
            continue
        fields = [f.strip() for f in line.strip("|").split("|")]
        if len(fields) == 4 and fields[1].startswith("P"):
            group, labels = "metrics", fields[3].split("、")
            build.need(len(labels) == int(fields[2]), "topic count")
        elif len(fields) == 2 and ". " in fields[0] and fields[0].split(". ")[0].isdigit():
            group, labels = "sexual", [fields[0].split(". ", 1)[1]]
        elif len(fields) == 2 and fields[0] in ("人体基础","认识疾病","认识医学检查","体检报告阅读",
                                             "常见慢病","用药健康常识","疾病预防与日常保健","就医与应急素养","医学证据与辨识"):
            group, labels = "literacy", [fields[0]]
        else:
            continue
        for label in labels:
            result[group].append(dict(id=f"{group}-{len(result[group])+1:03}", label=label,
                                      priority=fields[1] if group=="metrics" else None,
                                      topic=fields[0], status="proposed"))
    return result


SAMPLE_HASH = "3e73ad1da41c8629c16f5e837a0cd48115e0c1b0f2210b197614021f91f0c5d6"


def sample():
    return json.loads(frozen(HERE / "hk-sample.json", SAMPLE_HASH), object_pairs_hook=build.unique_pairs)


def validate_sample(item, metrics, sources):
    fields = ("titleZh", "titleEn", "bodyZh", "bodyEn")
    build.shape(item, ("id", "domain", "kind", "source", "related", "review", "license", *fields))
    for key in ("id", "domain", "kind", "source"):
        build.ident(item[key])
    build.need(item["id"].startswith("demo-") and item["id"] not in metrics, "fixture id")
    build.need(item["domain"] in {d[0] for d in DOMAINS}, "domain")
    build.need(item["kind"] in ("article", "term", "exercise", "faq", "topic"), "kind")
    build.need(item["source"] in sources and item["review"] == "synthetic" and item["license"] == "blocked", "review")
    build.seq(item["related"], 16)
    for target in item["related"]:
        build.ident(target)
        build.need(target in metrics, "relation")
    build.need(len(set(item["related"])) == len(item["related"]), "duplicate relation")
    for key in fields:
        value = item[key]
        build.txt(value, 256 if key.startswith("title") else 8192)
        build.need(value.isprintable() and not any(x in fold(value) for x in ("<", ">", "://", "javascript:", "data:", "file:")), "plain text")


def add_sample(db, data):
    item = sample()
    validate_sample(item, index_by_id(data["indicators"]), index_by_id(data["sources"]))
    iid = item["id"]
    db.execute("UPDATE manifest SET profile='synthetic'")
    db.execute("INSERT INTO entries VALUES(?,?,?,?,?,NULL,?)",
               (iid, item["domain"], item["kind"], item["titleZh"], item["titleEn"], canonical_hash(item)))
    db.execute("INSERT INTO entry_sources VALUES(?,?)", (iid, item["source"]))
    db.executemany("INSERT INTO relations VALUES(?,?)", [(iid, t) for t in item["related"]])
    content = {key: item[key] for key in ("titleZh", "titleEn", "bodyZh", "bodyEn")}
    db.execute("INSERT INTO sections VALUES(?,?,1,?,'synthetic',?,NULL,NULL)",
               (iid+":1", iid, canonical_hash(content), build.encoded(content)))
    db.execute("INSERT INTO lookup VALUES(?,?)", (iid, fold("\x1f".join(content.values()))))
