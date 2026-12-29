# SD02 T03-A · Windows 原生待审引用与旧布局回滚证明（2026-12-30）

**独立 test-only 候选：新增4/4真实RED→GREEN，联合43/43，旧域默认5/5，默认候选注册0。** 这不是持久SportRef、真实运动事件、T03全量、T04原子提交或对外发布。原T02文件首部“No writes”描述T02原只读功能；本T03-A新增的是明确合成测试负控内的**一次非法尝试INSERT及显式ROLLBACK**，不声称测试中零尝试写，绝不提交新型业务事件。

## 冻结和环境

父 `4c495b3e2693718e320ade1621c07df3a38ed4ca`，tree `f2c1a87805bd0c55d0946eaa52c9b28c2d5ff428`，参见[原T02-C证据](sd02-t02c-native-windows-evidence-20261230.md)及[T02-B](sd02-t02b-native-windows-evidence-20261230.md)。在已隔离C测试纯文件根回填精确父证据，逐Git blob核对1132 tracked 并重算父根树，未复制 .git 或开真实用户Vault。

真实Windows x86_64-pc-windows-msvc、固定Rust1.100.1/Cargo1.100.1、MSVC14.51.36231/SDK10.0.26100.0、此前核验557/557锁crate，四固定OCR和固定ORT dist，18冻结fixture、独立clean cache/target/temp，实际原生合成加密 SQLCipher/Vault/Accounts。单一2jobs，CLI --locked --offline，C仍91.47GiB、D103.4GiB（本专项只写C），无实际业务、外部网络、真实设备、远端CI或日用程序启动。

相对4c原树，逐tracked blob核验只有两个test-only源码变化：
- `p1/core/src/accounts_sport.rs` 原 `c6dd79c3ac693398708c1da3af421a3b23206de8` → `8dbb66efdca06c36ed2ff41f21c8559af963d6e8`（27,114B）
- `p1/core/src/accounts_sport_tests.rs` 原 `c01e2a90751d2a6a1f3ae71b3d6517f2346c93a3` → `87aa5acab40a6a1e489473f5bfd976c8ddbabe58`（38,967B）；原A/B/C18组前30,574字节逐byte hash仍精确 `c01e2a90751d2a6a1f3ae71b3d6517f2346c93a3`，追加4组从RED到GREEN同一blob测试，未降断言。

## 最小实现与重要限制

- 仅既有 cfg(all(test, feature=sport-workbench-candidate)) 内新增 private typed `StagedSportRef`，strict serde deny_unknown_fields，绑定固定schema/parser版本、**暂存**source revision 1、FIT/单场稳定locator session/0、真实同owner scope source_id、原始file/fact、独立projection digest。不是持久source revision，不涉及正式SportRef event、restore provenance、idempotent receipt、授权或可提交状态。
- `Accounts::sport_ref_probe[_with_hook]` 使用原实际native MemberAuthority与当前原ticket，先原inspect，重验owner/epoch/token/guard、原held/raw、防篡改、history、原deadline，在当前member原有Vault.db的实际IMMEDIATE内重新解析原字节与事实、核 typed claim exact equality，缺ref、未知schema/版本/错源/错摘要/错member、错误或到期授权拒绝。前后真实guard/revalidate及历史与期限核对，不刷新idle。
- `legacy_tcx_present` 是**test-only proof输入布尔**，为互斥形状负控，不能证明正式持久层会从真实源记录原子核验 TCX 互斥；实际旧ActivityEvent仍 strict deny_unknown_fields，完全不认识新sportRef。正式生产事件引用与来源选择另审。
- `RefProbeMode` 仅 ProofOnly 和 RejectLegacyPayload，无commit变体。唯一直接INSERT在后一种合成负控里从实际旧合法fixture payload添加未知 `sportRef` 字段，先核旧ActivityEvent反序列化拒，再把该**非法**旧layout payload插入真实同IMMEDIATE，实际旧 `activity::list` 必须返回 input.invalid，且count确认一行尝试。所有result分支显式 `tx.rollback()` 后才复验权限/状态；不留下任何新事件/表/版本。SQLite total_changes计已回滚尝试，因此负控实测+1，并证明逐seq原始payload、schema、user_version、已验证history、关库重开后和原合法历史全相同。
- 没有合法SportEvent写入、正式schema/Marker/迁移、生产IPC、产品API、真实文件或接入、设备权限、外部授权、回执或同步输出。T02的PersistedFitReview仍唯一Unknown，不因此提供写入/重试/持久去重证明。

## 新增4项真实原生测试

1. `t03_a_strict_staged_ref_shape_and_no_tcx_or_missing_claim`：strict shape roundtrip；unknown/缺字段拒；缺ref/TCX同时存在负控拒；真实有效同member staged proof可过，仅合成零业务写，持久Unknown。
2. `t03_a_staged_ref_wrong_scope_tamper_or_expired_is_denied`：schema/parser/source版本、locator、source类型、源身份及三个摘要改动都拒；实际双角色同文件source scope不同，不接受跨member claim/ticket；原期限边界拒并清理，真实库stamp不变。
3. `t03_a_real_legacy_transaction_rejects_sportref_and_rolls_back_reopen`：真实既有合法活动；旧Event strict JSON拒额外sportRef/伴旧TCX字段，唯一非法payload插入真实IMMEDIATE，原 `activity::list` 明确拒，回滚并重开复核逐seq、schema、原版本、原history；精确SQLite total_changes +1，非法记录未持久化、旧票不可复活。
4. `t03_a_real_guard_revoked_during_ref_proof_denies_and_rolls_back`：真实 MemberAuthority 与 AccessBarrier 跨线程在proof已进行、rollback前撤权，实际session.locked，原事务回滚，resume旧token/ticket拒、无合成历史变化。不替换真实guard/认证时钟。

## 实跑Windows证据

所有退出包与stdout/stderr日志现已逐SHA重新核对，stop_reason均null。无新远端CI运行。

| 门禁 | 实际结果 | stdout SHA256 | stderr SHA256 |
|---|---|---|---|
| RED | 32项编译错误仅缺StagedSportRef、RefProbeMode、sport_ref_probe(_with_hook)，E0425/E0433/E0599；30.14s，exit101 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` | `cf9a690f1ba275e4c16205700d7f176f76fe0f8d83987e2ffa1c121955eb06e1` |
| GREEN | 新4/4，0 fail/ignore，708 filtered，4.68s，编译28.23s，总50.10s，exit0 | `c7c589e3af65708e8958e435ad48286d84cf2653eae94147325b5aeb929eee48` | `1a8c890aae489052eb555cbad74d60f9a956f864b947d08fbb1a40c7c8ae709f` |
| 联合native | 43/43（含T03-A4+原T02 A/B/C18及T01/RB/旧域，不重复加总），0 fail/ignore，669 filtered，28.48s，总30.07s，exit0 | `5af8fd33f0bc2b02e8dfe4abf81e7fa7d428b31b63cda6fd831fd9e21012885c` | `b2736badad2e243c5043fa7d570c0b1e6f6944cb1d3f30266bdb97314cf51a24` |
| 默认清单 | 681 tests，T02/T03/T01/RB均0注册，exit0 | `88b6e779c654fe93e7e162584d4fd76906994eb237e22e5e49394a279937b549` | `c8ed1f869e0e063105b3e5bf4b28559ba60b4462c96f6bad077ffde141823038` |
| 默认旧域 | 5/5，0 fail/ignore，676 filtered，1.78s，exit0 | `2413a3de2201da69cd69c6362bb9ea825cbd317a72164f49e047d6d1b413b70e` | `824bc41a4b49770b1c1711c4c0f006efd81c0d215085271da89c95b5a1091270` |

原marker6404值检查及isolate schema4/4（0.017s）均exit0，SHA256分别 `42f1707a3737be33e8d6dbb3a21a6578c56fdca4e1bcb3d03745b1266eca5904`、`c18c01fac4b0755f46af0f47f3f909f2ef9a6fae57f67897c1946afc84cce4e2`。依原冻结local inventory模块路径运行，无源码/断言修改。实际串行runner输出 `all scoped gates complete`，无stderr。

实际Windows AMD64 PE：
- 候选 **109,161,472B**，SHA256 `43492eb5f75535c73790804312d6398770c96bc2500d13bdb91c943e0f859a87`。
- 默认 **108,430,336B**，SHA256 `b5512af09ef55f37955bf72cff63f2201b323088d2b42157ab2f96864c1a66a9`，仍与父4c/35e默认一致。

实际命令（MANIFEST为原产品Cargo.toml，独立C cache、target和合成临时根）：

```sh
cargo test --manifest-path MANIFEST --locked --offline --lib --features sport-workbench-candidate accounts::accounts_sport::tests::t03_a_ -- --test-threads=1
cargo test --manifest-path MANIFEST --locked --offline --lib --features sport-workbench-candidate -- --test-threads=2 activity:: sport_tests:: accounts::accounts_sport::tests::t02_ accounts::accounts_sport::tests::t03_a_ tests::account_and_member_boundaries tests::ia1_archive_is_not_deletion_and_old_sessions_cannot_resume tests::ia1_account_identity_and_concurrent_member_edits accounts::network::tests::captured_member_lease_is_frozen_and_never_refreshes_either_idle_clock accounts::network::tests::real_menu_renewal_member_switch_and_login_retire_every_prior_lease accounts::family_backup_tests::ia4_member_restore_rejects_unknown_layout_without_publishing accounts::family_backup_tests::family_snapshot_excludes_active_selected_member_without_partial_output
cargo test --manifest-path MANIFEST --locked --offline --lib -- --list
cargo test --manifest-path MANIFEST --locked --offline --lib -- --test-threads=2 activity:: sport_tests::
python -I -B -X utf8 -c "import runpy,sys;sys.path.insert(0,FROZEN_DOCS_SPORT);runpy.run_path(FROZEN_MARKER_TEST,run_name='__main__')"
python -I -B -X utf8 docs/sport/schema_test.py
```

## 后续门禁

独立review确认 test-only、唯一非法负控INSERT全部显式rollback、原语义/owner/期限/事实未放宽。本次仅证明 native staged proof 与旧布局拒写/rollback行为，不证明实际 immutable fact store refs、正式 SportRef parser/replay、原子来源互斥、持久去重/receipt。T03后续需审定 typed source-ref 与持久事实关系、原 ActivityEvent 严格版本、正式 schema marker/codec 与迁移/旧发行拒写；这些需另作明确批准，未开启T04。b89独立synthetic SD02-B 与H9仅现有weight/sleep/daily_steps契约不得拼接测试数；正式整合前需同一树重新验证混合账户/成员和W12范围、恢复来源映射、备份/旧EXE拒写、真实双端授权/回执/同步。未合main、未启动产品接口、未使用真实数据/手机/VM/日用构件。
