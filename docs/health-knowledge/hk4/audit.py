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
    3: "15e8bdd2dc6f46916085719e7432a46936294aa39e6931388fe3fc1b3e333d97",
    4: "abac6d11e88df625d325d20d960196039fea194f9beb1f5e55908d3414e9c2dc",
    5: "d9ccf053436ae54d3cdeb3c5e6b7c96ccca7adff8eb4e996c8f96f934e5d56ae",
    6: "f687f25c35b14045c0eb5e3782e9dfe046362e6324f57a2853ee7ba82440d8b9",
    7: "f8143b82afb86b02e7fc541e13ad1327400c41e4ceecd5905c3787b272093b9c",
    8: "192592381d78d9fb3fd82751203600805e24102f84d19c2a03d4d8bf5e58d023",
    9: "88972dea0b1b5a0a16be73686f19b048f3aad53e12561c44b09577e18bb87aca",
    10: "993f5c76c0a0057af8d15438b497f8fccf8735c80cc020b9ed1efa0d3be3b9c2",
    11: "801dcd6802ed3b6d0fd5046e0524be7b507560b502912b84a8dea7e610eac572",
    12: "a96db2142a273535d7fb3ff31b7ef160d769f2d078d1b444e5fc1df782b6eebf",
    13: "f9cd2ca4e0cd5ce78dd3334bbfcef18dc5125eb4c6819e50a3f0350be6578b67",
    14: "e90e9645f8aa35bc70965af258a03e51eed4324a75771509e229b69ed85c95b3",
}


def unique(pairs):
    obj = dict(pairs)
    if len(obj) != len(pairs):
        raise ValueError("duplicate field")
    return obj


def load(number=1):
    filename = {1: "drafts.json", 2: "second.json", 3: "third.json",
                4: "fourth.json", 5: "fifth.json", 6: "sixth.json",
                7: "seventh.json", 8: "eighth-editorial-candidate.json",
                9: "ninth-editorial-candidate.json",
                10: "tenth-editorial-candidate.json",
                11: "eleventh-editorial-candidate.json",
                12: "twelfth-editorial-candidate.json",
                13: "thirteenth-editorial-candidate.json",
                14: "fourteenth-editorial-candidate.json"}[number]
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


# MedlinePlus hosts both NLM test pages and separately licensed encyclopedia articles.
FOURTH_SOURCES = {
    "NLM": r"https://medlineplus\.gov/lab-tests/[a-z0-9-]+/",
    "A.D.A.M.": r"https://medlineplus\.gov/ency/article/[0-9]+\.htm",
    "AAFP": r"https://www\.aafp\.org/pubs/afp/issues/[0-9]{4}/[0-9]{4}/[a-z0-9-]+\.html",
    "NIDDK": r"https://www\.niddk\.nih\.gov/health-information/urologic-diseases/[a-z0-9-]+",
}
LINK_ONLY = {"AAFP", "A.D.A.M."}


# The licence is article-specific, not a blanket licence for a journal or DOI host.
PAPERS = {
    "pigment": ("Advances in Laboratory Medicine", "10.1515/almed-2021-0047"),
    "steward": ("Antimicrobial Stewardship & Healthcare Epidemiology", "10.1017/ash.2021.167"),
    "sedprep": ("Biochemia Medica", "10.11613/BM.2018.010707"),
}


SPECIAL_SOURCES = {
    "hbv": ("CDC", "https://www.cdc.gov/hepatitis-b/hcp/diagnosis-testing/index.html"),
    "hcv": ("CDC", "https://www.cdc.gov/hepatitis-c/hcp/diagnosis-testing/index.html"),
    "fga": ("MedlinePlus Genetics", "https://medlineplus.gov/genetics/gene/fga/"),
}



# Seventh-batch source IDs are bound to the exact cited page, not a publisher-wide licence.
SEVENTH_SOURCES = {
    "weights7": ("CDC", "https://www.cdc.gov/physical-activity-basics/adding-adults/what-counts.html"),
    "activity": ("CDC", "https://www.cdc.gov/physical-activity-basics/guidelines/adults.html"),
    "start": ("CDC", "https://www.cdc.gov/physical-activity-basics/adding-adults/index.html"),
    "older": ("CDC", "https://www.cdc.gov/physical-activity-basics/guidelines/older-adults.html"),
    "nutrition7": ("WHO", "https://www.who.int/news-room/fact-sheets/detail/healthy-diet"),
    "salt7": ("CDC", "https://www.cdc.gov/salt/about/index.html"),
    "water": ("CDC", "https://www.cdc.gov/healthy-weight-growth/water-healthy-drinks/index.html"),
    "sleep7": ("CDC", "https://www.cdc.gov/sleep/about/index.html"),
    "sleepdx": ("NHLBI", "https://www.nhlbi.nih.gov/health/insomnia/diagnosis"),
    "habits": ("NHLBI", "https://www.nhlbi.nih.gov/health/sleep-deprivation/healthy-sleep-habits"),
    "stress7": ("CDC", "https://www.cdc.gov/mental-health/living-with/index.html"),
}


# Preserve the exact cited source and original date precision for batch eight.
EIGHTH_SOURCES = {
    "bmi-eighth": ("CDC", "https://www.cdc.gov/bmi/about/index.html", "2025-12-16", "updated"),
    "waist-eighth": ("WHO", "https://www.who.int/publications/i/item/9789241501491", "2011-05-16", "publication listing date"),
    "smartscale-eighth": ("JMIR mHealth and uHealth", "https://mhealth.jmir.org/2021/4/e22487/", "2021-04-30", "publication"),
    "phos-eighth": ("NLM", "https://medlineplus.gov/lab-tests/phosphate-in-blood-test/", "2026-12-03", "updated"),
    "carbon-eighth": ("NLM", "https://medlineplus.gov/lab-tests/carbon-dioxide-co2-in-blood/", "2024-11-12", "updated"),
    "amylase-eighth": ("NLM", "https://medlineplus.gov/lab-tests/amylase-test/", "2024-12-09", "updated"),
    "lipase-eighth": ("NLM", "https://medlineplus.gov/lab-tests/lipase-tests/", "2025-05-07", "updated"),
    "ox-eighth": ("NLM", "https://medlineplus.gov/lab-tests/pulse-oximetry/", "2024-09-12", "updated"),
    "prostate-eighth": ("NIDDK", "https://www.niddk.nih.gov/health-information/urologic-diseases/prostate-problems", "2016-03", "reviewed month"),
    "menopause-eighth": ("HHS OWH", "https://womenshealth.gov/menopause/menopause-basics", "2026-10-19", "updated"),
}


# Ninth sources: bind page, date precision and rights clues; no licence promotion.
NINTH_SOURCES = {
    "tir-ninth": ("CDC", "https://www.cdc.gov/diabetes/treatment/continuous-glucose-monitors.html", "2025-09-30", "page date"),
    "heart-ninth": ("NHLBI", "https://www.nhlbi.nih.gov/health/heart/heart-beats", "2025-06-25", "updated"),
    "hrv-ninth": ("PLOS ONE", "https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0138921", "2015-09-28", "publication"),
    "spiro-ninth": ("American Journal of Respiratory and Critical Care Medicine", "https://academic.oup.com/ajrccm/article/200/8/e70/8497012", "2019-10-15", "publication"),
    "sleep-ninth": ("Journal of Clinical Sleep Medicine", "https://pmc.ncbi.nlm.nih.gov/articles/PMC8314633/", "2021-07-01", "issue collection date"),
    "bladder-ninth": ("NIDDK", "https://www.niddk.nih.gov/health-information/urologic-diseases/bladder-control-problems/definition-facts", "2021-07", "reviewed month"),
}
NINTH_PAPER_POLICIES = {
    "PLOS ONE": "https://creativecommons.org/licenses/by/4.0/",
    "American Journal of Respiratory and Critical Care Medicine": "https://creativecommons.org/licenses/by-nc/4.0/",
    "Journal of Clinical Sleep Medicine": "https://pmc.ncbi.nlm.nih.gov/articles/PMC8314633/",
}


# Tenth batch binds NLM medical test pages, source date and institution policy.
TENTH_SOURCES = {
    "diff-tenth": ("NLM", "https://medlineplus.gov/lab-tests/blood-differential/", "2024-10-09", "updated"),
    "vitamin-tenth": ("NLM", "https://medlineplus.gov/lab-tests/vitamin-b-test/", "2026-08-20", "updated"),
    "ldh-tenth": ("NLM", "https://medlineplus.gov/lab-tests/lactate-dehydrogenase-ldh-test/", "2026-12-02", "updated"),
    "thyroid-tenth": ("NLM", "https://medlineplus.gov/lab-tests/thyroid-antibody-tests/", "2026-09-28", "updated"),
    "testosterone-tenth": ("NLM", "https://medlineplus.gov/lab-tests/testosterone-levels-test/", "2025-06-05", "updated"),
    "fsh-tenth": ("NLM", "https://medlineplus.gov/lab-tests/follicle-stimulating-hormone-fsh-levels-test/", "2026-12-16", "updated"),
}


# Eleventh batch binds the original source date, scope and page-specific policy clues.
ELEVENTH_SOURCES = {
    "rdw-eleventh": ("Journal of Clinical Medicine", "https://www.mdpi.com/2077-0383/11/7/1951", "2022-03-31", "publication"),
    "urineph-eleventh": ("NLM", "https://medlineplus.gov/urinalysis.html", "2024-10-09", "updated"),
    "apo-eleventh": ("Disease Markers", "https://onlinelibrary.wiley.com/doi/10.1155/2015/591454", "2015-03-23", "publication"),
    "thyroglobulin-eleventh": ("NLM", "https://medlineplus.gov/lab-tests/thyroglobulin/", "2026-01-15", "updated"),
    "thyroid-tenth": ("NLM", "https://medlineplus.gov/lab-tests/thyroid-antibody-tests/", "2026-09-28", "updated"),
    "iron-eleventh": ("CDC", "https://wwwn.cdc.gov/Nchs/Data/Nhanes/Public/2017/DataFiles/FETIB_J.htm", "2020-02", "first published month"),
    "shbg-eleventh": ("NLM", "https://medlineplus.gov/lab-tests/shbg-blood-test/", "2026-01-12", "updated"),
    "lh-eleventh": ("NLM", "https://medlineplus.gov/lab-tests/luteinizing-hormone-lh-levels-test/", "2026-12-22", "updated"),
    "prl-eleventh": ("NLM", "https://medlineplus.gov/lab-tests/prolactin-levels/", "2024-01-03", "updated"),
}
ELEVENTH_POLICIES = {
    "NLM": "https://medlineplus.gov/about/using/usingcontent/",
    "CDC": "https://www.cdc.gov/other/agencymaterials.html",
    "Journal of Clinical Medicine": "https://creativecommons.org/licenses/by/4.0/",
    "Disease Markers": "https://pmc.ncbi.nlm.nih.gov/articles/PMC4380097/pdf/",
}


# Twelfth batch binds exact URLs, page dates and source-specific scope.
TWELFTH_SOURCES = {
    "testosterone-tenth": ("NLM", "https://medlineplus.gov/lab-tests/testosterone-levels-test/", "2025-06-05", "updated"),
    "fsh-tenth": ("NLM", "https://medlineplus.gov/lab-tests/follicle-stimulating-hormone-fsh-levels-test/", "2026-12-16", "updated"),
    "lh-eleventh": ("NLM", "https://medlineplus.gov/lab-tests/luteinizing-hormone-lh-levels-test/", "2026-12-22", "updated"),
    "prl-eleventh": ("NLM", "https://medlineplus.gov/lab-tests/prolactin-levels/", "2024-01-03", "updated"),
    "estradiol-twelfth": ("NLM", "https://medlineplus.gov/lab-tests/estrogen-levels-test/", "2025-07-30", "updated"),
    "progesterone-twelfth": ("NLM", "https://medlineplus.gov/lab-tests/progesterone-test/", "2025-08-05", "updated"),
    "amh-twelfth": ("NLM", "https://medlineplus.gov/lab-tests/anti-mullerian-hormone-test/", "2026-08-11", "updated"),
    "semen-twelfth": ("NLM", "https://medlineplus.gov/lab-tests/semen-analysis/", "2025-06-10", "updated"),
    "respiration-twelfth": ("Sensors", "https://www.mdpi.com/1424-8220/20/21/6396", "2020-11-09", "publication"),
}
TWELFTH_POLICIES = {
    "NLM": "https://medlineplus.gov/about/using/usingcontent/",
    "Sensors": "https://creativecommons.org/licenses/by/4.0/",
}


# Thirteenth batch binds original URL, page date kind and source-specific rights clues.
THIRTEENTH_SOURCES = {
    "pdw-thirteenth": ("Cells", "https://www.mdpi.com/2073-4409/10/10/2737", "2021-10-13", "publication"),
    "bile-thirteenth": ("PLOS ONE", "https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0236372", "2020-07-24", "publication"),
    "upcr-thirteenth": ("PLOS ONE", "https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0137460", "2015-09-09", "publication"),
    "water-thirteenth": ("Sensors", "https://www.mdpi.com/1424-8220/26/13/4017", "2026-06-24", "publication"),
    "troponin-thirteenth": ("PLOS ONE", "https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0276645", "2022-11-01", "publication"),
    "ckmb-thirteenth": ("NLM", "https://medlineplus.gov/lab-tests/creatine-kinase-test/", "2026-11-19", "updated"),
    "hcg-thirteenth": ("Clinical Chemistry and Laboratory Medicine", "https://www.degruyterbrill.com/document/doi/10.1515/cclm-2020-1523/html", "2021-01-28", "online publication"),
    "semen-twelfth": ("NLM", "https://medlineplus.gov/lab-tests/semen-analysis/", "2025-06-10", "updated"),
    "semen-who-thirteenth": ("WHO", "https://www.who.int/publications/i/item/9789240030787/", "2021-07-27", "publication listing date"),
}
THIRTEENTH_POLICIES = {
    "NLM": "https://medlineplus.gov/about/using/usingcontent/",
    "PLOS ONE": "https://creativecommons.org/licenses/by/4.0/",
    "Sensors": "https://creativecommons.org/licenses/by/4.0/",
    "WHO": "https://www.who.int/about/policies/publishing/copyright",
    "Cells": "https://creativecommons.org/licenses/by/4.0/",
    "Clinical Chemistry and Laboratory Medicine": "https://creativecommons.org/licenses/by/4.0/",
}


# Fourteenth batch binds exact source URL, original date and source-specific policy clues.
FOURTEENTH_SOURCES = {
    "hiv-combination-fourteenth": ("NLM", "https://medlineplus.gov/lab-tests/hiv-screening-test/", "2025-05-06", "updated"),
    "syphilis-fourteenth": ("NLM", "https://medlineplus.gov/lab-tests/syphilis-tests/", "2025-07-08", "updated"),
    "syphilis-cdc-fourteenth": ("CDC", "https://www.cdc.gov/mmwr/volumes/73/rr/rr7301a1.htm", "2024-02-08", "publication"),
    "hpv-fourteenth": ("NLM", "https://medlineplus.gov/lab-tests/human-papillomavirus-hpv-test/", "2025-05-14", "updated"),
    "fit-fourteenth": ("NLM", "https://medlineplus.gov/lab-tests/fecal-occult-blood-test-fobt/", "2024-11-25", "updated"),
    "psa-fourteenth": ("NLM", "https://medlineplus.gov/lab-tests/prostate-specific-antigen-psa-test/", "2025-05-19", "updated"),
    "free-psa-fourteenth": ("FDA", "https://www.accessdata.fda.gov/cdrh_docs/pdf25/P250026B.pdf", "2026-05-11", "FDA approval notice date"),
    "afp-fourteenth": ("NLM", "https://medlineplus.gov/lab-tests/alpha-fetoprotein-afp-tumor-marker-test/", "2026-06-30", "updated"),
    "cea-fourteenth": ("NLM", "https://medlineplus.gov/lab-tests/cea-test/", "2026-07-27", "updated"),
    "ca-nineteen-nine-fourteenth": ("NLM", "https://medlineplus.gov/lab-tests/ca-19-9-blood-test-pancreatic-cancer/", "2026-01-20", "updated"),
    "ca-one-two-five-fourteenth": ("NLM", "https://medlineplus.gov/lab-tests/ca-125-blood-test-ovarian-cancer/", "2025-07-02", "updated"),
    "energy-definition-fourteenth": ("Frontiers in Nutrition", "https://www.frontiersin.org/journals/nutrition/articles/10.3389/fnut.2014.00005/full", "2014-06-16", "publication"),
    "energy-wearable-fourteenth": ("Sports Medicine", "https://link.springer.com/article/10.1007/s40279-024-02077-2", "2024-07-30", "publication"),
}
FOURTEENTH_POLICIES = {
    "NLM": "https://medlineplus.gov/about/using/usingcontent/",
    "CDC": "https://www.cdc.gov/other/agencymaterials.html",
    "FDA": "https://www.fda.gov/about-fda/about-website/website-policies",
    "Frontiers in Nutrition": "https://www.frontiersin.org/journals/nutrition/articles/10.3389/fnut.2014.00005/full",
    "Sports Medicine": "https://creativecommons.org/licenses/by/4.0/",
}


def validate(batch, number=1):
    keys = {"limits", "audience", "checkedAt", "reviews", "publishers", "sources", "articles"}
    if number == 5:
        keys.add("revisions")
    if number in (8, 9, 10, 11, 12, 13, 14):
        keys.update(("state", "distribution", "parent", "registration", "attributionNotice"))
        require(batch.get("state") == "draft/unreviewed"
                and batch.get("distribution") == "blocked"
                and batch.get("parent") == ({8: "339312ea772235aadbe7a52f9cf8012171e83294",
                                             9: "cc23bad46c98a9fca91e2b08873ba0a6f436717e",
                                             10: "520a44795c151752090c41dd638916a159dad333",
                                             11: "b7026138d1cd0f5b61e1e1fad3490eaf9e8fdb63",
                                             12: "822a4e3a8c232ae698cdc12cd72755144a16f282",
                                             13: "f05755027e61dbb307f2759e08f17178c650333d",
                                             14: "bc28bbeff919a24a236deb72c92322abce7d32d1"}[number])
                and batch.get("registration") == "editorial audit only; no package or reader connection"
                and plain(batch.get("attributionNotice")), "draft only")
    require(set(batch) == keys
            and batch["audience"] == "adult" and batch["reviews"] ==
            dict.fromkeys(("editorial", "medical", "bilingual", "rights")), "draft only")
    sources, publishers = batch["sources"], batch["publishers"]
    for pub in publishers.values():
        require(set(pub) == {"region", "policy", "rights"} and plain(pub["rights"])
                and isinstance(pub["policy"], str) and pub["policy"].startswith("https://"), "policy")
    source_fields = {"type", "publisher", "title", "url", "pageDate"}
    if number >= 3:
        source_fields.add("rightsLocator")
    if number in (8, 9, 10, 11, 12, 13, 14):
        source_fields.update(("dateKind", "verification"))
    for source_id, src in sources.items():
        require(set(src) == source_fields
                and src["publisher"] in publishers and plain(src["title"])
                and src["url"].startswith("https://"), "citation")
        if number >= 3:
            require(plain(src["rightsLocator"]), "rights locator")
        name = src["publisher"]
        if number == 5 and source_id in PAPERS:
            journal, doi = PAPERS[source_id]
            require(name == journal and src["url"] == "https://doi.org/" + doi
                    and publishers[name]["policy"] == "https://creativecommons.org/licenses/by/4.0/"
                    and "CC BY 4.0" in publishers[name]["rights"], "paper licence")
        elif number == 6 and source_id in SPECIAL_SOURCES:
            require((name, src["url"]) == SPECIAL_SOURCES[source_id], "source scope")
            if source_id == "fga":
                require(publishers[name]["policy"] == publishers["NLM"]["policy"], "genetics policy")
        elif number == 7:
            require(SEVENTH_SOURCES.get(source_id) == (name, src["url"]), "source scope")
        elif number == 8:
            require(EIGHTH_SOURCES.get(source_id) == (name, src["url"], src["pageDate"], src["dateKind"])
                    and plain(src["verification"]), "source scope")
            if name == "JMIR mHealth and uHealth":
                require(publishers[name]["policy"] == "https://creativecommons.org/licenses/by/4.0/"
                        and "CC BY 4.0" in publishers[name]["rights"], "paper licence")
        elif number == 9:
            require(NINTH_SOURCES.get(source_id) == (name, src["url"], src["pageDate"], src["dateKind"])
                    and plain(src["verification"]), "source scope")
            if name in NINTH_PAPER_POLICIES:
                require(publishers[name]["policy"] == NINTH_PAPER_POLICIES[name], "paper licence")
        elif number == 10:
            require(TENTH_SOURCES.get(source_id) == (name, src["url"], src["pageDate"], src["dateKind"])
                    and plain(src["verification"]), "source scope")
            require(publishers[name]["policy"] == "https://medlineplus.gov/about/using/usingcontent/",
                    "source policy")
        elif number == 11:
            require(ELEVENTH_SOURCES.get(source_id) == (name, src["url"], src["pageDate"], src["dateKind"])
                    and plain(src["verification"]), "source scope")
            require(publishers[name]["policy"] == ELEVENTH_POLICIES[name], "source policy")
        elif number == 12:
            require(TWELFTH_SOURCES.get(source_id) == (name, src["url"], src["pageDate"], src["dateKind"])
                    and plain(src["verification"]), "source scope")
            require(publishers[name]["policy"] == TWELFTH_POLICIES[name], "source policy")
        elif number == 13:
            require(THIRTEENTH_SOURCES.get(source_id) == (name, src["url"], src["pageDate"], src["dateKind"])
                    and plain(src["verification"]), "source scope")
            require(publishers[name]["policy"] == THIRTEENTH_POLICIES[name], "source policy")
        elif number == 14:
            require(FOURTEENTH_SOURCES.get(source_id) == (name, src["url"], src["pageDate"], src["dateKind"])
                    and plain(src["verification"]), "source scope")
            require(publishers[name]["policy"] == FOURTEENTH_POLICIES[name], "source policy")
        elif number >= 4:
            require(number == 4 or name not in LINK_ONLY, "restricted source")
            require(name in FOURTH_SOURCES and re.fullmatch(FOURTH_SOURCES[name], src["url"]),
                    "publisher and source scope")
            if name in LINK_ONLY:
                require("仅作核查线索" in publishers[name]["rights"], "restricted source")
        if number >= 2:
            stamp = src["pageDate"]
            require(isinstance(stamp, str), "page date")
            if (number >= 3 and src["publisher"] in ("NIDDK", "AAFP")
                    or number == 11 and src["dateKind"] == "first published month"):
                require(re.fullmatch(r"\d{4}-\d{2}", stamp), "review month")
                stamp += "-01"  # Compare months without inventing a day in review output.
            require(re.fullmatch(r"\d{4}-\d{2}-\d{2}", stamp)
                    and date.fromisoformat(stamp) <= date.fromisoformat(batch["checkedAt"]), "page date")
    topics = {group: {t["id"] for t in rows} for group, rows in knowledge.topics().items()}
    domains = {d for d, _, _ in knowledge.DOMAINS}
    if number == 7:
        domains = {"training", "nutrition", "sleep"}
    elif number in (13, 14):
        domains = {"metrics"}
    elif number in (8, 9, 10, 11, 12):
        domains = {"metrics", "men", "women"}
    elif number >= 2:
        domains = {"metrics", "prevention"}
    require(set(batch["limits"]) == domains and all(map(plain, batch["limits"].values())), "limits")
    ids, used, covered, groups = set(), set(), set(), set()
    fields = {"id", "domain", "topic", "title", "sections"}
    if number >= 3:
        fields.add("reviewQuestion")
    for a in batch["articles"] + batch.get("revisions", []):
        require(set(a) == fields, "article fields")
        if number >= 3:
            require(plain(a["reviewQuestion"]), "review question")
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


def check_revisions(previous, current):
    expected = {a["id"]: (a["domain"], a["topic"]) for a in previous["articles"]
                if any(previous["sources"][s["source"]]["publisher"] in LINK_ONLY
                       for s in a["sections"])}
    actual = {a["id"]: (a["domain"], a["topic"]) for a in current["revisions"]}
    require(actual == expected, "revision scope")
    for article in current["revisions"]:
        require(any(s["source"] in PAPERS for s in article["sections"]), "revision evidence")


def check_series(*batches):
    require(1 <= len(batches) <= len(SNAPSHOTS), "batch count")
    ids, metrics = set(), set()
    evidence = {"sources": {}, "publishers": {}}
    for number, batch in enumerate(batches, 1):
        validate(batch, number)
        if number == 5:
            check_revisions(batches[3], batch)
        for a in batch["articles"]:
            require(a["id"] not in ids, "duplicate id")
            ids.add(a["id"])
            if a["domain"] == "metrics":
                require(a["topic"] not in metrics, "duplicate topic")
                metrics.add(a["topic"])
        for group, seen in evidence.items():
            for key, value in batch[group].items():
                require(seen.setdefault(key, value) == value, "conflicting " + group)
        require(knowledge.canonical_hash(batch) == SNAPSHOTS[number], "draft snapshot changed")
    return batches[-1]["articles"]


def summary(*batches):
    """Count only the latest checked revision of each editorial ID."""
    check_series(*batches)
    active = {}
    for batch in batches:
        for row in batch["articles"] + batch.get("revisions", []):
            active[row["id"]] = (row, batch)
    urls = set()
    held = 0
    sections = 0
    for row, batch in active.values():
        sources = [batch["sources"][s["source"]] for s in row["sections"]]
        urls.update(s["url"] for s in sources)
        held += any(s["publisher"] in LINK_ONLY for s in sources)
        sections += len(sources)
    by_domain = dict.fromkeys((domain for domain, _, _ in knowledge.DOMAINS), 0)
    for article, _ in active.values():
        by_domain[article["domain"]] += 1
    return {
        "articles": len(active), "sections": sections, "sources": len(urls),
        "metrics": by_domain["metrics"], "prevention": by_domain["prevention"],
        "byDomain": by_domain,
        "linkOnly": held, "approved": 0,  # validate() allows only unsigned drafts.
    }


def check(batch):
    return check_series(batch)


def check_second(first, second):
    return check_series(first, second)


def checked_articles(batch, number):
    return check_series(*(load(n) for n in range(1, number)), batch)


def sheet(batch, number=1):
    articles = checked_articles(batch, number)
    lines = [f"# HK4 成人科普初稿 · 第 {number} 批 · 禁止分发", ""]
    if "CDC" in batch["publishers"]:
        lines.extend([
             "**来源含美国 CDC，原资料可在其官网免费获取。引用和链接不表示 CDC、ATSDR、HHS 或美国政府认可本产品。**", "",
             "Source: CDC. Materials are freely available on CDC’s website. Use and links imply no "
             "endorsement by CDC, ATSDR, HHS or the US Government.", ""])
    lines.extend([f"机器核对 {batch['checkedAt']}。每篇的编辑、医学、双语与权利审核均待办。", ""])
    revisions = batch.get("revisions", [])
    for index, a in enumerate(articles + revisions):
        revised = index >= len(articles)
        if revised:
            lines.extend(["**第四批修订 · 沿用原 ID，待重新审核**", ""])
        limit = batch["limits"][a["domain"]]
        lines.extend(["## " + " / ".join(a["title"]), "",
                      " · ".join([a["id"], a["domain"], a["topic"] or "独立选题"]), "",
                      f"适用边界 · {limit}", ""])
        if number >= 3:
            lines.extend([f"医学复核问题 · {a['reviewQuestion']}", ""])
        if any(batch["sources"][p["source"]]["publisher"] in LINK_ONLY for p in a["sections"]):
            lines.extend(["**含受限来源，仅作核查线索。须另核权利或替换依据。**", ""])
        for i, section in enumerate(a["sections"], 1):
            src = batch["sources"][section["source"]]
            name = src["publisher"]
            pub = batch["publishers"][name]
            version = src["pageDate"] or "原页日期待核"
            if number in (8, 9, 10, 11, 12, 13, 14):
                version += " (" + src["dateKind"] + ")"
            link = f"[{name} · {src['title']}](<{src['url']}>)"
            policy = f"[许可线索]({pub['policy']})"
            context = [a["id"], a["title"], a["topic"], a["domain"],
                       i, section, src, pub, limit, batch["checkedAt"], batch["audience"]]
            if number >= 3:
                context.append(a["reviewQuestion"])
                policy += " · " + src["rightsLocator"].rstrip("。")
            if revised:
                context.append(SNAPSHOTS[4])
            digest = knowledge.canonical_hash(context)
            zh, en = section["text"]
            lines.extend([zh, "", en, "", f"{link} · {src['type']} · {pub['region']} · {version} · {section['locator']}",
                          "", f"{policy} · {pub['rights']}", "",
                          f"段落 {a['id']}#{i} · SHA-256 `{digest}`", ""])
    return "\n".join(lines)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--sheet", action="store_true", help="print bilingual Markdown for review")
    output.add_argument("--summary", action="store_true", help="count checked drafts through --batch (default latest)")
    parser.add_argument("--batch", type=int, choices=tuple(SNAPSHOTS))
    args = parser.parse_args()
    if args.summary:
        last = args.batch or max(SNAPSHOTS)
        print(json.dumps(summary(*(load(n) for n in range(1, last + 1)))))
        raise SystemExit(0)
    args.batch = args.batch or 1
    batch = load(args.batch)
    if args.sheet:
        sys.stdout.buffer.write(sheet(batch, args.batch).encode("utf-8"))
    else:
        articles = checked_articles(batch, args.batch)
        revisions = batch.get("revisions", [])
        print(f"{len(articles)} new drafts, {len(revisions)} revisions, "
              f"{sum(len(a['sections']) for a in articles + revisions)} sections, "
              f"{len(batch['sources'])} sources, 0 approved")
