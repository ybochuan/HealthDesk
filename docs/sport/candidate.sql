-- Specification only. Never run against a profile. activity_events already exists.
CREATE TABLE sport_import_batch(
 batch_id TEXT PRIMARY KEY,
 created_at INTEGER NOT NULL, parser_version INTEGER NOT NULL CHECK(parser_version>0),
 format TEXT NOT NULL CHECK(format IN ('FIT','TCX','GPX')),
 file_manifest BLOB NOT NULL CHECK(length(file_manifest) BETWEEN 32 AND 640 AND length(file_manifest)%32=0),
 status TEXT NOT NULL CHECK(status IN ('confirmed','undone')),
 commit_operation_id TEXT NOT NULL UNIQUE,
 receipt_sha256 BLOB NOT NULL CHECK(length(receipt_sha256)=32),
 FOREIGN KEY(commit_operation_id,batch_id) REFERENCES sport_operation(operation_id,batch_id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE sport_source(
 source_id TEXT NOT NULL, revision INTEGER NOT NULL CHECK(revision>0),
 batch_id TEXT NOT NULL REFERENCES sport_import_batch,
 source_kind TEXT NOT NULL CHECK(source_kind IN ('FIT','TCX','GPX')),
 provider TEXT NOT NULL CHECK(provider='local'), transport TEXT NOT NULL CHECK(transport='file'),
 partition_hash BLOB NOT NULL CHECK(length(partition_hash)=32),
 file_sha256 BLOB NOT NULL CHECK(length(file_sha256)=32),
 stable_record_locator TEXT NOT NULL CHECK(length(stable_record_locator) BETWEEN 1 AND 96),
 schema_version INTEGER NOT NULL CHECK(schema_version=1), parser_version INTEGER NOT NULL CHECK(parser_version>0),
 content_sha256 BLOB NOT NULL CHECK(length(content_sha256)=32),
 precision TEXT NOT NULL CHECK(precision IN ('s','ms','us','ns')),
 quality INTEGER NOT NULL CHECK(quality>=0), origin TEXT NOT NULL CHECK(origin='file'),
 PRIMARY KEY(source_id,revision), UNIQUE(partition_hash,file_sha256,stable_record_locator,revision)
) STRICT;
CREATE INDEX sport_source_content ON sport_source(content_sha256);
CREATE TABLE sport_session(
 source_id TEXT NOT NULL, revision INTEGER NOT NULL,
 sport_type TEXT NOT NULL CHECK(sport_type IN ('CYCLING','RUN','WALK','HIKE','INDOOR_BIKE','TREADMILL','ELLIPTICAL','ROWER','UNKNOWN')),
 original_sport TEXT NOT NULL, start_utc_ms INTEGER NOT NULL, end_utc_ms INTEGER NOT NULL,
 time_basis TEXT NOT NULL, start_offset INTEGER NOT NULL CHECK(abs(start_offset)<=840),
 end_offset INTEGER NOT NULL CHECK(abs(end_offset)<=840),
 day_boundaries BLOB NOT NULL CHECK(length(day_boundaries)<=512),
 elapsed_ms INTEGER CHECK(elapsed_ms=end_utc_ms-start_utc_ms),
 timer_ms INTEGER CHECK(timer_ms BETWEEN 0 AND end_utc_ms-start_utc_ms),
 active_ms INTEGER CHECK(active_ms BETWEEN 0 AND coalesce(timer_ms,end_utc_ms-start_utc_ms)),
 facts BLOB NOT NULL CHECK(length(facts) BETWEEN 1 AND 65536),
 CHECK(end_utc_ms-start_utc_ms BETWEEN 1 AND 604800000),
 PRIMARY KEY(source_id,revision), FOREIGN KEY(source_id,revision) REFERENCES sport_source
) STRICT;
CREATE TABLE sport_stream_chunk(
 source_id TEXT NOT NULL, revision INTEGER NOT NULL,
 metric TEXT NOT NULL CHECK(metric IN ('HEART_RATE','SPEED','CADENCE','POWER','ALTITUDE','DISTANCE','STEP_RATE','STROKE_RATE')),
 chunk_no INTEGER NOT NULL CHECK(chunk_no BETWEEN 0 AND 4095),
 first_elapsed_ms INTEGER NOT NULL CHECK(first_elapsed_ms>=0),
 last_elapsed_ms INTEGER NOT NULL CHECK(last_elapsed_ms BETWEEN first_elapsed_ms AND 604800000),
 point_count INTEGER NOT NULL CHECK(point_count BETWEEN 1 AND 256),
 codec_version INTEGER NOT NULL CHECK(codec_version=1),
 payload BLOB NOT NULL CHECK(length(payload) BETWEEN 1 AND 65536),
 sha256 BLOB NOT NULL CHECK(length(sha256)=32),
 PRIMARY KEY(source_id,revision,metric,chunk_no), FOREIGN KEY(source_id,revision) REFERENCES sport_session
) STRICT;
CREATE INDEX sport_stream_range ON sport_stream_chunk(source_id,revision,metric,first_elapsed_ms);
CREATE TABLE sport_interval(
 source_id TEXT NOT NULL, revision INTEGER NOT NULL, kind TEXT NOT NULL CHECK(kind IN ('lap','segment','pause')),
 ordinal INTEGER NOT NULL CHECK(ordinal BETWEEN 0 AND 255),
 start_elapsed_ms INTEGER NOT NULL CHECK(start_elapsed_ms>=0),
 end_elapsed_ms INTEGER NOT NULL CHECK(end_elapsed_ms>start_elapsed_ms AND end_elapsed_ms<=604800000),
 facts BLOB NOT NULL CHECK(length(facts) BETWEEN 1 AND 65536),
 origin TEXT NOT NULL CHECK(origin IN ('SOURCE','LOCAL')), coverage TEXT NOT NULL CHECK(coverage IN ('unknown','partial','complete')),
 PRIMARY KEY(source_id,revision,kind,ordinal), FOREIGN KEY(source_id,revision) REFERENCES sport_session
) STRICT;
CREATE TABLE sport_link(
 activity_id TEXT NOT NULL, source_id TEXT NOT NULL, revision INTEGER NOT NULL,
 action TEXT NOT NULL CHECK(action IN ('sportImport','sportAttach','sportUndo')),
 event_seq INTEGER NOT NULL REFERENCES activity_events(seq),
 status TEXT NOT NULL CHECK(status IN ('attached','retired')),
 PRIMARY KEY(activity_id,source_id,revision), FOREIGN KEY(source_id,revision) REFERENCES sport_session
) STRICT;
CREATE UNIQUE INDEX sport_one_activity ON sport_link(source_id) WHERE status='attached';
CREATE TABLE sport_activity_head(
 activity_id TEXT PRIMARY KEY, primary_source_id TEXT NOT NULL, revision INTEGER NOT NULL,
 active_event_seq INTEGER NOT NULL REFERENCES activity_events(seq),
 head_revision INTEGER NOT NULL CHECK(head_revision>0),
 FOREIGN KEY(activity_id,primary_source_id,revision) REFERENCES sport_link
) STRICT;
CREATE TABLE sport_operation(
 operation_id TEXT PRIMARY KEY, action TEXT NOT NULL CHECK(action IN ('sportImport','sportAttach','sportSelect','sportUndo')),
 canonical_request_digest BLOB NOT NULL CHECK(length(canonical_request_digest)=32),
 expected_revision INTEGER NOT NULL CHECK(expected_revision>=0),
 batch_id TEXT NOT NULL REFERENCES sport_import_batch, target TEXT,
 receipt BLOB NOT NULL CHECK(length(receipt) BETWEEN 1 AND 65536), committed_at INTEGER NOT NULL,
 UNIQUE(operation_id,batch_id)
) STRICT;
