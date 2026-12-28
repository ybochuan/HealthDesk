import unittest
from hc_ui_grant_probe import guard_device, strict_result, diagnostic_result, verify_same_boot

GOOD={"name":"HD05eUiGrantSynthetic","guest_name":"HD05eUiGrantSynthetic","sdk":"36",
      "hardware":"ranchu","abi":"x86_64","model":"sdk_gphone64_x86_64","page":"4096","boot_complete":"1",
      "airplane":"1","boot_id":"321e4567-e89b-12d3-a456-426614174000","utc_day":"2026-12-28"}
SUCCESS="INSTRUMENTATION_STATUS_CODE: 1\nINSTRUMENTATION_STATUS_CODE: 0\nOK (1 test)\nINSTRUMENTATION_CODE: -1\n"
def diag(visible):
    lines=["HC05E_DIAG sdk=36 extension=17"]
    for ago in range(7,0,-1):
        seg=int(ago<=2); pos=bool(seg and visible)
        v=str(pos).lower(); s=int(pos)
        lines.append(f"HC05E_DIAG ago={ago} segments={seg} defaultMetric={v} defaultSources={s} defaultWriter={v} filteredMetric={v} filteredSources={s} filteredWriter={v}")
    return "\n".join(lines)
class ProbeTest(unittest.TestCase):
    def test_requires_exact_isolated_identity(self):
        guard_device("emulator-5588",GOOD)
        for key,val in [("name","other"),("guest_name","other"),("sdk","37"),("hardware","other"),("abi","arm64-v8a"),("page","16384"),("model","sdk_gphone16k_x86_64"),("airplane","0"),("boot_complete","0"),("boot_id",""),("utc_day",""),("utc_day","20261228")]:
            with self.subTest(key=key),self.assertRaises(ValueError):
                guard_device("emulator-5588",dict(GOOD,**{key:val}))
        for serial in ["OPPO-CODE","emulator-5589","emulator-5552","emulator-9999"]:
            with self.assertRaises(ValueError): guard_device(serial,GOOD)
    def test_no_new_boot_or_midnight(self):
        verify_same_boot(GOOD,dict(GOOD))
        for key,val in [("boot_id","221e4567-e89b-12d3-a456-426614174000"),("utc_day","2026-12-29"),("name","wrong")]:
            with self.assertRaises(ValueError): verify_same_boot(GOOD,dict(GOOD,**{key:val}))
    def test_runner_success_requires_one_started_passed_and_code(self):
        self.assertTrue(strict_result(0,SUCCESS))
        for text in [SUCCESS+"FAILURES!!!\n",SUCCESS.replace("CODE: 0","CODE: -2"),SUCCESS.replace("CODE: -1","CODE: 0"),
                     SUCCESS.replace("OK (1 test)","OK (0 tests)"),SUCCESS+"INSTRUMENTATION_STATUS_CODE: -3\n",
                     SUCCESS+"INSTRUMENTATION_STATUS_CODE: 0\n",SUCCESS+"INSTRUMENTATION_FAILED", "OK (1 test)"]:
            self.assertFalse(strict_result(0,text))
        self.assertFalse(strict_result(1,SUCCESS))
    def test_diagnostic_is_visibility_only(self):
        self.assertEqual("RAW_PRESENT_AGGREGATE_ABSENT",diagnostic_result(diag(False)))
        self.assertEqual("AGGREGATE_VISIBLE",diagnostic_result(diag(True)))
        mixed=diag(True).replace("ago=2 segments=1 defaultMetric=true","ago=2 segments=1 defaultMetric=false")
        self.assertEqual("INCONCLUSIVE_MIXED",diagnostic_result(mixed))
        missing="\n".join(diag(False).splitlines()[:-1])
        self.assertEqual("INCONCLUSIVE_FIXTURE",diagnostic_result(missing))
        nonfixture=diag(True).replace("ago=7 segments=0","ago=7 segments=1")
        self.assertEqual("INCONCLUSIVE_FIXTURE",diagnostic_result(nonfixture))
        self.assertEqual("INCONCLUSIVE_FIXTURE",diagnostic_result(diag(True).replace("extension=17","extension=22")))
if __name__=="__main__":unittest.main(verbosity=2)
