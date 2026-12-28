"""Source topology regression for the three legacy foreground launch seams.
JVM revocation semantics are covered by ExperimentRevocationsTest; Compose runtime
and Android lifecycle are independent native acceptance gates.
"""
import pathlib
import re
import unittest

APP = pathlib.Path(__file__).resolve().parents[1] / 'mobile/android/app/src'
PREVIEW = 'kotlin/org/healthdesk/preview/'


class ForegroundClaimSource(unittest.TestCase):
    def text(self, lane, name):
        return (APP / lane / (PREVIEW + name)).read_text(encoding='utf-8')

    def test_actual_entries_never_launch_without_an_admitted_token(self):
        for lane, name, entry, launch in [
            ('m4Lab','M4Entry.kt','state','LaunchedEffect(state)'),
            ('m5Synthetic','HcLabEntry.kt','controller','LaunchedEffect(controller)'),
            ('m5Hc','HcEntry.kt','valid','fun work(')
        ]:
            with self.subTest(lane=lane):
                source = self.text(lane,name)
                self.assertNotIn('experimentRevocation(',source)
                self.assertRegex(source, r'val claim = gate\.claimForegroundExperiment\(epoch')
                self.assertIn('claim?.let(gate::releaseForegroundExperiment)',source)
                condition = source.index('if (admitted != true)')
                self.assertLess(source.index('admitted = claim != null'),condition)
                self.assertLess(condition,source.index(launch,condition))
                guard = source[condition:source.index(launch,condition)]
                if lane == 'm5Hc':
                    # Compose inline key must use a structured branch.
                    self.assertNotIn('return@key',source)
                    self.assertRegex(guard,r'\n                \} else \{\n\s*$')
                else:
                    self.assertRegex(guard,r'return@HdCard')
        hc = self.text('m5Hc','HcEntry.kt')
        self.assertIn('AtomicBoolean(false)',hc)
        self.assertIn('valid.set(claim != null)',hc)

    def test_hc_return_free_branch_contains_all_authorized_work(self):
        source = self.text('m5Hc','HcEntry.kt')
        begin = source.index('                if (admitted != true) {')
        self.assertIn('\n                } else {\n',source[begin:])
        boundary = source.index('\n                } else {\n',begin)
        end = source.index('\n                }\n            }\n        }\n    }\n}',boundary)
        denied = source[begin:boundary]
        allowed = source[boundary:end]
        for token in ['fun work(', 'gate.experiment(epoch,', 'permission.launch(', 'platform.read(',
                      'R.string.hc_sdk_check', 'R.string.hc_once', 'R.string.hc_reset']:
            self.assertNotIn(token,denied)
            self.assertEqual(source.count(token),allowed.count(token))
            self.assertIn(token,allowed)
        self.assertIn('if (busy || !valid.get()) return',allowed)
        self.assertNotIn('return@key',source)

    def test_gate_admission_remains_authorized_and_disposal_cannot_restart_composable(self):
        source=self.text('main','MemberGate.kt')
        begin=source.index('internal fun claimForegroundExperiment')
        end=source.index('    // Main-thread only.',begin)
        body=source[begin:end]
        for token in ['request.epoch == epoch','active != null','foreground','deviceReady()','authority.active(request)','experiments.claimOrDispose(admitted, revoke)']:
            self.assertIn(token,body)
        release=body[body.index('internal fun releaseForegroundExperiment'):]
        self.assertIn('experiments.release(claim)',release)
        self.assertNotIn('experimentGeneration++',release)
        self.assertIn('experimentGeneration++',source[source.index('fun cancelExperiment'):begin])

if __name__=='__main__':
    unittest.main()
