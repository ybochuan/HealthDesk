"""Offline HK4 editorial review only. No approval or package writer."""
import argparse
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "p1/core/medical-reference"))
import knowledge

SNAPSHOT = "3c56a4026f54dd61529cbb630bf4faab057466d3f2735115563362be702903ac"


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate field")
    return obj


def load():
    return json.loads((HERE / "drafts.json").read_text("utf-8"), object_pairs_hook=unique)


def require(ok, field):
    if not ok:
        raise ValueError(field)


def plain(s):
    return (isinstance(s, str) and s.strip() and s.isprintable()
            and not re.search(r"[<>\[\]]|://", s))


def bilingual(pair):
    return (isinstance(pair, list) and len(pair) == 2 and all(map(plain, pair))
            and re.search(r"[\u4e00-\u9fff]", pair[0]) and re.search("[a-zA-Z]", pair[1])
            and pair[0] != pair[1])


def validate(batch):
    require(set(batch) == {"limits", "audience", "checkedAt", "reviews", "publishers", "sources", "articles"}
            and batch["audience"] == "adult" and batch["reviews"] ==
            dict.fromkeys(("editorial", "medical", "bilingual", "rights")), "draft only")
    sources, publishers = batch["sources"], batch["publishers"]
    for pub in publishers.values():
        require(set(pub) == {"region", "policy", "rights"} and plain(pub["rights"])
                and (pub["policy"] is None or pub["policy"].startswith("https://")), "policy")
    for src in sources.values():
        require(set(src) == {"type", "publisher", "title", "url", "pageDate"}
                and src["publisher"] in publishers and plain(src["title"])
                and src["url"].startswith("https://"), "citation")
    topics = {group: {t["id"] for t in rows} for group, rows in knowledge.topics().items()}
    domains = {d for d, _, _ in knowledge.DOMAINS}
    require(set(batch["limits"]) == domains and all(map(plain, batch["limits"].values())), "limits")
    ids, used, covered, groups = set(), set(), set(), set()
    for a in batch["articles"]:
        require(set(a) == {"id", "domain", "topic", "title", "sections"}, "article fields")
        key, domain, topic = a["id"], a["domain"], a["topic"]
        require(re.fullmatch("hk4-[a-z-]+", key) and key not in ids and domain in domains, "id")
        ids.add(key)
        covered.add(domain)
        group = "literacy" if domain == "prevention" else domain
        require(topic in topics.get(group, {None}), "topic")
        if domain == "sexual":
            groups.add(topic)
        require(bilingual(a["title"]) and a["sections"], key)
        for section in a["sections"]:
            require(set(section) == {"text", "source", "locator"}
                    and section["source"] in sources and plain(section["locator"])
                    and bilingual(section["text"]), key)
            used.add(section["source"])
    require(used == set(sources) and covered == domains and groups == topics["sexual"], "coverage")


def check(batch):
    validate(batch)
    require(knowledge.canonical_hash(batch) == SNAPSHOT, "draft snapshot changed")
    return batch["articles"]


def sheet(batch):
    articles = check(batch)
    lines = ["# HK4 成人科普初稿 · 禁止分发", "",
             f"机器核对 {batch['checkedAt']}。每篇的编辑、医学、双语与权利审核均待办。", ""]
    for a in articles:
        limit = batch["limits"][a["domain"]]
        lines.extend(["## " + " / ".join(a["title"]), "",
                      " · ".join([a["id"], a["domain"], a["topic"] or "独立选题"]), "",
                      f"适用边界 · {limit}", ""])
        for i, section in enumerate(a["sections"], 1):
            src = batch["sources"][section["source"]]
            name = src["publisher"]
            pub = batch["publishers"][name]
            version = src["pageDate"] or "原页日期待核"
            link = f"[{name} · {src['title']}](<{src['url']}>)"
            policy = f"[许可线索]({pub['policy']})" if pub["policy"] else "许可未知"
            digest = knowledge.canonical_hash([a["id"], a["title"], a["topic"], a["domain"],
                                               i, section, src, pub, limit, batch["checkedAt"], batch["audience"]])
            zh, en = section["text"]
            lines.extend([zh, "", en, "", f"{link} · {src['type']} · {pub['region']} · {version} · {section['locator']}",
                          "", f"{policy} · {pub['rights']}", "",
                          f"段落 {a['id']}#{i} · SHA-256 `{digest}`", ""])
    return "\n".join(lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sheet", action="store_true", help="print bilingual Markdown for review")
    args = parser.parse_args()
    batch = load()
    articles = check(batch)
    if args.sheet:
        sys.stdout.buffer.write(sheet(batch).encode("utf-8"))
    else:
        print(f"{len(articles)} drafts, {sum(len(a['sections']) for a in articles)} sections, "
              f"{len(batch['sources'])} sources, 0 approved")
