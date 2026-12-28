"""Read-only HealthDesk candidate preflight. Never launches, builds or installs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys

D6_LOCK = "docs/quality/d6-updater-candidate-platform-trust.Cargo.lock"
LANES = {
    "05e": ("b7f422619aef3fff37c2aed776514a12c32821ea", {
        "mobile/android/gradlew.bat": None,
        "mobile/android/gradle/verification-metadata.xml": None}, 0),
    "m6": ("24a7691d193658ea0c34919ad633127b9d7e7555", {
        "mobile/android/gradlew.bat": None,
        "mobile/android/gradle/verification-metadata.xml": None}, 0),
    "d6": ("4f93ae7571f1ae2f76b684a51c7b81011d5f9366", {
        D6_LOCK: "3572c90532f9b8ad23625f1f82f515c027ffc44447e47958af15a4c3dbb3f4d5",
        "p1/package-updater-candidate.ps1": None, "p1/d6-bundler-inputs.ps1": None}, 20 * 2**30),
}
SDK_FILES = ("platforms/android-36/android.jar", "platform-tools/adb.exe",
             "emulator/emulator.exe", "system-images/android-36/google_apis/x86_64/system.img")


def git(root, *args):
    env = dict(os.environ, GIT_OPTIONAL_LOCKS="0", GIT_TERMINAL_PROMPT="0")
    # No fetch, shell, credentials, external diff, or submodule recursion.
    return subprocess.check_output(["git", "--no-optional-locks", "-C", str(root),
                                    "-c", "core.fsmonitor=false", *args],
                                   env=env, stderr=subprocess.DEVNULL,
                                   text=True, encoding="utf-8", errors="strict", timeout=60)


def ordinary(path):
    st = path.lstat()
    if stat.S_ISLNK(st.st_mode) or getattr(st, "st_file_attributes", 0) & 0x400:
        raise ValueError("link/reparse point")
    return st


def regular_under(root, rel):
    relative = Path(rel)
    if relative.is_absolute() or ".." in relative.parts:
        raise ValueError("not a relative checked path")
    p = root
    for part in relative.parts:
        p /= part
        st = ordinary(p)
    if not stat.S_ISREG(st.st_mode) or st.st_size <= 0:
        raise ValueError("not a nonempty regular file")
    return p


def file_evidence(p):
    h = hashlib.sha256()
    with p.open("rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return {"sha256": h.hexdigest(), "bytes": p.stat().st_size}


def inspect_repo(root, expected, required, minimum):
    errors, files = [], {}
    result = {"expected": expected, "head": None, "tree": None, "files": files,
              "free_bytes": None, "errors": errors}
    try:
        root = Path(root).absolute()
        for p in (root, *root.parents):
            ordinary(p)
        if not root.is_dir() or Path(git(root, "rev-parse", "--show-toplevel").strip()).resolve() != root.resolve():
            raise ValueError("not an exact repository root")
        result["head"] = git(root, "rev-parse", "HEAD").strip()
        result["tree"] = git(root, "rev-parse", "HEAD^{tree}").strip()
        if result["head"] != expected:
            errors.append("wrong candidate commit")
        if git(root, "status", "--porcelain=v1", "--untracked-files=all", "--ignore-submodules=none").strip():
            errors.append("worktree not clean")
        if any(line.startswith("S ") or (line and line[0].islower()) for line in git(root, "ls-files", "-v").splitlines()):
            errors.append("skip-worktree/assume-unchanged index flag")
        result["free_bytes"] = shutil.disk_usage(root).free
        if result["free_bytes"] < minimum:
            errors.append("insufficient free space")
        for rel, digest in required.items():
            try:
                data = file_evidence(regular_under(root, rel))
                files[rel] = data
                if digest and data["sha256"] != digest:
                    errors.append("digest mismatch: " + rel)
            except (OSError, ValueError):
                errors.append("missing or unsafe file: " + rel)
    except (OSError, ValueError, subprocess.SubprocessError, UnicodeError):
        errors.append("repository unavailable, unsafe, or not exact root")
    result["status"] = "BLOCKED" if errors else "PREFLIGHT_OK"
    return result


def inspect_sdk(root):
    missing = []
    root = Path(root).absolute()
    try:
        for p in (root, *root.parents):
            ordinary(p)
        for rel in SDK_FILES:
            try:
                regular_under(root, rel)
            except (OSError, ValueError):
                missing.append(rel)
    except (OSError, ValueError):
        missing = list(SDK_FILES)
    return {"status": "BLOCKED" if missing else "PREFLIGHT_OK", "missing": missing}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("lane", choices=LANES)
    parser.add_argument("--repo", required=True, type=Path)
    parser.add_argument("--sdk", type=Path, help="explicit Android SDK root (05e/M6 only)")
    args = parser.parse_args()
    expected, required, minimum = LANES[args.lane]
    repo = inspect_repo(args.repo, expected, required, minimum)
    checks = {"repo": repo}
    if args.lane != "d6":
        checks["sdk"] = inspect_sdk(args.sdk) if args.sdk else {"status": "BLOCKED", "missing": ["--sdk not supplied"]}
    result = {"schema": 1, "lane": args.lane, "checks": checks,
              "status": "PREFLIGHT_OK" if all(x["status"] == "PREFLIGHT_OK" for x in checks.values()) else "BLOCKED",
              "not_verified": ["toolchain execution", "strict Gradle cache", "device identity", "APK signature",
                               "native tests", "ORT cache", "Windows Release", "actual data/upgrade"]}
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return 0 if result["status"] == "PREFLIGHT_OK" else 1

if __name__ == "__main__":
    sys.exit(main())
