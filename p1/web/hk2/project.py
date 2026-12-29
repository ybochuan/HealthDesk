"""Build-only projection of the verified synthetic HK1 package. No runtime file access."""
from contextlib import closing
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "core/medical-reference"))
import knowledge as hk


def project():
    package = hk.candidate(sample=True)
    with closing(hk.open_candidate(package, sample=True)) as db:
        domains = [dict(id=key, zh=zh, en=en) for key, zh, en in hk.DOMAINS]
        sources = [dict(json.loads(meta), stage=stage) for meta, stage in db.execute(
            "SELECT metadata,stage FROM sources ORDER BY id")]
        entries = []
        for key, domain, kind, zh, en, legacy, terms in db.execute("""
            SELECT id,domain,kind,title_zh,title_en,legacy,terms
            FROM entries JOIN lookup ON entry=id ORDER BY id"""):
            original = json.loads(legacy or "{}")
            sections = [json.loads(content) for content, in db.execute(
                "SELECT content FROM sections WHERE entry=? AND status!='rights-hold' ORDER BY position", (key,))]
            refs = [s for s, in db.execute("SELECT source FROM entry_sources WHERE entry=? ORDER BY source", (key,))]
            held = db.execute("SELECT 1 FROM sections WHERE entry=? AND status='rights-hold'", (key,)).fetchone()
            state = "hold" if held else "pending" if kind == "metric" else "demo"
            entries.append(dict(state=state, id=key, domain=domain, kind=kind, zh=zh, en=en, terms=terms,
                                unit=original.get("unit", ""), category=original.get("category", ""),
                                aliases=original.get("aliases", []), sections=sections, refs=refs))
        return dict(domains=domains, entries=entries, sources=sources, hash=hk.sha256(package).hexdigest())


if __name__ == "__main__":
    print(json.dumps(project(), ensure_ascii=True, separators=(",", ":")))
