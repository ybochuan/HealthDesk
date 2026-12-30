# SD02 T04-A1 · FIT 原生只读证明（2026-12-30）

独立候选 `candidate/sd02-t04-a1-native-dot-20261230` 从 [T04-A 设计第 6 节](sd02-t04-a-persistent-design-review-20261230.md) 的 `28842a8d08f54c94244082afd9a0167f4f1897c9` 开始，其父为 `b848169e0a75cce0512d743918432a18df0735c2`。本次止于 A1。结果只允许 `ReadproofOnly(PersistedFitReview::Unknown)`，不交付票据、回执、授权或持久成功状态。

## 与既有证据的关系

- [B1](t03b_b1_contract/README.md) 的 RUN/HR 模型摘要和时间上限未移植。[B2](t03b_b2_contract/README.md) 的历史回执和恢复映射不能取得当前成员权限。SD02-A 的 candidate::detail_facts 使用另一套测试身份、事件和模拟持久布局，本次不引入该写入路径。
- 本次只在 accounts_sport_tests.rs 追加测试模块声明。父模块已有 test 与 sport-workbench-candidate 双条件。227 个已跟踪 core/src 输入中，226 个与父树 Git blob 相同，另一个剥离四行后与父树相同。运动契约 11 个跟踪文件均未改。
- [实现与测试](../../p1/core/src/sport/t04_a1_native_readproof_tests.rs) 使用 Scratch 和真实 Accounts 合成 SQLCipher 成员。事实声明只存在于独立内存 SQLite，未写入成员库，未分配 marker。现有活动的手录写入仅用于构造非空合成历史。读前后比较 user_version、total_changes、schema_objects、活动回放及原始 seq/payload，核对空闲计时没有续期。成功样本设置 SQLite query_only 并重复读取。
- 先 capture_member，再由 sport_inspect 校验当前票据、持有字节、期限、活动历史及身份。它执行 inspect_bytes，复用 fit::parse、fit::canonical、project_day。解析器继续限定单场 CYCLING、4 MiB、4096 点、256 圈。独立重读 held FIT 推导所需事实段。结束前再次核验原生权限和票据。source_id 只沿用本地账户、成员、FIT、session/0 与文件摘要的现有绑定，未声称正式来源身份或恢复沿用。
- 单源声明按原生确定性序列化字节严格匹配 StagedSportRef 与投影。测试页每两点一组，按 SQLite 追加顺序逐行验证位置、类型、首索引、数量、起止毫秒、来源、revision、payload 及 SHA-256。每段逐字节比对实际 FIT 的规范输出，最后对全部读取的 payload 计算整体摘要。只有精确数量的 session、lap、chunk 被接受。这里的页大小、rowid 顺序和 codec 标签仅为夹具约定。
- B3 覆盖真实旧 TCX 历史，B4 的旧 marker 11 加声明表仍可能被旧 Rust 只读打开，现状保留。B5 继续验证现有三类 R3 数据、重复请求和恢复后旧回执不授权。没有为运动增加 wire、grant 或采用历史回执的逻辑。

## 行为 RED 与定向复验

初版解析函数仅调用 sport_inspect。正控通过后从内存 SQLite 删除最后一段，旧预览仍有效，缺段没有被拒绝。RED 在测试断言处退出 101，0/1，耗时 2.98 秒。该失败证明只核对预览不足以证明声明完整。补充逐行校验后同一用例通过。

```text
assertion `left == right` failed
  left: None
 right: Some("input.invalid")
```

| A1 用例 | 实际断言 |
|---|---|
| missing_final_chunk_is_not_a_complete_source | 删除末段后返回 input.invalid |
| rejects_missing_extra_duplicate_reordered_and_foreign_parts | 23 种独立改变，含缺失、额外、重复、位置交换、范围、未知类型、超长内容、错误段摘要、跨来源、成员、账户、codec、投影 |
| rehashed_payload_cannot_change_native_facts | 9 种更改并重算段摘要，含类型、精度、圈计时、时间、单位、缺失与零 |
| rejects_alternate_claims_even_with_same_raw_and_valid_day | 同文件改为另一个有效日界，改 revision、parser、schema、来源、locator、文件、事实或投影摘要，以及重复字段、附加 receipt/mapping 和裸摘要 |
| accepts_terminal_multi_metric_without_writes_or_new_ticket | 固定 FIT 变体在结束毫秒同时记录 HR、Cadence、Power。保留缺失心率和零功率，重复查询没有新增票据或 SQLite 写 |
| same_file_other_member_and_aba_need_fresh_native_authority | 同文件换成员、跨成员声明和 A/B/A 旧票均拒绝，原成员重新预览后可只读核对 |
| expired_ticket_and_late_native_revocation_deny_delivery | 期限到达及读完后另一线程触发 AccessBarrier 都拒绝，解锁后核对历史及布局 |

## Linux 复验命令与环境

Rust 1.101.0。沿用 docs/sport/check_native.py 的 Linux 辅助库方式，在 /tmp/sdlib 复用 B5 的 Cargo.lock，清单指向本工作树 lib.rs，仅去除 Tauri 依赖并将 OCR 下载特性改为动态加载。核对四个 OCR 资源原有 SHA-256，无 OCR 执行。未改仓库清单或锁。下列命令在仓库根执行。RUNNER 是 GREEN 的 Cargo 输出中 Running unittests 所指可执行文件的独立副本。

```bash
export SPORT_FIXTURES=/tmp/a1/fixtures
python3 -B fixtures/sport-contract/v1/encode.py "$SPORT_FIXTURES" >/tmp/a1/fixtures.sha256
cmp /tmp/a1/fixtures.sha256 fixtures/sport-contract/v1/fixtures.sha256
(cd docs/sport/t03b_b1_contract && python3 -B -m unittest -v)
(cd docs/sport/t03b_b2_contract && python3 -B -m unittest -v)
cargo test --offline --locked --manifest-path /tmp/sdlib/Cargo.toml --lib --features sport-workbench-candidate t04_a1 -- --test-threads=1
cargo test --offline --locked --manifest-path /tmp/sdlib/Cargo.toml --lib --no-default-features -- --list
cargo test --offline --locked --manifest-path /tmp/sdlib/Cargo.toml --lib --no-default-features -- --test-threads=1 activity:: sport_tests::
/tmp/a1/native --list
/tmp/a1/native --test-threads=2 accounts::accounts_sport::tests:: sport_tests:: activity:: r3_delivery::tests:: accounts::family_backup_tests:: w12_optional_bundle_exact_layout_and_old_versions w12_s3b2_live_profile_cannot_open_archive_only_scope_header
rustfmt --edition 2021 --check p1/core/src/sport/t04_a1_native_readproof_tests.rs
git diff --check
```

| 检查 | 退出码 | 结果 |
|---|---:|---|
| encode.py、cmp | 0、0 | 18 个合成文件清单一致 |
| B1 / B2 unittest | 0、0 | 6/6、7/7，独立模型 |
| t04_a1 初版 / 完成版 | 101、0 | 0/1 → 7/7，完成版 14.33 秒 |
| 默认 OFF 列名、断言、定向执行 | 0、0、0 | 681 项注册，无 accounts_sport、T04-A1、B3/B4/B5，保留 2 项旧 sport_tests。运行 activity 3 和旧 sport_tests 2，5/5，10.84 秒 |
| 候选列名 | 0 | 728 项注册 |
| 固定候选联合回归及前后摘要核对 | 0、0 | 85/85，0 失败、0 忽略，171.55 秒。Accounts 31（含 B3 两项、A1 七项）、sport_tests 14（含 B4 四项）、activity 4、R3 11（含 B5 三项）、家庭备份 23、W12 2。定向测试不再累加 |
| rustfmt、git diff --check | 0、0 | 新模块格式及差异检查通过 |

## 复核摘要

| 输入或产物 | SHA-256 |
|---|---|
| 辅助 Cargo.lock | `a305ea87862ba9c5f020d4fd779117479043164a38550c1557b9c3a20ae1049b` |
| 合成文件清单 | `6167e9859809e3afc638b24ace1c6c7ee0128c66133d05b1bfe228c94a2415b6` |
| base.fit | `d765fbe9791a29c21ced24c861cac18f7c958f9c4d7b726b31128beab1437753` |
| RED 模块 | `cee34b46138ca1d5642fc28dc636d8ac3313a69bcae9a0cec044a57a871c8268` |
| GREEN 模块 | `21264cd06f8ad2420b35448787ba63cce6512df7e2f6b3045b2e777730020281` |
| 默认 Linux 测试程序 | `34e563fb61718e66f209295330fc7544352886a132532c75cac0122424a6024d` |
| 默认注册清单 | `d72d408e8c780be9b0067b6e4a01acbb2a7a1d1c9d2e4bb54b87b1e9d5958c40` |
| 固定候选 Linux 测试程序 | `4af8e4f6b6971d7d5c5029ebf37cac6cd6b479b5e29f791ec9a32d136ed28b0b` |
| 候选注册清单 | `4050041cedc51f2e6b9d45bde457dd252a09518a929f4a3774e6b11466d26cc8` |

联合运行原始输出 SHA-256 为 `03f96a652d4450367d1ba5609b323bd9c83ba0478e41a53c3ce1f24a19a54437`。错口令和损坏文件负控中的 SQLCipher 错误已保留。

<details>
<summary>Linux 固定构件联合运行原始输出</summary>

```text

running 85 tests
test accounts::accounts_sport::tests::t02_b_comparison_raw_corruption_denies_and_drops_only_bad_ticket ... ok
test accounts::accounts_sport::tests::t02_b_comparison_ticket_expiry_before_delivery_denies_and_cleans ... ok
test accounts::accounts_sport::tests::t02_b_legacy_active_fold_and_half_open_projected_overlap ... ok
test accounts::accounts_sport::tests::t02_b_projection_cross_midnight_uses_existing_minute_rounding ... ok
test accounts::accounts_sport::tests::t02_b_explicit_offset_is_bound_to_actual_local_date_and_raw_fact ... ok
test accounts::accounts_sport::tests::t02_c_precise_nonoverlap_can_collide_in_legacy_minute_projection ... ok
test accounts::accounts_sport::tests::t02_c_review_final_actual_barrier_retires_owner ... ok
test accounts::accounts_sport::tests::t02_b_staging_duplicate_conflict_and_different_bytes_are_not_commit_proof ... ok
test accounts::accounts_sport::tests::t02_c_second_native_connection_changes_history_after_review ... ok
test accounts::accounts_sport::tests::t02_c_tcx_import_attach_select_undo_updates_readonly_review ... ok
test accounts::accounts_sport::tests::t02_c_same_file_review_remains_local_to_member_and_account ... ok
test accounts::accounts_sport::tests::t02_final_delivery_fence_checks_exact_deadline_and_real_guard ... ok
test accounts::accounts_sport::tests::t02_existing_activity_revision_invalidates_readonly_ticket ... ok
test accounts::accounts_sport::tests::t02_native_owner_read_only_preview_and_cancel ... ok
test accounts::accounts_sport::tests::t02_real_os_barrier_after_decode_denies_preview ... ok
test accounts::accounts_sport::tests::t02_tamper_ttl_bounds_and_cancel_are_fail_closed ... ok
test accounts::accounts_sport::tests::t02_member_switch_aba_and_lock_retire_tickets ... ok
test accounts::accounts_sport::tests::t02_two_accounts_same_file_have_distinct_native_scope ... ok
test accounts::accounts_sport::tests::t03_a_real_guard_revoked_during_ref_proof_denies_and_rolls_back ... ok
test accounts::accounts_sport::tests::t03_a_real_legacy_transaction_rejects_sportref_and_rolls_back_reopen ... ok
test accounts::accounts_sport::tests::t03_a_strict_staged_ref_shape_and_no_tcx_or_missing_claim ... ok
test accounts::accounts_sport::tests::t03_a_staged_ref_wrong_scope_tamper_or_expired_is_denied ... ok
test accounts::accounts_sport::tests::t03_b3_tcx_history_readproof_after_attach_select_and_undo ... ok
test accounts::accounts_sport::tests::t03_b3_undone_standalone_retains_history_and_member_scope ... ok
test accounts::accounts_sport::tests::t04_a1::accepts_terminal_multi_metric_without_writes_or_new_ticket ... ok
test accounts::accounts_sport::tests::t04_a1::expired_ticket_and_late_native_revocation_deny_delivery ... ok
test accounts::accounts_sport::tests::t04_a1::missing_final_chunk_is_not_a_complete_source ... ok
test accounts::accounts_sport::tests::t04_a1::rehashed_payload_cannot_change_native_facts ... ok
test accounts::accounts_sport::tests::t04_a1::rejects_alternate_claims_even_with_same_raw_and_valid_day ... ok
test accounts::accounts_sport::tests::t04_a1::rejects_missing_extra_duplicate_reordered_and_foreign_parts ... ok
test accounts::accounts_sport::tests::t04_a1::same_file_other_member_and_aba_need_fresh_native_authority ... ok
test accounts::family_backup_tests::d1_next_registration_cleans_only_owned_interrupted_files ... ok
test accounts::family_backup_tests::body_links_are_member_scoped_and_replayed ... ok
2026-12-30 10:38:52.061: ERROR CORE sqlcipher_page_cipher: hmac check failed for pgno=1
2026-12-30 10:38:52.061: ERROR CORE sqlite3Codec: error decrypting page 1 data: 1
2026-12-30 10:38:52.061: ERROR CORE sqlcipher_codec_ctx_set_error 1
2026-12-30 10:38:52.928: ERROR CORE sqlcipher_page_cipher: hmac check failed for pgno=1
2026-12-30 10:38:52.928: ERROR CORE sqlite3Codec: error decrypting page 1 data: 1
2026-12-30 10:38:52.928: ERROR CORE sqlcipher_codec_ctx_set_error 1
test accounts::family_backup_tests::d1_password_rotation_preserves_member_and_independent_backup ... ok
test accounts::family_backup_tests::d1_registration_worker ... ok
test accounts::family_backup_tests::d1_registration_fails_closed_at_each_boundary ... ok
test accounts::family_backup_tests::family_explicit_cross_account_file_and_shared_lot_new_identity ... ok
2026-12-30 10:39:07.833: ERROR CORE sqlcipher_page_cipher: hmac check failed for pgno=1
2026-12-30 10:39:07.833: ERROR CORE sqlite3Codec: error decrypting page 1 data: 1
2026-12-30 10:39:07.833: ERROR CORE sqlcipher_codec_ctx_set_error 1
2026-12-30 10:39:08.926: ERROR CORE sqlcipher_page_cipher: hmac check failed for pgno=1
2026-12-30 10:39:08.926: ERROR CORE sqlite3Codec: error decrypting page 1 data: 1
2026-12-30 10:39:08.926: ERROR CORE sqlcipher_codec_ctx_set_error 1
test accounts::family_backup_tests::family_input_bounded_exact_and_strict_inner_password ... ok
test accounts::family_backup_tests::family_menu_only_explicit_scope_and_new_locked_target ... ok
test accounts::family_backup_tests::family_restore_worker ... ok
test accounts::family_backup_tests::family_snapshot_excludes_active_selected_member_without_partial_output ... ok
test accounts::family_backup_tests::ia4_backup_preserves_empty_known_extension_but_refuses_unknown_table ... ok
test accounts::family_backup_tests::ia4_member_restore_rejects_unknown_layout_without_publishing ... ok
test accounts::family_backup_tests::family_restore_round2_ready_gate_rejects_incomplete_targets ... ok
test accounts::family_backup_tests::ia4_new_manifest_does_not_claim_a_strangers_profile_shaped_file ... ok
test accounts::family_backup_tests::ia4_missing_member_remains_visible_and_requires_partial_backup_consent ... ok
test accounts::family_backup_tests::ia4_restore_cleanup_keeps_unrecognized_files_and_reports_conflict ... ok
test accounts::family_backup_tests::ia4_staging_root_reports_unowned_entries_and_preserves_them ... ok
test accounts::family_backup_tests::meal_snapshot_midnight_scope_and_restore ... ok
test accounts::family_backup_tests::interrupted_family_restore_preserves_source_and_never_publishes_partial_account ... ok
test accounts::family_backup_tests::member_backup_round2_linked_root_is_not_a_member_backup_directory ... ok
test accounts::family_backup_tests::member_backup_round2_nonregular_leaf_does_not_open ... ok
test accounts::family_backup_tests::oral_member_scope_and_restored_lot_isolation ... ok
test activity::tcx::tests::import_switch_restore_undo_and_conflicts ... ok
test activity::tcx::tests::source_precision_and_bounds ... ok
test activity::tests::activity_cross_midnight_overlap_lock_and_backup ... ok
test activity::transaction_tests::t01_actual_member_owns_rollback_and_commit ... ok
test p4_weather_history::tests::w12_optional_bundle_exact_layout_and_old_versions ... ok
test p4_weather_history::tests::w12_s3b2_live_profile_cannot_open_archive_only_scope_header ... ok
test r3_delivery::tests::b5_wire_tests::cancelled_review_unknown_receipt_and_old_generation_do_not_confirm ... ok
test r3_delivery::tests::b5_wire_tests::existing_kinds_preserve_r3_receipts_and_reject_sport_or_future_version ... ok
test accounts::family_backup_tests::workspace_preferences_are_member_scoped_versioned_and_replayed ... ok
test r3_delivery::tests::linked_device_inbox_no_implicit_write_and_durable_one_shot ... ok
test r3_delivery::tests::m3_confirmation_fences_and_atomic_revision_conflict ... ok
test r3_delivery::tests::one_commit_rejects_other_pending_once_batches ... ok
test r3_delivery::tests::retry_rejected_receipts_do_not_block_active_inbox_or_revive_batches ... ok
test r3_delivery::tests::b5_wire_tests::restored_historical_receipt_preserves_fact_but_does_not_authorize_new_owner ... ok
test r3_delivery::tests::scope_interval_metric_member_and_retry_limits_are_native ... ok
test r3_delivery::tests::rollback_and_downgrade_gate_source_separation_and_clean_restore ... ok
test r3_delivery::tests::utc_daily_steps_covers_complete_last_date_but_nothing_beyond ... ok
test sport_tests::b4_layout_tests::t03_b4_incomplete_layout_and_unknown_marker_are_refused_without_fixture_writes ... ok
test sport_tests::b4_layout_tests::t03_b4_marker_inventory_is_exact_and_nonoverlapping ... ok
test r3_delivery::tests::window_receipt_budget_never_evicts_an_accepted_batch ... ok
test sport_tests::b4_layout_tests::t03_b4_w12_live_layout_and_archive_scope_are_not_interchangeable ... ok
test sport_tests::b4_layout_tests::t03_b4_unmarked_sport_layout_is_a_known_live_open_gap_not_copy_permission ... ok
test sport_tests::real_boundary_tests::rb01_member_authority_rejects_menu_and_unissued_tokens ... ok
test sport_tests::real_boundary_tests::rb03_native_os_barrier_and_resume_deny_stale_member_authority ... ok
test sport_tests::real_boundary_tests::rb04_same_member_two_native_connections_serialize_revision_and_overlap ... ok
test sport_tests::real_boundary_tests::rb05_existing_tcx_manual_replay_attach_select_undo_and_export ... ok
test sport_tests::real_boundary_tests::rb02_real_member_and_account_switch_never_revives_old_authority ... ok
test sport_tests::real_boundary_tests::rb06_old_activity_replay_rejects_unregistered_sport_event_without_schema_writes ... ok
test sport_tests::real_boundary_tests::rb08_real_member_lease_blocks_archive_then_epoch_change_retires_authority ... ok
test sport_tests::sport_legacy_migrations_and_incomplete_markers ... ok
test sport_tests::sport_unrecognized_encrypted_layout_refuses_open_without_writes ... ok
test sport_tests::real_boundary_tests::rb07_existing_member_backup_restores_activity_events_and_keeps_other_member_unchanged ... ok

test result: ok. 85 passed; 0 failed; 0 ignored; 0 measured; 643 filtered out; finished in 171.55s

```

</details>

## 停止条件

未执行全仓测试、Windows 原生、旧发行 EXE、Android 或真实设备。保留原编译警告及 SQLCipher 错口令等负控日志。尚无持久 SportRef、正式 schema/codec、归档采纳或运动同步证明，既有 B4 差异未修复。未修改生产 DDL、marker、迁移、IPC、grant、移动端或网络逻辑。双端仍各用独立程序和数据库，仅保留未来合同边界。A2 需复核后另行安排。
