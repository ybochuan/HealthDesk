import base64
from pathlib import Path
import os
import unittest
import hdmb_gate as g

FROZEN=Path(os.environ["T08_FROZEN_ROOT"])

class ArchiveGateTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.reader=g.load_reader(FROZEN)
    def test_positive_exact_original_fixture(self):
        old=FROZEN/"mobile/android/app/src/androidTest/assets/m0.b64"
        self.reader.verify(base64.b64decode(old.read_bytes().strip(),validate=True))
    def test_authenticated_nonempty_same_manifest_is_rejected(self):
        self.assert_rejected_exact("nonempty-same-manifest")
    def test_authenticated_nonempty_with_consistent_manifest_is_rejected(self):
        self.assert_rejected_exact("nonempty-consistent-manifest")
    def test_authenticated_new_scope_empty_is_rejected(self):
        self.assert_rejected_exact("unknown-scope-empty")
    def test_authenticated_future_schema_empty_is_rejected(self):
        self.assert_rejected_exact("unknown-manifest-version")
    def test_authenticated_extra_object_and_terminal_tag_is_rejected(self):
        self.assert_rejected_exact("extra-authenticated-object")
    def assert_rejected_exact(self,name):
        # Test actual native cryptographic authentication of the intended fixture
        # before requesting the original strict reader to reject its semantics.
        wire,expected=g.case(self.reader,name)
        self.assertEqual(g.authenticated(self.reader,wire),expected)
        with self.assertRaises(ValueError):
            self.reader.verify(wire)


class StageCases(unittest.TestCase):
    def test_frozen_five_assets_authentic_and_rejected(self):
        reader=g.load_reader(FROZEN)
        for name in g.NAMES:
            with self.subTest(name=name):
                asset=Path(__file__).parent/"assets"/(name+".b64")
                wire=base64.b64decode(asset.read_bytes().strip(),validate=True)
                self.assertEqual(g.authenticated(reader,wire),g.expected_parts(reader,name))
                with self.assertRaises(ValueError):reader.verify(wire)

    def test_stage_six_files_and_reject_existing_directory(self):
        import stage_overlay as s
        import tempfile
        with tempfile.TemporaryDirectory() as tmp:
            target=Path(tmp)/"overlay-stage"
            result=s.stage(FROZEN,target)
            self.assertEqual(result["source_count"],25)
            self.assertEqual(len(result["files"]),6)
            for name,digest in result["files"].items():
                self.assertEqual(s.sha((target/name).read_bytes()),digest)
            with self.assertRaises(ValueError):s.stage(FROZEN,target)

    def test_changed_frozen_source_rejected(self):
        import stage_overlay as s
        import tempfile,shutil
        with tempfile.TemporaryDirectory() as tmp:
            root=Path(tmp)/"frozen"
            shutil.copytree(FROZEN,root)
            path=root/"p0/verify_hdmb_m0.py"
            path.write_bytes(path.read_bytes()+b"\n")
            with self.assertRaises(ValueError):s.stage(root,Path(tmp)/"overlay-stage")

    def test_changed_asset_rejected(self):
        import stage_overlay as s
        import tempfile,shutil
        with tempfile.TemporaryDirectory() as tmp:
            kit=Path(tmp)/"kit"
            shutil.copytree(Path(__file__).parent,kit)
            asset=kit/"assets"/"nonempty-consistent-manifest.b64"
            asset.write_bytes(asset.read_bytes()+b"\n")
            with self.assertRaises(ValueError):s.stage(FROZEN,Path(tmp)/"overlay-stage",kit)

if __name__=="__main__":unittest.main(verbosity=2)
