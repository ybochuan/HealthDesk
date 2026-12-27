import unittest
import xml.etree.ElementTree as ET
from verify_android_auth import credential_ready, slot_button, opened_slot

PKG = 'org.healthdesk.preview'

class AuthReadinessTest(unittest.TestCase):
    def xml(self, content):
        return ET.fromstring('<hierarchy>'+content+'</hierarchy>')

    def test_prompt_focus_is_not_input_readiness(self):
        root = self.xml('<node package="com.android.systemui" resource-id="com.android.systemui:id/auth_credential_header"/>')
        self.assertFalse(credential_ready(root, 'Window{1 u0 BiometricPrompt}'))

    def test_only_focused_enabled_system_pin_field(self):
        field = '<node package="com.android.systemui" class="android.widget.EditText" resource-id="com.android.systemui:id/lockPassword" focused="true" enabled="true" password="true"/>'
        focus = 'Window{1 u0 BiometricPrompt}'
        self.assertTrue(credential_ready(self.xml(field), focus))
        self.assertFalse(credential_ready(self.xml(field.replace('focused="true"','focused="false"')), focus))
        self.assertFalse(credential_ready(self.xml(field.replace('enabled="true"','enabled="false"')), focus))
        self.assertFalse(credential_ready(self.xml(field.replace('com.android.systemui',PKG)), focus))
        self.assertFalse(credential_ready(self.xml(field), 'Window{1 u0 '+PKG+'/.MainActivity}'))

    def test_disabled_slot_label_is_not_clickable(self):
        body = '<node package="'+PKG+'" clickable="true" enabled="false" bounds="[1,2][9,10]"><node package="'+PKG+'" text="Unlock space A" enabled="true"/></node>'
        self.assertIsNone(slot_button(self.xml(body), PKG, 'A'))
        self.assertEqual((1,2,9,10),slot_button(self.xml(body.replace('enabled="false"','enabled="true"')),PKG,'A'))
        self.assertIsNone(slot_button(self.xml(body.replace('enabled="false"','enabled="true"')),PKG,'B'))

    def test_opened_is_specific_to_requested_slot_and_app(self):
        root=self.xml('<node package="'+PKG+'" text="Space A · Lock and switch"/>')
        self.assertTrue(opened_slot(root, PKG, 'A'))
        self.assertFalse(opened_slot(root, PKG, 'B'))
        self.assertFalse(opened_slot(root, 'other.app', 'A'))

if __name__ == '__main__': unittest.main()
