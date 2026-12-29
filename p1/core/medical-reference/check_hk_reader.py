"""Optional offline check against the actual V1 reader in a disposable standalone crate."""
from pathlib import Path
import shutil
import subprocess
import tempfile

import knowledge

MANIFEST = """[package]
name="hk-reader"
version="0.0.0"
edition="2021"
[lib]
path="reader.rs"
[dependencies]
rusqlite={version="=0.37.0",features=["bundled","serialize"]}
serde_json={version="=1.0.157",features=["raw_value","float_roundtrip"]}
"""
READER = '''extern crate self as healthdesk;
#[path="core/src/error_codes.rs"] pub mod error_codes;
#[path="core/src/medical_reference/mod.rs"] pub mod reference;
#[test]
fn projection_round_trip() {
    use reference::Catalog;
    let old = Catalog::builtin().unwrap();
    let v1 = Catalog::open(std::path::Path::new("v1.sqlite")).unwrap();
    assert_eq!(old.metadata(), v1.metadata());
    let result = old.search("", None, 50, 0).unwrap();
    assert_eq!(result, v1.search("", None, 50, 0).unwrap());
    let items = result["items"].as_array().unwrap();
    assert_eq!(items.len(), 33);
    for entry in items {
        let id = entry["id"].as_str().unwrap();
        assert_eq!(old.detail(id).unwrap(),v1.detail(id).unwrap());
    }
    assert!(Catalog::validate(std::path::Path::new("v2.sqlite")).is_err());
}
'''


def check():
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "Cargo.toml").write_text(MANIFEST, encoding="utf8")
        (root / "reader.rs").write_text(READER, encoding="utf8")
        for name in ("src/error_codes.rs", "src/medical_reference/mod.rs",
                     "medical-reference/schema.sql", "medical-reference/medical-reference.sqlite"):
            dest = root / "core" / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(knowledge.HERE.parent / name, dest)
        (root / "v2.sqlite").write_bytes(knowledge.compile_pair(root / "v1.sqlite"))
        subprocess.run(["cargo", "test", "--offline", "-j", "1", "--lib"], cwd=root, check=True)


if __name__ == "__main__":
    check()
