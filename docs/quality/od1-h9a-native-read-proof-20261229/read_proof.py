#!/usr/bin/env python3
"""Synthetic SQLite proof only: no app path, no external DB, no wire or permissions."""
import argparse
import hashlib
import json
import re
import sqlite3
import unittest
from pathlib import Path

BASE = 'f50aacf25121cc007ac95fa923b6a50aa2444809'
MOBILE = 'mobile/android/app'
JAVA = MOBILE + '/src/main/java/org/healthdesk/preview/'
KOTLIN = MOBILE + '/src/main/kotlin/org/healthdesk/preview/'
LOCK = Path(__file__).with_name('source-lock.tsv')

def git_blob(data):
    return hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()

def verify_sources(snapshot):
    result = {}
    for entry in LOCK.read_text().splitlines():
        ref, path, sha = entry.split('\t')
        data = (snapshot / ref / path).read_bytes()
        if git_blob(data) != sha:
            raise ValueError('Source blob mismatch: ' + path)
        result[path] = data.decode('utf-8')
    return result

def query_for(source, name):
    # Execute only exact single-literal frozen SELECT statements. Never pass untrusted SQL.
    pattern = r'@Query\("([^"\n]*)"\)\s+(?:public\s+)?(?:abstract\s+)?[\w<>]+\s+' + re.escape(name) + r'\('
    found = re.findall(pattern, source)
    if len(found) != 1 or not found[0].startswith('SELECT '):
        raise ValueError('Frozen DAO query not found: ' + name)
    return found[0]

def create_synthetic_db(sources):
    schema = json.loads(sources[MOBILE+'/schemas/org.healthdesk.preview.MemberDatabase/6.json'])['database']
    assert schema['version'] == 6
    db = sqlite3.connect(':memory:')
    db.row_factory = sqlite3.Row
    db.execute('PRAGMA foreign_keys=ON')
    # Exact exported Room v6 DDL, intentionally only four ordinary tables and outbox.
    for e in schema['entities']:
        if e['tableName'] not in {'member','weight_record','weight_revision','weight_draft','weight_outbox'}:
            continue
        db.execute(e['createSql'].replace('${TABLE_NAME}', e['tableName']))
        for index in e['indices']:
            db.execute(index['createSql'].replace('${TABLE_NAME}', e['tableName']))
    return db

def qrow(db, sql, **params):
    r=db.execute(sql,params).fetchone()
    return dict(r) if r is not None else None

WEIGHT = 'weight_record'
REVISION_COLUMNS = ('revisionId','recordId','spaceId','parentRevision','operationId','digest','schemaVersion',
                    'action','reason','value','unit','scale','day','time','zone','offsetMinutes',
                    'instantMinute','source','sourceInstance','savedAt')

# Planned SQL-only shape witness. It is neither an admission function nor an export proof.
# Call only on a newly constructed in-memory synthetic DB, inside read transaction.
def inspect_fixture(db, queries, space, record):
    if db.execute('PRAGMA query_only').fetchone()[0] != 1 or not db.in_transaction:
        raise ValueError('Read transaction required')
    member=qrow(db,queries['member_read'])
    if member is None or member['spaceId']!=space or member['createdAt']<=0 or member['revision']<1 or db.execute(queries['member_count']).fetchone()[0]!=1:
        return 'NO_CANDIDATE',None
    head = qrow(db,queries['record'],space=space,id=record)
    if head is None:
        return 'NO_CANDIDATE', None
    row=qrow(db,queries['revision'],space=space,id=head['currentRevision'])
    history=[dict(r) for r in db.execute(queries['history'],{'space':space,'id':record})]
    if row is None or len(history)!=1 or history[0]!=row or row['recordId']!=record:
        return 'REVIEW_HISTORY',None
    if row['action']!='ADD' or row['parentRevision'] is not None or row['schemaVersion']!=1:
        return 'REVIEW_HISTORY',None
    if row['source']!='SELF_MANUAL' or row['sourceInstance']!=space or row['spaceId']!=space:
        return 'REVIEW_SOURCE',None
    if not row['operationId'] or not re.fullmatch('[0-9a-f]{64}',row['digest']):
        return 'REVIEW_OPERATION',None
    if qrow(db,queries['operation'],space=space,id=row['operationId'])!=row:
        return 'REVIEW_OPERATION',None
    # Fixed selected scope; no draft's text or outbox's body is read.
    if db.execute('SELECT EXISTS(SELECT 1 FROM weight_draft WHERE spaceId=:space AND recordId=:record)',dict(space=space,record=record)).fetchone()[0]:
        return 'REVIEW_DRAFT',None
    # Existing SQL is used as evidence, not the sole gate: pending flag is not a delivery receipt.
    if db.execute(queries['blocked'],{'record':record,'revision':row['revisionId']}).fetchone()[0]:
        return 'REVIEW_LEGACY',None
    # Even cancelled rows are outside this first proof. No derivation of prior send/confirmation.
    if db.execute('SELECT EXISTS(SELECT 1 FROM weight_outbox WHERE spaceId=:space AND recordId=:record)',dict(space=space,record=record)).fetchone()[0]:
        return 'REVIEW_LEGACY',None
    # Raw reason held locally: no separate approval for text in this first preparation.
    if row['reason']!='':
        return 'REVIEW_FIELDS',None
    # This dictionary is the synthetic witness only, not a public DTO, wire or RawDigest.
    return 'ROW_SHAPE_ONLY', {k:row[k] for k in REVISION_COLUMNS}

def insert(db, table, fields):
    db.execute('INSERT INTO '+table+' ('+','.join(fields)+') VALUES ('+','.join('?' for _ in fields)+')',list(fields.values()))

class Tests(unittest.TestCase):
    def setUp(self):
        self.db=create_synthetic_db(SOURCES)
        self.addCleanup(self.db.close)
        self.space='synthetic-space-a'
        self.record='synthetic-record-a'
        self.revision='synthetic-revision-a'
        self.operation='synthetic-operation-a'
        self.row=dict(revisionId=self.revision,recordId=self.record,spaceId=self.space,parentRevision=None,
            operationId=self.operation,digest='a'*64,schemaVersion=1,action='ADD',reason='',value='61000.0',unit='g',
            scale=1,day='2026-12-29',time='08:15',zone='Asia/Shanghai',offsetMinutes=480,instantMinute=29975055,
            source='SELF_MANUAL',sourceInstance=self.space,savedAt=1798500000123)
        insert(self.db,'member',dict(singleton=1,spaceId=self.space,createdAt=1798500000000,revision=1))
        insert(self.db,'weight_record',dict(recordId=self.record,spaceId=self.space,currentRevision=self.revision,pending=1))
        insert(self.db,'weight_revision',self.row)
    def inspect(self, space=None, record=None):
        self.db.commit()
        before=self.db.serialize()
        self.db.execute('PRAGMA query_only=ON')
        self.db.execute('BEGIN')
        try:
            result=inspect_fixture(self.db,QUERIES,space or self.space,record or self.record)
        finally:
            self.db.execute('ROLLBACK')
        self.assertEqual(before,self.db.serialize())
        return result
    def change(self, **fields):
        self.db.execute('UPDATE weight_revision SET '+','.join(k+'=?' for k in fields)+' WHERE revisionId=?',list(fields.values())+[self.revision])
    def old(self,state='UNKNOWN',body=None):
        insert(self.db,'weight_outbox',dict(batchId='old-batch',spaceId=self.space,slot='A',slotId='a'*32,binding='b'*32,generation=1,
          scopeStart='2026-12-01T00:00:00Z',scopeEnd='2026-12-31T00:00:00Z',once=0,scopeDigest='',anchor='',
          recordId=self.record,revisionId=self.revision,sequence=1,digest='c'*64,body=body,state=state,task='',paused=0,retryBoot=0,retryUntil=0))
    def test_full_original_fields(self):
        state,raw=self.inspect()
        self.assertEqual(state,'ROW_SHAPE_ONLY')
        self.assertEqual(raw,self.row)
    def test_pending_is_not_evidence(self):
        self.db.execute("UPDATE weight_record SET pending=0")
        self.assertEqual(self.inspect()[0],'ROW_SHAPE_ONLY')
    def test_read_transaction_required(self):
        with self.assertRaises(ValueError): inspect_fixture(self.db,QUERIES,self.space,self.record)
    def test_member_mismatch(self):
        self.db.execute("UPDATE member SET spaceId='wrong-space'")
        self.assertEqual(self.inspect(),('NO_CANDIDATE',None))
    def test_sqlite_write_refused(self):
        self.db.commit(); self.db.execute('PRAGMA query_only=ON')
        with self.assertRaises(sqlite3.OperationalError): self.db.execute("UPDATE weight_record SET pending=0")
    def test_unknown_scope(self):
        self.assertEqual(self.inspect(space='other-space'),('NO_CANDIDATE',None))
    def test_unknown_record(self):
        self.assertEqual(self.inspect(record='other-record'),('NO_CANDIDATE',None))
    def test_repository_dto_loses_operation(self):
        dto=re.search(r'internal data class WeightVersion\((.*?)\n\)',SOURCES[KOTLIN+'DailyWeight.kt'],re.S).group(1)
        self.assertNotIn('operation',dto)
        self.assertNotIn('digest',dto)
        self.assertEqual(self.inspect()[1]['operationId'],self.operation)
    def test_missing_head(self):
        self.db.execute("UPDATE weight_record SET currentRevision='missing'")
        self.assertEqual(self.inspect(),('REVIEW_HISTORY',None))
    def test_revision_of_other_record(self):
        insert(self.db,'weight_record',dict(recordId='other',spaceId=self.space,currentRevision='other-rev',pending=1))
        insert(self.db,'weight_revision',dict(self.row, recordId='other',revisionId='other-rev',operationId='other-op'))
        self.db.execute("UPDATE weight_record SET currentRevision='other-rev' WHERE recordId=?",(self.record,))
        self.assertEqual(self.inspect(),('REVIEW_HISTORY',None))
    def test_two_revisions(self):
        insert(self.db,'weight_revision',dict(self.row,revisionId='second',operationId='second-op',action='CORRECT',parentRevision=self.revision))
        self.db.execute("UPDATE weight_record SET currentRevision='second'")
        self.assertEqual(self.inspect(),('REVIEW_HISTORY',None))
    def test_void(self):
        self.change(action='VOID')
        self.assertEqual(self.inspect(),('REVIEW_HISTORY',None))
    def test_parent_present(self):
        self.change(parentRevision='unproved-parent')
        self.assertEqual(self.inspect(),('REVIEW_HISTORY',None))
    def test_schema_new(self):
        self.change(schemaVersion=2)
        self.assertEqual(self.inspect(),('REVIEW_HISTORY',None))
    def test_delegated_source(self):
        self.change(source='CAREGIVER_MANUAL')
        self.assertEqual(self.inspect(),('REVIEW_SOURCE',None))
    def test_other_instance(self):
        self.change(sourceInstance='another-instance')
        self.assertEqual(self.inspect(),('REVIEW_SOURCE',None))
    def test_empty_operation_id(self):
        self.change(operationId='')
        self.assertEqual(self.inspect(),('REVIEW_OPERATION',None))
    def test_missing_digest(self):
        self.change(digest='not-a-digest')
        self.assertEqual(self.inspect(),('REVIEW_OPERATION',None))
    def test_unknown_legacy(self):
        self.old('UNKNOWN')
        self.assertEqual(self.inspect(),('REVIEW_LEGACY',None))
    def test_committed_legacy(self):
        self.old('COMMITTED')
        self.assertEqual(self.inspect(),('REVIEW_LEGACY',None))
    def test_cancelled_legacy_is_not_permission(self):
        self.old('CANCELLED')
        self.assertEqual(self.db.execute(QUERIES['blocked'],{'record':self.record,'revision':self.revision}).fetchone()[0],0)
        self.assertEqual(self.inspect(),('REVIEW_LEGACY',None))
    def test_invalid_original_value_is_never_marked_admitted(self):
        # Room raw shape witness need not imply common-domain validity. No status is send-ready.
        self.change(value='0')
        self.assertEqual(self.inspect()[0],'ROW_SHAPE_ONLY')
    def test_reason(self):
        self.change(reason='synthetic free text')
        self.assertEqual(self.inspect(),('REVIEW_FIELDS',None))
    def test_draft_is_not_fact(self):
        insert(self.db,'weight_draft',dict(singleton=1,spaceId=self.space,draftId='synthetic-edit',editVersion=1,
          operationId='draft-op',recordId=self.record,parentRevision=self.revision,value='',unit='g',day='',time='',zone='',offsetMinutes=None,reason='',updatedAt=1))
        self.assertEqual(self.inspect(),('REVIEW_DRAFT',None))

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--snapshot',type=Path,required=True,help='fixture source tree grouped by exact commit')
    args=parser.parse_args()
    SOURCES=verify_sources(args.snapshot)
    QUERIES={n:query_for(SOURCES[JAVA+'WeightTables.java'],n) for n in ['record','revision','operation','history']}
    QUERIES['blocked']=query_for(SOURCES[JAVA+'OutboxTables.java'],'blocked')
    QUERIES['member_read']=query_for(SOURCES[JAVA+'MemberDatabase.java'],'read')
    QUERIES['member_count']=query_for(SOURCES[JAVA+'MemberDatabase.java'],'count')
    print(f'Frozen source blobs {len(SOURCES)}; SQLite {sqlite3.sqlite_version}; exact DAO SELECT statements {len(QUERIES)}',flush=True)
    unittest.main(argv=[__file__],verbosity=2)
