BEGIN IMMEDIATE;
CREATE TABLE measurements (
  seq INTEGER PRIMARY KEY,
  id TEXT NOT NULL UNIQUE,
  payload TEXT NOT NULL
);
CREATE TABLE audit (
  entry_id TEXT PRIMARY KEY REFERENCES measurements(id),
  action TEXT NOT NULL CHECK(action='create'),
  created TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ','now'))
);
PRAGMA user_version=1;
COMMIT;
