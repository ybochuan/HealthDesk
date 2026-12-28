import unittest
from pathlib import Path
import re
from verify_m6_follow_diagnostics import validated_lines, report, STAGES, COUNTS

RUN="a"*32

class TraceBoundaryTest(unittest.TestCase):
    def good(self,*lines):
        return "m6diag.v1 "+RUN+"\n"+"\n".join(lines)+"\n"

    def test_fixed_stage_counts_and_readback(self):
        rows=("stage=create_due_open","failed=create_due_open","count.expected_open=0",
              "count.active_a=1","count.history=-1","count.error.storage.failed=1",
              "readback=row_and_revision")
        self.assertEqual(list(rows),validated_lines(self.good(*rows),RUN))

    def test_wrong_run_or_invalid_header_is_not_printed(self):
        for value in ("m6diag.v1 "+"b"*32+"\nstage=create_save","opaque",self.good("stage=create_save")):
            with self.assertRaises(ValueError):
                validated_lines(value,"b"*32 if value==self.good("stage=create_save") else RUN)

    def test_raw_semantics_unknown_fields_free_text_and_invalid_counts_rejected(self):
        for entry in ("count.raw=1","stage=some person","count.expected_reason=medical data",
                      "readback=success bypass","count.active_a=1000","failed=create_save\x00",
                      "count.active_a=01","proof="+RUN,"count.active_a=-2"):
            with self.subTest(entry=entry),self.assertRaises(ValueError):
                validated_lines(self.good(entry),RUN)

    def test_bounded_trace(self):
        with self.assertRaises(ValueError): validated_lines(self.good(*["stage=create_save"]*128),RUN)
        with self.assertRaises(ValueError): validated_lines("X"*32769,RUN)

    def test_reporting_malformed_trace_does_not_echo_guest_text(self):
        import contextlib,io
        class Fake:
            def adb(self,*args):
                if args[-1].endswith("m6-follow-proof"): return "b"*32
                return "PRIVATE_NOT_FOR_OUTPUT"
        output=io.StringIO()
        with contextlib.redirect_stdout(output): report(Fake(),"org.healthdesk.preview.m6",RUN)
        self.assertEqual("M6_FOLLOW_DIAG missing_or_invalid\nM6_FOLLOW_DIAG current_final_proof=no\n",output.getvalue())

    def test_exact_run_proof_only(self):
        import contextlib,io
        class Fake:
            def adb(self,*args):
                if args[-1].endswith("m6-follow-proof"): return RUN
                return "m6diag.v1 "+RUN+"\nfailed=create_reason_visible\nreadback=not_observed"
        output=io.StringIO()
        with contextlib.redirect_stdout(output): report(Fake(),"org.healthdesk.preview.m6",RUN)
        self.assertEqual("M6_FOLLOW_DIAG failed=create_reason_visible\nM6_FOLLOW_DIAG readback=not_observed\nM6_FOLLOW_DIAG current_final_proof=yes\n",output.getvalue())
        self.assertNotIn(RUN,output.getvalue())

    def test_source_stage_and_count_allowlist_and_readback_write_fence(self):
        source=(Path(__file__).resolve().parents[1]/
                "mobile/android/app/src/m6Test/kotlin/org/healthdesk/preview/M6FollowForegroundTest.kt").read_text(encoding="utf-8-sig")
        stages=set(re.findall(r'step\("([a-z_]+)"',source))|{"setup"}
        keys=set(re.findall(r'"([a-z_]+)" to (?:count|\()',source))
        codes={"error."+x for x in re.findall(r'"((?:input|record|operation|session|storage|app)\.[A-Za-z]+)"',source)}
        self.assertEqual(STAGES,stages)
        self.assertEqual(COUNTS,keys|codes)
        self.assertEqual(4,len(re.findall(r'click\("Save"\)',source)))
        probe=source.split("private fun readbackCreated(",1)[1].split("@Test",1)[0]
        for forbidden in ('click("Save")','uniqueClick("Save")','member('):
            self.assertNotIn(forbidden,probe)
        for timeout in ("65000","40000","ms:Long=12000"):
            self.assertIn(timeout,source)
        self.assertIn('throw AssertionError("M6_FOLLOW_STAGE="',source)

if __name__=="__main__": unittest.main()
