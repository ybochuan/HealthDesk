"""Hash synthetic Android test artifacts and check the instrumentation summary.

This does not verify device identity, installation, signatures, or the executed test class.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import stat
import sys

from evening_preflight import ordinary, file_evidence

GROUPS = {"05e-original-red": 1, "05e-ledger-class": 7, "m6-care-native": 3}
MAX_LOG = 4 * 1024 * 1024
FAILURE = re.compile(r"FAILURES!!!|INSTRUMENTATION_(?:FAILED|ABORTED)|INSTRUMENTATION_CODE:\s*0\b|shortMsg\s*=|Process crashed", re.I)
SUMMARY = re.compile(r"(?m)^\s*OK \((\d+) tests?\)\s*$")


def checked_file(path, suffix):
    p = Path(path).absolute()
    if p.suffix.lower() != suffix:
        raise ValueError("unexpected file type")
    for parent in p.parents:
        ordinary(parent)
    st = ordinary(p)
    if not stat.S_ISREG(st.st_mode) or st.st_size <= 0:
        raise ValueError("not a nonempty regular file")
    return p


def capture(log, apk, test_apk, apk_sha, test_sha, code, expected):
    errors = []
    result = {"schema": 1, "status": "BLOCKED", "exit_code": code, "expected_count": expected,
              "observed_count": None, "errors": errors,
              "not_verified": ["device identity", "installed APKs", "signatures", "test class",
                               "test source", "native authorization or release"]}
    if not isinstance(expected, int) or expected <= 0 or code != 0:
        errors.append("nonzero exit or invalid test count")
    for label, file, expected_sha in (("apk", apk, apk_sha), ("test_apk", test_apk, test_sha)):
        try:
            p = checked_file(file, ".apk")
            data = file_evidence(p)
            result[label] = data
            if not re.fullmatch(r"[a-fA-F0-9]{64}", expected_sha or "") or data["sha256"] != expected_sha.lower():
                errors.append("APK digest mismatch: " + label)
        except (OSError, ValueError):
            errors.append("missing or unsafe APK: " + label)
    if "apk" in result and "test_apk" in result and result["apk"]["sha256"] == result["test_apk"]["sha256"]:
        errors.append("app and test APK must be distinct")
    try:
        p = checked_file(log, ".log")
        with p.open("rb") as f:
            raw = f.read(MAX_LOG + 1)
        if len(raw) > MAX_LOG:
            raise ValueError("log limit")
        result["log"] = {"sha256": hashlib.sha256(raw).hexdigest(), "bytes": len(raw)}
        text = raw.decode("utf-16" if raw.startswith((b"\xff\xfe", b"\xfe\xff")) else "utf-8-sig")
        counts = SUMMARY.findall(text)
        if len(counts) != 1:
            errors.append("expected exactly one complete instrumentation summary")
        else:
            result["observed_count"] = int(counts[0])
            if result["observed_count"] != expected:
                errors.append("test count mismatch")
        if FAILURE.search(text):
            errors.append("instrumentation failure marker")
    except (OSError, ValueError, UnicodeError):
        errors.append("missing, unsafe, oversized or unreadable log")
    if not errors:
        result["status"] = "LOG_MATCHED"
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("group", choices=GROUPS)
    for key in ["log", "apk", "test-apk"]:
        parser.add_argument("--" + key, required=True, type=Path)
    parser.add_argument("--apk-sha", required=True)
    parser.add_argument("--test-sha", required=True)
    parser.add_argument("--exit-code", required=True, type=int)
    args = parser.parse_args()
    result = capture(args.log,args.apk,args.test_apk,args.apk_sha,args.test_sha,args.exit_code,GROUPS[args.group])
    result["group"] = args.group
    print(json.dumps(result,ensure_ascii=False,indent=2))
    return 0 if result["status"] == "LOG_MATCHED" else 1

if __name__ == "__main__":
    sys.exit(main())
