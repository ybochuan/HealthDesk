"""Offline HK4 editorial review only. No approval or package writer."""
import argparse
from datetime import date
import json
from pathlib import Path
import re
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "p1/core/medical-reference"))
import knowledge

SNAPSHOTS = {
    1: "ed6516055a266c264dd2bbc83127101ae4984eac9c80293ef51a04b7cff25854",
    2: "b015e988b9f3adc9aa206c35958e986f31b8428616d60b4cc110548b801ad041",
}


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate field")
    return obj


def load(number=1):
    filename = {1: "drafts.json", 2: "second.json"}[number]
    return json.loads((HERE / filename).read_text("utf-8"), object_pairs_hook=unique)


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


def validate(batch, number=1):
    require(set(batch) == {"limits", "audience", "checkedAt", "reviews", "publishers", "sources", "articles"}
            and batch["audience"] == "adult" and batch["reviews"] ==
            dict.fromkeys(("editorial", "medical", "bilingual", "rights")), "draft only")
    sources, publishers = batch["sources"], batch["publishers"]
    for pub in publishers.values():
        require(set(pub) == {"region", "policy", "rights"} and plain(pub["rights"])
                and isinstance(pub["policy"], str) and pub["policy"].startswith("https://"), "policy")
    for src in sources.values():
        require(set(src) == {"type", "publisher", "title", "url", "pageDate"}
                and src["publisher"] in publishers and plain(src["title"])
                and src["url"].startswith("https://"), "citation")
        if number == 2:
            stamp = src["pageDate"]
            require(isinstance(stamp, str) and re.fullmatch(r"\d{4}-\d{2}-\d{2}", stamp)
                    and date.fromisoformat(stamp) <= date.fromisoformat(batch["checkedAt"]), "page date")
    topics = {group: {t["id"] for t in rows} for group, rows in knowledge.topics().items()}
    domains = {d for d, _, _ in knowledge.DOMAINS}
    if number == 2:
        domains = {"metrics", "prevention"}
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
    require(used == set(sources) and covered == domains and groups == (topics["sexual"] if number == 1 else set()), "coverage")


def check(batch):
    validate(batch)
    require(knowledge.canonical_hash(batch) == SNAPSHOTS[1], "draft snapshot changed")
    return batch["articles"]


def check_second(first, second):
    previous = check(first)
    validate(second, 2)
    for field in ("id", "topic"):
        values = [a[field] for a in previous + second["articles"]
                  if field == "id" or a["domain"] == "metrics"]
        require(len(values) == len(set(values)), "duplicate " + field)
    for group in ("sources", "publishers"):
        for key in first[group].keys() & second[group].keys():
            require(first[group][key] == second[group][key], "conflicting " + group)
    require(knowledge.canonical_hash(second) == SNAPSHOTS[2], "second snapshot changed")
    return second["articles"]


def sheet(batch, number=1):
    articles = check(batch) if number == 1 else check_second(load(), batch)
    lines = [f"# HK4 成人科普初稿 · 第 {number} 批 · 禁止分发", "",
             "**来源含美国 CDC，原资料可在其官网免费获取。引用和链接不表示 CDC、ATSDR、HHS 或美国政府认可本产品。**", "",
             "Source: CDC. Materials are freely available on CDC’s website. Use and links imply no "
             "endorsement by CDC, ATSDR, HHS or the US Government.", "",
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
    parser.add_argument("--batch", type=int, choices=(1, 2), default=1)
    args = parser.parse_args()
    batch = load(args.batch)
    articles = check(batch) if args.batch == 1 else check_second(load(), batch)
    if args.sheet:
        sys.stdout.buffer.write(sheet(batch, args.batch).encode("utf-8"))
    else:
        print(f"{len(articles)} drafts, {sum(len(a['sections']) for a in articles)} sections, "
              f"{len(batch['sources'])} sources, 0 approved")
