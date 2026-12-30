"""Offline selector and raw am instrument -w -r output checker. Does not run adb."""
import argparse
import csv
import re
from pathlib import Path

def selectors():
    with Path(__file__).with_name('methods.tsv').open(encoding='utf8') as f:
        picked = [r['selector'] for r in csv.DictReader(f,delimiter='\t')
                  if r['group'] in ('ordinary','care')]
    if len(set(picked)) != 10 or len(picked)!=10:
        raise ValueError('unexpected method inventory')
    return picked

def verify(raw, expected):
    if re.search(r'FAILURES!!!|INSTRUMENTATION_(?:FAILED|ABORTED)|Process crashed|shortMsg=|INSTRUMENTATION_RESULT: (?:error|longMsg)=',raw):
        raise ValueError('runner failure')
    if re.findall(r'^INSTRUMENTATION_CODE: (.*)$',raw,re.M)!=['-1'] or not raw.rstrip().endswith('INSTRUMENTATION_CODE: -1'):
        raise ValueError('incomplete or repeated run')
    if re.findall(r'^OK \((\d+) tests?\)$',raw,re.M)!=[str(len(expected))]:
        raise ValueError('JUnit total')
    fields={}
    pending=None
    done=set()
    for line in raw.splitlines():
        if line.startswith('INSTRUMENTATION_STATUS: '):
            key,_,value=line[24:].partition('=')
            if key in ('class','test','numtests'):
                if key in fields:
                    raise ValueError('duplicate field')
                fields[key]=value
        elif line.startswith('INSTRUMENTATION_STATUS_CODE: '):
            name=fields.get('class','')+'#'+fields.get('test','')
            if name not in expected or name in done or fields.get('numtests')!=str(len(expected)):
                raise ValueError('missing, repeated or unexpected method')
            code=line.split(': ',1)[1]
            if code=='1' and pending is None:
                pending=name
            elif code=='0' and pending==name:
                done.add(name)
                pending=None
            else:
                raise ValueError('failed, skipped or mismatched method')
            fields={}
    if fields or pending or done!=set(expected):
        raise ValueError('incomplete statuses')

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('log',nargs='?',type=Path)
    args=parser.parse_args()
    methods=selectors()
    if args.log:
        verify(args.log.read_text(encoding='utf8'),methods)
        print('10/10 raw method pairs only. Verify exit, device, page size, APKs and authorization separately.')
    else:
        print(','.join(methods))
