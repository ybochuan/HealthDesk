"""Invented parser inputs only. Never used as native evidence."""
import unittest
from results import verify,selectors

class RawOutput(unittest.TestCase):
    def setUp(self):
        self.names=selectors()
        self.rows=[]
        for name in self.names:
            cls,method=name.split('#')
            for code in (1,0):
                self.rows.append(f'INSTRUMENTATION_STATUS: class={cls}\nINSTRUMENTATION_STATUS: numtests=10\n'
                                 f'INSTRUMENTATION_STATUS: test={method}\nINSTRUMENTATION_STATUS_CODE: {code}\n')
        self.end='INSTRUMENTATION_RESULT: stream=\nOK (10 tests)\n\nINSTRUMENTATION_CODE: -1\n'

    def test_complete(self):
        verify(''.join(self.rows)+self.end,self.names)

    def test_missing_or_duplicate(self):
        for rows in (self.rows[2:],self.rows[:-2]+self.rows[:2],self.rows[::-1],[]):
            with self.assertRaises(ValueError):
                verify(''.join(rows)+self.end,self.names)

    def test_skip_fail_or_crash(self):
        for code in ['-1','-2','-3','-4','2']:
            with self.assertRaises(ValueError):
                verify(''.join(self.rows).replace('CODE: 0','CODE: '+code,1)+self.end,self.names)
        with self.assertRaises(ValueError):
            verify(''.join(self.rows)+'INSTRUMENTATION_RESULT: shortMsg=Process crashed.\n'+self.end,self.names)

    def test_incomplete_or_wrong_total(self):
        for end in ['',self.end*2,self.end.replace('-1','0'),self.end.replace('10','9')]:
            with self.assertRaises(ValueError):
                verify(''.join(self.rows)+end,self.names)

    def test_other_class(self):
        with self.assertRaises(ValueError):
            verify(''.join(self.rows).replace('M6Cycle','Other')+self.end,self.names)
