import tempfile, unittest
from pathlib import Path
import inventory
NS='https://schema.gradle.org/dependency-verification'
def xml(parts, config='<verify-metadata>true</verify-metadata><verify-signatures>false</verify-signatures>'):
    return f'<verification-metadata xmlns="{NS}"><configuration>{config}</configuration><components>{parts}</components></verification-metadata>'.encode()
def component(g='org.example',n='a',v='1.0',artifact='a-1.0.jar',digest='a'*64):
    return f'<component group="{g}" name="{n}" version="{v}"><artifact name="{artifact}"><sha256 value="{digest}"/></artifact></component>'
class InventoryTests(unittest.TestCase):
    def test_lock_config_exact_and_empty(self):
        r=inventory.parse_lock(b'# comment\norg.example:a:1.0=debugRuntimeClasspath,releaseRuntimeClasspath\nempty=lint\n')
        self.assertEqual(r,{'org.example:a:1.0':('debugRuntimeClasspath','releaseRuntimeClasspath')})
    def test_refuse_duplicate_coordinate_and_config_overlap(self):
        for s in ['g:a:1=x\ng:a:1=y','g:a:1=x,x','g:a:1=x\ng:a:2=x','g:a:1=x\nempty=x','empty=x\nempty=y']:
            with self.subTest(s=s), self.assertRaises(ValueError): inventory.parse_lock((s+'\n').encode())
    def test_refuse_malformed_lock(self):
        for s in ['g:a=x','g:a:1=','g:a:1=x y','g:a:1=x=bad','g:a:1=x\ninvalid','g:a:1=,x']:
            with self.subTest(s=s), self.assertRaises(ValueError): inventory.parse_lock(s.encode())
    def test_exact_verification_artifact_digest(self):
        r=inventory.parse_verification(xml(component()))
        self.assertEqual(r,{'org.example:a:1.0':{'a-1.0.jar':'a'*64}})
    def test_refuse_duplicate_invalid_or_unhashed(self):
        parts=[component()+component(),component(digest='b'*63),component().replace('<sha256 value="'+'a'*64+'"/>',''),component().replace('</artifact>','<sha256 value="'+'b'*64+'"/></artifact>'),component()+component(n='a',artifact='other.jar')]
        for part in parts:
            with self.subTest(part=part), self.assertRaises(ValueError): inventory.parse_verification(xml(part))
    def test_refuse_metadata_disabled_or_xml_entity(self):
        for data in [xml(component(),'<verify-metadata>false</verify-metadata><verify-signatures>false</verify-signatures>'),b'<!DOCTYPE x [<!ENTITY y "x">]>'+xml(component())]:
            with self.assertRaises(ValueError): inventory.parse_verification(data)
    def test_inventory_never_claims_artifact_or_license_approval(self):
        r=inventory.summarize({'ordinary':{'g:a:1':('releaseRuntimeClasspath',)}},{'g:a:1':{'a.jar':'a'*64},'g:b:1':{'b.jar':'b'*64}})
        self.assertEqual(r['locked_unique'],1);self.assertEqual(r['metadata_only'],1)
        self.assertEqual(r['scope_counts']['ordinary']['releaseRuntimeClasspath'],1)
        self.assertFalse(r['actual_artifacts_verified']);self.assertFalse(r['license_review_complete'])
        self.assertEqual(r['components'][0]['license_status'],'NOT_REVIEWED')
    def test_missing_locked_component_rejected(self):
        with self.assertRaises(ValueError): inventory.summarize({'ordinary':{'g:a:1':('releaseRuntimeClasspath',)}},{})
    def test_exact_git_blob_guard(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'a';p.write_bytes(b'abc')
            self.assertEqual(inventory.read_locked(p,'f2ba8f84ab5c1bce84a7b441cb1959cfc7093b7f'),b'abc')
            p.write_bytes(b'abd')
            with self.assertRaises(ValueError): inventory.read_locked(p,'f2ba8f84ab5c1bce84a7b441cb1959cfc7093b7f')
