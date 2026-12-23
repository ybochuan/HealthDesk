"""Explicit opt-in native session test (no Tauri, OCR, network or real profiles)."""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--prepare-lock", action="store_true",
                    help="Prepare only the locked dependency resolution; requires a populated Cargo cache.")
    ap.add_argument("--existing", action="store_true",
                    help="Also run existing native tests except the excluded OCR engine test.")
    ap.add_argument("--cargo", default="cargo")
    args = ap.parse_args()
    with tempfile.TemporaryDirectory(prefix="hd-r1-native-check-") as temp:
        tmp = Path(temp)
        core = tmp / "p1/core"
        shutil.copytree(ROOT / "p1/core/src", core / "src")
        # Copy only fixture inputs compiled by the native regression, never user input.
        for rel in (
            "sample.pdf",
            "ocr-table.png",
            "ocr-table.pdf",
            "mobile-ingest-r0/golden.json",
            "mobile-ingest-r0/scenarios.json",
        ):
            source = ROOT / "p0/fixtures" / rel
            if source.is_symlink():
                raise ValueError("Repo fixture must not be a symbolic link")
            target = tmp / "p0/fixtures" / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, target)
        # The B2 native module includes the shared static schema. Materialize the
        # exact tracked schema in the disposable tree, without user data.
        web_schema = ROOT / "p1/web/src/b2-schema.json"
        if web_schema.is_symlink():
            raise ValueError("Repo fixture must not be a symbolic link")
        schema_copy = tmp / "p1/web/src/b2-schema.json"
        schema_copy.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(web_schema, schema_copy)
        mini = tmp / "p0/mobile-ingest-r1/src"
        mini.mkdir(parents=True)
        for file in ("contract.rs", "ledger.rs"):
            shutil.copyfile(HERE.parent / "src" / file, mini / file)
        shutil.copyfile(HERE / "Cargo.toml.fixture", core / "Cargo.toml")
        shutil.copyfile(HERE / "ocr_stub.rs", core / "src/ocr.rs")
        shutil.copyfile(HERE / "native.rs", core / "src/r1_session.rs")
        shutil.copyfile(HERE / "session_tests.rs", core / "src/r1_session_tests.rs")
        shutil.copyfile(HERE / "account_clock.rs", core / "src/r1_account_clock.rs")
        with (core / "src/lib.rs").open("a", encoding="utf-8") as source:
            source.write('\n#[cfg(test)]\nmod r1_session;\n')
        with (core / "src/accounts.rs").open("a", encoding="utf-8") as source:
            source.write('\n#[cfg(test)]\n#[path = "r1_account_clock.rs"]\npub(crate) mod r1_clock;\n')
        if args.prepare_lock:
            subprocess.run([args.cargo, "generate-lockfile", "--offline"], cwd=core, check=True)
            shutil.copyfile(core / "Cargo.lock", HERE / "Cargo.lock.fixture")
            return
        shutil.copyfile(HERE / "Cargo.lock.fixture", core / "Cargo.lock")
        cmd = [args.cargo, "test", "--offline", "--locked", "--lib"]
        if args.existing:
            cmd += ["--", "--skip", "ocr_reads_synthetic_scan_and_keeps_coordinates"]
        else:
            cmd += ["r1_session::session_tests"]
        subprocess.run(cmd, cwd=core, check=True)

if __name__ == "__main__":
    main()
