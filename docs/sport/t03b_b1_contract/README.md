# T03-B B1 synthetic digest/readproof contract evidence (2026-12-30)

**Partial B1 contract oracle only, not native implementation or acceptance.** Exact parent `3537abcf30483c67761913d875d9ddeadb68a881`; frozen design `sd02-t03b-persistent-ref-design-20261230.md` and previously verified Windows T03-A remain unchanged. Reviewed exact `accounts_sport.rs` 8dbb66efdca06c36ed2ff41f21c8559af963d6e8 (staged source/file/fact/projection, Unknown), `sport/parsers/fit.rs` aee6cc5e0722f7fb0f716473e786cb78651138e4 (parser types), and declaration-only `candidate.sql` 37a1eae4520765792addf5f2c0b2b55008115479 (source, session, chunk, intervals, bounded points). No source files changed.

## Scope and limitations

A two-chunk synthetic single FIT-shaped RUN with known HR data, strictly typed JSON reference and fixed owner, raw dummy bytes (explicitly not FIT), per-chunk canonical model digest, ordered complete manifest, fact digest distinct from explicit offset/day projection digest. All digest domain labels `B1-test-*` and encoding are **model-only proposals**, not actual Rust canonical wire bytes, persisted SportRef, schema or final cryptographic authentication. Point ordering and value range constrain only this fixture; missing HR data in real sessions is not prohibited by this oracle. Caller-controlled digests alone do not establish authenticity. The expected synthetic owner is a supplied model input, not a real MemberAuthority or permission.

The only success value is `READPROOF_ONLY_PERSISTED_UNKNOWN`; inputs are unchanged. No persistent path, commit, actual ticket, real authority, user profile data, database, receipt, device, network, formal DDL/marker or source identity adoption. Python contract evidence does not validate real parser/SQLCipher/Rust/W12/member/backup/sync or any previous native branch. Intervals, codec payload decode/coverage, multi-metric chunks, actual strict native event+fact resolver, restored adoption/ownership, real history TCX exclusivity and authority/revocation remain outstanding; B1 is **partial**, B2–B5 and T04 are unimplemented/not run. No Windows reattachment, large Rust build, Codex or CI.

## Test-first actual execution

Cloud Linux, Python 3.12.16, isolated synthetic files with stdlib only. First wrote tests then ran `python3 -B -m unittest -v test_b1_proof.py`. Exit 1, unittest loader 1 import ERROR, `ModuleNotFoundError: No module named 'b1_proof'`, 0 executed behavior tests. This is a missing-interface error, **not behavioral RED**. Added the minimal separate model implementation without changing test source, then same command exit 0, 6 tests OK (0.004s); repeated same command exit 0, 6/6 OK (0.009s). No native runner was invoked; do not add six to previous native 43.

| Test | Scenario |
|--|--|
| valid_proof_is_read_only_and_unknown_persistence | Fixed complete synthetic fixture returns readproof-only and unchanged data |
| strict_ref_shape_and_types | Version/revision type, missing/unknown field, wrong SHA, duplicate key, null rejected |
| wrong_owner_source_locator_and_raw_bytes | Other synthetic member, alternate locator/type/parser/revision, changed raw bytes rejected |
| complete_chunk_manifest_not_empty_or_reordered | Missing, reordered, duplicated, altered, empty chunks/points and wrong codec/index rejected |
| invalid_points_even_if_all_model_hashes_recomputed | Beyond session, negative, boolean or invalid points fail even after rebuilding model fact+projection hashes |
| projection_not_fact_and_day_must_match | Wrong day/offset/version/type rejected; allowed alternate explicit day changes only projection digest |

Exact final file bytes from SHA-256:
- `b1_proof.py` 4,370 bytes, `788eaca56502b4a8d8089565cda8896e78d74ea7a515c5dcf1ff4cd3907eddab`
- `test_b1_proof.py` 5,440 bytes, `17b8a4f8f89a7deeac4a6c08f4cbe30f5f2e96dd28d8fd9bb8b4eba9e622a4d9`

Reproduce from this directory with `python3 -B -m unittest -v test_b1_proof.py`. The six tests run the test oracle, not HealthDesk. Full native B1/T04 acceptance stays gated on independent formal review and actual native proofs; never authorize production from this candidate.
