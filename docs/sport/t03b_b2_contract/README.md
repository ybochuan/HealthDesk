# SD02-B2 synthetic owner / reconciliation / restore review boundary (2026-12-30)

**Partial B2 synthetic contract only.** Parent `65d38ced8e0c343d465534b3b219883ec2f1d68d`; B1 oracle unchanged. This model has no persisted acceptance, transaction, transport, adoption, authorization or receipt. The three return values are neutral review/unknown classifications, never capabilities.

## Actual source anchors

- f9f3ae5 / inherited current `p1/core/src/accounts_sport.rs` SHA 8dbb66efdca06c36ed2ff41f21c8559af963d6e8: lines 233–251 bind source identity to actual native account/member/file/locator, explicitly note future authorized restore needs separate provenance; 509–598 prove staged claim with real temporary guard, explicit rollback and no commit. Native source identity does **not** have the model's third component; the fixture includes a separate transport/source-instance boundary as a prospective contract check, not a change to source ID encoding.
- b89ca718ef402336227b33be1c9867e529aa1e1b `p1/core/src/family_backup.rs` SHA 5c1eed5046309cba6c3dc0c916c58bc0b4a713cd: lines 410–428 exact selected manifest/digest/scope and source binding; 457–489 candidate restore only under test feature and distinct target member/account; 489–496 immutable identity remap audit explicitly **not authorization mapping**. Actual archive/restore code not executed in this model.
- d57d5cc57a4ee068a742c7eabaf890de77db2fb7 `p1/core/src/r3_delivery.rs` 03d600e730a2180958ea2794adf79793c65f5ccb and `ingest_ledger.rs` 7337fae992124bb523986a62471812381335027a documented in design 3537abc: existing limited weight/sleep/daily_steps, exact intent/receipt and one-shot grant. No sport or historical restore grant. Cancelled/unknown/legacy outbox never imply re-send permission.

## Model constraints and limitations

The fixture uses a fabricated source/intent/historical-status digest and *separately supplied expected fixture digests*. No actual receipt bytes, archive validation, authentication, MemberAuthority, Room, SQLite or PKI. Labels B2-test-* are demonstration encodings, not production wire hashes. If an attacker controls all independently expected values, the oracle does not authenticate them. A complete matching shadow mapping only yields REVIEW_RESTORE_MAPPING_ONLY; it neither registers adoption nor grants access to old data. Exact same source owner + exact operation intent + independently expected history anchor may yield REVIEW_SAME_ORIGIN_ONLY, no receipt body or underlying record. Any mismatch, absent mapping, malformed shape or terminal CANCELLED/UNKNOWN/PENDING/REJECTED yields UNKNOWN. A mapping for this one fixture must bind original scope, source identity, expected history+archive digest and explicitly selected new account/member/instance and HealthOnly scope, and cannot replace the original history or operation. Actual Full/HealthOnly restore proof, duplicate mapping across archival batches, exact persistent reconciliation, real revocation, unknown commit outcomes, source-instance binding lifecycle, old sender states and cross-end protocol remain unimplemented/unvalidated.

## Actual execution

Cloud Linux, Python 3.12.16, stdlib-only isolated synthetic folder. Tests written first; initial `python3 -B -m unittest -v test_b2_review.py` exit 1, unittest loader 1 import ERROR `ModuleNotFoundError: No module named 'b2_review'`, **0 behavior tests ran; this is absent-interface error, not behavioral RED**. Minimal separate model implementation, tests unchanged: exit 0, 7/7 OK (0.005s). Repeated B1 6/6 (0.008s) then B2 7/7 (0.005s), both exit 0. Model tests may be reported as 13 across B1/B2, never added to earlier 43 native tests.

| Test | Actual assertion |
|--|--|
| exact_same_owner_review_without_mutation | Exact same synthetic origin/intent classifies review, all inputs unchanged |
| cross_account_member_instance_cannot_inherit | Each owner dimension altered independently => UNKNOWN |
| exact_operation_and_intent_digest_required | Mismatched operation, intent digest or source ID => UNKNOWN |
| cancelled_and_unknown_never_return_review_even_if_reanchored | CANCELLED/UNKNOWN/PENDING/REJECTED => UNKNOWN even with matching synthetic history anchor |
| candidate_mapping_needs_independent_matching_evidence | Exact candidate review only; missing mapping or changed target/origin/scope/archive/history/independent expected digest => UNKNOWN |
| no_rebind_by_rehashing_historical_origin | Rehash of source plus intent to new owner fails frozen history anchor |
| exact_review_never_creates_action_authority | Only bounded review/UNKNOWN vocabulary, extra grant/commit/send/receipt fields rejected |

Final SHA-256: b2_review.py (3827 bytes) 01a482eda1546453e7c4f5b092be22aa163e7ba7a084769ce29f97e770770e7a; test_b2_review.py (5241 bytes) bac71da5f9ae883e8a0b794cb3ebc09d616212df02662370bda36993b52af5a0. Run from its directory with command above. Unchanged B1 hashes verified against prior evidence.

Product code/official schema/marker/real guard/receipts remain untouched. No Windows attachment, Codex, remote CI, actual sync or legitimate database write. Formal B2, B3–B5 and T04 must receive separate native design and execution review; this does not grant a write or adoption.
