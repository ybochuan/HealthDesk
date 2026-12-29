import contextlib
import hashlib
import json
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
PACK = HERE / "medical-reference.sqlite"

def prepare(pack, output):
    return subprocess.run([sys.executable, str(HERE/"release.py"), "prepare",
        "--pack", str(pack), "--output", str(output), "--sequence", "1",
        "--summary-zh", "合成测试", "--summary-en", "Synthetic test"],
        capture_output=True, text=True)

def mutate_sqlite(pack, case):
    with contextlib.closing(sqlite3.connect(pack)) as db:
        sid, = db.execute("SELECT id FROM sources ORDER BY id LIMIT 1").fetchone()
        iid, payload = db.execute("SELECT id,payload FROM indicators ORDER BY id LIMIT 1").fetchone()
        item = json.loads(payload)
        if case == "extra-table":
            db.execute("CREATE TABLE extra(x)")
        elif case == "missing-source":
            db.execute("DELETE FROM sources WHERE id=?", (item["sourceIds"][0],))
        elif case == "duplicate-json":
            db.execute("UPDATE indicators SET payload=? WHERE id=?", ('{"id":"'+iid+'",'+payload[1:],iid))
        elif case == "lookup":
            db.execute("UPDATE indicators SET lookup='wrong' WHERE id=?", (iid,))
        elif case == "row-identity":
            item["id"] = "different"
            db.execute("UPDATE indicators SET payload=? WHERE id=?", (json.dumps(item,ensure_ascii=False),iid))
        elif case == "duplicate-id":
            db.execute("INSERT INTO indicators SELECT 'duplicate',category,lookup,payload FROM indicators WHERE id=?", (iid,))
        else:
            raise AssertionError(case)
        db.commit()

class ReleasePrepareTests(unittest.TestCase):
    def test_exact_bundled_bytes_are_validated_and_manifest_hash_matches(self):
        with tempfile.TemporaryDirectory() as folder:
            dest=Path(folder)/"payload.json"
            before=PACK.read_bytes()
            result=prepare(PACK,dest)
            self.assertEqual(result.returncode,0,result.stderr)
            data=json.loads(dest.read_text("utf-8"))
            self.assertEqual(data["version"],1)
            self.assertEqual(data["size"],len(before))
            self.assertEqual(data["sha256"],hashlib.sha256(before).hexdigest())
            self.assertEqual(PACK.read_bytes(),before)

    def test_invalid_pack_rejected_before_writing_manifest(self):
        for case in ("extra-table","missing-source","duplicate-json","lookup","row-identity","duplicate-id"):
            with self.subTest(case=case), tempfile.TemporaryDirectory() as folder:
                pack=Path(folder)/"candidate.sqlite";output=Path(folder)/"payload.json"
                shutil.copyfile(PACK,pack);mutate_sqlite(pack,case)
                before=pack.read_bytes()
                result=prepare(pack,output)
                self.assertNotEqual(result.returncode,0,case)
                self.assertFalse(output.exists(),case)
                self.assertEqual(pack.read_bytes(),before)

if __name__=="__main__":
    unittest.main()
