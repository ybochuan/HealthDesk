"""Run before Gradle. Reuse the repository verification metadata, never loosen verification."""
from pathlib import Path
import shutil
import sys

here = Path(__file__).resolve().parent
if sys.argv[1:] == []:
    (here / "gradle").mkdir(exist_ok=True)
    shutil.copyfile(here.parent / "android/gradle/verification-metadata.xml",
                    here / "gradle/verification-metadata.xml")
elif sys.argv[1:] == ["--assets"]:
    sys.path.insert(0, str(here.parents[1] / "p1/core/medical-reference"))
    import knowledge as hk
    out = here / "build/hk-assets"
    out.mkdir(exist_ok=True, parents=True)
    for name, expected in (
        ("synthetic", "ae60a7555d7d57d6356e34487d8c289d655f9021dd839369e72c9bff9b25711a"),
        ("engineering", "c4496e67c2348126ccda8020243a6a1cdbdb0ebc67b051b8f29a89d5d81de901"),
    ):
        package = hk.candidate(sample=name == "synthetic")
        if hk.sha256(package).hexdigest() != expected:
            raise ValueError("Different HK1 build. Check the pinned SQLite toolchain.")
        (out / (name + ".sqlite")).write_bytes(package)
else:
    raise SystemExit("Unknown mode")
