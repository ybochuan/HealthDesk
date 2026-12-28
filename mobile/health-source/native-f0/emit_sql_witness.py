"""Synthetic SQL-to-Kotlin witness. Reuse actual frozen HcLedger SELECT/DDL via prior probe.
No real Room, open member, hardware, database file, SDK or permission operation.
"""
import importlib.util
import json
import pathlib
import re
import struct
import sys

def make(root):
    root=pathlib.Path(root)
    old=root/'native/current_sdk_sql_probe.py'
    spec=importlib.util.spec_from_file_location('frozen_current_sdk_sql_probe',old)
    probe=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(probe)
    probe.LEDGER=(root/'native/HcLedger.kt').read_text(encoding='utf-8')
    probe.SQL=re.search(r'const val HC_CURRENT_SDK_HEAD = """([\s\S]*?)"""',probe.LEDGER).group(1)
    at='2026-11-01T06:00:00Z'
    from_='2026-11-01T05:00:00Z'
    until='2026-11-01T07:00:00Z'
    def raw_weight(origin,rid,client,version,metadata_version,when,offset,grams='61000.0'):
        text=json.dumps([origin,rid,version,grams,'g',len(grams.partition('.')[2]),when,offset,None,False,'WEIGHT'],separators=(',',':'))
        bits=struct.unpack('>q',struct.pack('>d',float(grams)))[0]
        return json.dumps([text,[rid,origin,client,metadata_version,at,0,None],[str(bits),offset*60]],separators=(',',':'))
    def raw_sleep(origin,rid,client,version,metadata_version,end):
        text=json.dumps(['SLEEP',origin,rid,version,[at,None,None],[end,480,None],[['light',at,end]],False,False],separators=(',',':'))
        return json.dumps([text,[rid,origin,client,metadata_version,at,0,None],[None,28800,[4]]],separators=(',',':'))
    def case(name,kind='WEIGHT',origin='o',rid='id',client='client',version=2,metadata_version=None,
             when=at,offset=480,grams='61000.0',sleep_end=until,alter=None,select=None):
        source=json.dumps(['source-space','android.hc.v1',kind],separators=(',',':'))
        a=probe.Admission('test_valid')
        a.setUp()
        try:
            db=a.db
            for table in ('hc_cursor','hc_event','hc_head','hc_seen','hc_sdk_identity'):
                db.execute(f'update {table} set source=? where source=?',(source,'A'))
            for table in ('hc_event','hc_head','hc_seen','hc_sdk_identity'):
                db.execute(f'update {table} set origin=?,record=? where origin=? and record=?',(origin,rid,'o','id'))
            if metadata_version is None:metadata_version=version if version is not None else 0
            raw=(raw_weight(origin,rid,client,version,metadata_version,when,offset,grams)
                 if kind=='WEIGHT' else raw_sleep(origin,rid,client,version,metadata_version,sleep_end))
            db.execute('update hc_event set revision=?,raw=?',(version,raw))
            db.execute('update hc_head set revision=?,raw=?',(version,raw))
            db.execute('update hc_sdk_identity set client_id=?',(client,))
            if alter:alter(db,source,rid,origin)
            args={'source':source,'origin':origin,'record':rid,'serial':'pass'}
            if select:args.update(select)
            rows=a.selected(**args)
            if len(rows)>1:raise RuntimeError('unexpected multiple heads')
            head=None if not rows else dict(zip(('raw','revision','client'),rows[0]))
            return {'case':name,'kind':kind,'origin':args['origin'],'record':args['record'],
                    'from':from_,'until':until,'head':head}
        finally:a.doCleanups()
    def tombstone(db,source,rid,origin):db.execute('insert into hc_sdk_deleted values(?,?)',(source,rid))
    def other_tombstone(db,source,rid,origin):db.execute('insert into hc_sdk_deleted values(?,?)',('other-signed-source',rid))
    def review_conflict(db,source,rid,origin):
        db.execute('insert into hc_seen values(?,?,?,?)',(source,origin,rid,'unproved-higher'))
        db.execute('insert into hc_event values(?,?,?,?,?,?)',(source,origin,rid,3,'unproved-higher','conflict'))
    return [
        case('active'),case('native-unknown-revision',version=None),case('native-no-client',client=None,version=None,metadata_version=17),
        case('native-long-version',version=9007199254740992),case('native-long-id',rid='x'*97),
        case('retained-not-current',alter=lambda db,*_:db.execute('delete from hc_seen')),
        case('review-only',alter=lambda db,*_:db.execute("update hc_seen set tag='review'")),
        case('same-source-tombstone',alter=tombstone),case('other-source-tombstone',alter=other_tombstone),
        case('higher-review-does-not-replace-head',alter=review_conflict),
        case('partial-baseline',alter=lambda db,*_:db.execute('update hc_cursor set page=0')),
        case('stale-cursor',select={'serial':'old'}),case('wrong-source',select={'source':'other-signed-source'}),
        case('wrong-origin',select={'origin':'other'}),case('wrong-record',select={'record':'other'}),
        case('deleted-head',alter=lambda db,*_:db.execute('update hc_head set deleted=1')),
        case('raw-metadata-invalid',grams='61000.00'),case('point-at-exclusive-until',when=until),
        case('native-offset-outside-v1',offset=900),case('native-subms-outside-v1',when='2026-11-01T06:00:00.000000001Z'),
        case('sleep-end-equals-until',kind='SLEEP'),
        case('sleep-end-crosses-until',kind='SLEEP',sleep_end='2026-11-01T07:00:00.001Z'),
        case('sleep-empty-interval',kind='SLEEP',sleep_end=at),
    ]

if __name__=='__main__':
    for row in make(sys.argv[1]):
        print(json.dumps(row,ensure_ascii=False,separators=(',',':')))
