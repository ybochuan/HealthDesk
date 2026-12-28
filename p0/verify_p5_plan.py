"""Offline checks for the P5 planning documents. No app or real records required."""
from pathlib import Path
import json
import re

ROOT = Path(__file__).resolve().parents[1]


def read(path):
    return (ROOT / path).read_text(encoding="utf-8")


def require(ok, message):
    if not ok:
        raise ValueError(message)


def unique_pairs(pairs):
    obj = dict(pairs)
    require(len(obj) == len(pairs), "duplicate JSON key")
    return obj


def verify(spec, mapping):
    plan = spec.split("## 09　", 1)[1].split("### 任务完成定义", 1)[0]
    stages = {}
    for stage, column in re.findall(r"^\| (M\d) [^|]+\| ([^|]+)\|", plan, re.M):
        require(stage not in stages, "duplicate stage " + stage)
        stages[stage] = []
        for item in column.strip().split("；"):
            match = re.match(r"(?:M2-)?(0\d[a-z]\d?) ", item.strip())
            require(match, "unparseable task " + item)
            task = match[1]
            require(task[1] == stage[1], "wrong stage " + task)
            stages[stage].append(task)
    require(list(stages) == [f"M{i}" for i in range(9)], "M0–M8")
    require(stages == mapping["tasks"], "task table differs from JSON")
    ids = [t for tasks in stages.values() for t in tasks]
    require(len(ids) == len(set(ids)), "duplicate task")
    pages = mapping["pages"]
    nav = read("p1/web/src/navigation-preferences.ts").splitlines()[0]
    require(list(pages) == re.findall(r"'(\w+)'", nav), "desktop navigation drift")
    for name, page in pages.items():
        refs = page["ids"]
        require(refs and len(set(refs)) == len(refs) and set(refs) <= set(ids), name)
    private = mapping["privateCandidate"]
    expected = dict(medLog="06b1", womenHealth="06c1", oralHealth="06c2",
                    meals="06c3", lifestyle="06c4", reports="06d1",
                    encounter="06d1", episode="06d1", visit="06d1", overview="02e")
    for name, task in expected.items():
        require(task in pages[name]["ids"], "wrong mapping " + name)
    detail = spec.split("### 2.2", 1)[1].split("### 2.3", 1)[0]
    details = re.findall(r"\b06[a-z]\d\b", detail)
    require(sorted(details) == sorted(t for t in ids if len(t) == 4), "subtasks")
    require(private["tasks"] == [f"06f{i}" for i in range(1, 5)], "private tasks")
    require(not private["r3"] and not private["ordinaryBackup"], "private boundary")
    require(mapping["cards"]["task"] == "M2-02e" and mapping["cards"]["test"] == "T11"
            and len(set(mapping["cards"]["ids"])) == 13, "cards")
    require(mapping["instruments"]["task"] in ids, "instruments")
    for domain in mapping["domains"]:
        for task in re.findall(r"0\d[a-z]\d?", domain["phase"]):
            require(task in ids, "domain " + task)
    require(re.findall(r"^\| (T\d\d) ", spec, re.M) ==
            [f"T{i:02}" for i in range(1, 12)], "T01–T11")
    require(mapping["measurementGates"]["M2"] == ["weight"] and
            len(set(mapping["measurementGates"]["M6"])) == 5, "T02 scope")
    settings = json.loads(read("docs/settings-registry.json"))["items"]
    require([{k: item[k] for k in ("id", "scope", "deliveryState", "gate")}
             for item in settings] == mapping["settings"], "settings drift")
    require(len(ids) == 50 and len(mapping["domains"]) == 30, "frozen scope")
    require(mapping["planTargetOutOf10"] == 10 and mapping["baseline"] in spec
            and "v1.5 定稿" in spec and "目标 10/10" in spec, "edition")
    require(mapping["platformBaseline"] == {
        "edition": "v1.5", "compileSdk": 36, "targetSdk": 36, "minSdk": 36,
        "primaryApi": 36, "compatibilityApis": [],
        "layoutGate": "T07", "migrationTask": "01a"
    } and all(x in spec for x in ("compileSdk 36", "targetSdk 36", "minSdk 36",
                                    "API 36 主镜像", "Android 16 以下不安装")), "platform baseline")
    appendix = read("docs/P5-Android16原生底座深化与验收.md")
    expected_gates = [f"A16-G{i:02}" for i in range(1, 13)]
    gates = mapping["android16Gates"]
    require([g["id"] for g in gates] == expected_gates
            and re.findall(r"(?m)^\| (A16-G\d{2}) \|", appendix) == expected_gates,
            "Android 16 gate inventory")
    require([g["stage"] for g in gates] ==
            ["M0"] + ["M1"] * 6 + ["M4", "M5", "M6", "M7", "M8"]
            and all(g["tasks"] and len(set(g["tasks"])) == len(g["tasks"])
                    and set(g["tasks"]) <= set(stages[g["stage"]]) for g in gates),
            "Android 16 gate task mapping")
    require("P5-Android16原生底座深化与验收.md" in spec and
            "error-codes.json" in appendix, "Android 16 normative references")
    architecture = read("docs/P5-Android架构边界与契约深化.md")
    expected_arch = [f"ARCH-{i:02}" for i in range(1,9)]
    arch = mapping["architectureChecks"]
    require([a["id"] for a in arch] == expected_arch
            and re.findall(r"(?m)^\| (ARCH-\d{2}) \|", architecture) == expected_arch, "architecture inventory")
    require([a["gates"] for a in arch] == [
        ["A16-G01"], ["A16-G02"], ["A16-G03"], ["A16-G04"], ["A16-G05", "A16-G07"],
        ["A16-G06"], ["A16-G08"], ["A16-G09", "A16-G10", "A16-G11", "A16-G12"]
    ], "architecture gate mapping")
    require({gate for a in arch for gate in a["gates"]} == set(expected_gates), "architecture gate coverage")
    require("P5-Android架构边界与契约深化.md" in spec, "architecture reference")
    build = read("mobile/android/app/build.gradle")
    require(all(re.search(r"(?m)^\s*" + key + r"\s+36\s*$", build)
                for key in ("compileSdk", "targetSdk", "minSdk")), "Gradle platform baseline")
    source = read("p1/core/src/main.rs").split("generate_handler![", 1)[1]
    handlers = source.split("])\n        .run", 1)[0]
    commands = [x.strip() for x in re.sub(r"#\[.*?\]", "", handlers).split(",")]
    grouped = [x for group in mapping["handlerReferences"].values() for x in group]
    require(len(commands) == 236 and grouped == commands, "handler inventory drift")
    registry = json.loads(read("docs/settings-registry.json"))
    extensions = registry["candidateExtensions"]["p4"]["items"]
    require(mapping["extensions"] == [item["id"] for item in extensions], "extensions")
    require(all(tab in spec and tab in read("p1/web/src/b2-messages.ts")
                for tab in private["tabs"]) and len(set(private["tabs"])) == 9, "B2")
    require(all((ROOT / "docs" / f"p5-android-{i}.png").is_file()
                for i in range(1, 9)), "gallery")
    require(mapping["measurementGates"]["M4"] == ["weight"] and
            mapping["measurementGates"]["M5"] == ["weight", "sleep_session", "daily_steps"]
            and set(mapping["measurementGates"]["M6"]) ==
            {"weight", "bp", "pulse", "glucose", "temp"}, "T02 phases")
    return len(ids)


if __name__ == "__main__":
    spec = read("docs/P5-Android客户端与桌面同步技术规范.md")
    mapping = json.loads(read("docs/p5-android-map.json"), object_pairs_hook=unique_pairs)
    print("PASS: P5 task count", verify(spec, mapping))

