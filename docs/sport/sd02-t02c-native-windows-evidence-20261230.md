# SD02 T02-C Windows 原生只读承接回归（2026-12-30）

**独立测试候选通过：新增5/5、联合39/39、默认旧域5/5、默认候选注册0。** 这是对已有 T02-A/B test-only 实现的更深原生验证，不是 T03/T04、持久去重、业务接口、正式发布或实际设备接入完成。

## 冻结与变更边界

直接父 `35e41b6a4286dc5e9b40ae1ed76c886824125742`（tree `e9d63dd4416c6e15838b11ba570b502121e01b1a`）；参见[原T02-B Windows证据](sd02-t02b-native-windows-evidence-20261230.md)。继续原独立C盘纯文件根、Windows固定Rust1.100.1/Cargo1.100.1 x86_64-pc-windows-msvc、MSVC14.51.36231、SDK10.0.26100.0、原557/557锁定crate及四固定OCR/ORT资源、原18生成fixture白名单、独立cache/target/temp与合成Windows Accounts/Vault SQLCipher。补齐父证据文档后重新逐Git blob验证1131 tracked并重算父根树，未复制 .git 或使用真实工作树。单一2jobs，CLI --locked --offline；C最后91.48GiB，D103.41GiB（本轮仅C写入，D工具/依赖只读）。

实际定向/联合之后重新逐文件hash：只有 `p1/core/src/accounts_sport_tests.rs` 从父 `2e30531a7b2454ee37c2583af877f947e41db3ea` 变为 `c01e2a90751d2a6a1f3ae71b3d6517f2346c93a3`（30,574B）；原A7+B6前20,224B逐字不变并精确重算到父blob。原 `accounts_sport.rs` 业务实现仍为 `c6dd79c3ac693398708c1da3af421a3b23206de8`，无新增实现/接口/Schema/Marker/同步/生产授权。以下均为 test+sport-workbench-candidate 围栏内原生只读审查；测试内故意用旧 manual/TCX API 创建/修订**合成**现有活动以检验读边界，不写真实健康数据或新增运动存储。

## 新增5组

1. `t02_c_tcx_import_attach_select_undo_updates_readonly_review`：实际原生 legacy TCX 独立import/undo，手录创建、真实TCX attach（未选主原保持）、select切换为不重叠主源、undo回到原手录。每次history变化旧票明确拒绝；fresh preview依同一validated fold重新计算，原源SHA/身份与非运动历史保留，所有新review前后stamp不变。
2. `t02_c_second_native_connection_changes_history_after_review`：同一合成成员两份独立真实 Accounts/Vault连接，A已经完成比较、B在test-only交付前hook中通过原有manual API写一次真实合成活动；A拒 stale history/清理旧暂存，两连接看到同一真实唯一保存记录，旧数据库版本/结构和A连接total_changes不变，新合法预览重算冲突；没有伪造guard/回执。
3. `t02_c_review_final_actual_barrier_retires_owner`：真实 AccessBarrier 跨线程 invalidate 发生在review计算后、交付之前，结果session.locked，旧token/票不复活，resume清空暂存，非业务历史不变，原idle未续。无模拟授权或长sleep。
4. `t02_c_same_file_review_remains_local_to_member_and_account`：同member明确暂存精确重复；另member及另一账号同file不继承比较flags/票据，A→B→A旧票失效，新同owner原稳定source id仍一致；PersistedFitReview恒Unknown。
5. `t02_c_precise_nonoverlap_can_collide_in_legacy_minute_projection`：实际native固定偏移投影函数中精确毫秒非重叠而旧分钟投影同一分钟相撞；明确源精确结束日与舍入显示结束日跨午夜不同，Unknown/超过有限七日/非法日期范围拒绝。这组是原生纯投影边界验证，不代表不同真实设备文件已通过详细采集。

原实现满足这些新增断言，首轮真实定向直接GREEN。没有人为更改实现制造RED，不假报RED→GREEN或业务修复；历史T02-A/B的真实RED记录仍属于父冻结。

## 实际Windows证据

各 stream SHA256 与对应实际 exit.json 重新逐文件复核，所有stop_reason=null。最终一条串行验证链输出 `all scoped gates complete`，无新远端CI。

| 门 | 实际结果 | stdout SHA256 | stderr SHA256 |
|---|---|---|---|
| C新增定向（原实现直接GREEN） | 5/5，0 fail/ignore，703 filtered，6.18s；编译24.56s/总50.17s，exit0 | `69f355e7c877f28323691d8f8d704cc637e47a0b8f10a1e4814e2b1cdb995bb9` | `938c3f60e121f6acd689bfcccbf702200445f208364cf4c8dab9b59e05b24352` |
| 联合真实native | 39/39，含新5+A7+B6+原T01/RB/旧域，不重复累计；0 fail/ignore，669 filtered，27.97s，总30.07s，exit0 | `9718e23be078ae7819f87f115a209d1419b52c0cf8afad462d1c974de3a223e8` | `edfa2c3615593a00ad9a1c02b983c6102cece06363cd442174ca113b9f578bcc` |
| 默认清单 | 681 tests，T01/RB/T02（A/B/C）注册0，exit0 | `88b6e779c654fe93e7e162584d4fd76906994eb237e22e5e49394a279937b549` | `f108567108e1332530b23f5087e198edfa413d961440b8ffe3741baa84174509` |
| 默认旧域 | 5/5，0 fail/ignore，676 filtered，1.89s，exit0 | `a4609507871bf4537459798434b7d35950041c1f6471a9087c3ea40726d0c261` | `387e60c9bf35ad776058146d85201da1ff7ab4a5723c7cf3de959c6a37c4db14` |

marker6404原始值检查、schema4/4（0.017s）均实际exit0，日志SHA256分别 `42f1707a3737be33e8d6dbb3a21a6578c56fdca4e1bcb3d03745b1266eca5904` / `c18c01fac4b0755f46af0f47f3f909f2ef9a6fae57f67897c1946afc84cce4e2`。明确冻结同目录inventory路径，保持原测试源、断言和解释器隔离，无外部模块。

实际Windows AMD64 PE：
- 候选 **108,996,608B**，SHA256 `7dbd9a4f1257811fdf42b6255a391128c89f89aecf4263ac830efa31cfd5f319`。
- 默认 **108,430,336B**，SHA256 `b5512af09ef55f37955bf72cff63f2201b323088d2b42157ab2f96864c1a66a9`，与35e一致。

命令（MANIFEST为原产品Cargo.toml，独立cache/target/temp，固定合成fixture）：

```sh
cargo test --manifest-path MANIFEST --locked --offline --lib --features sport-workbench-candidate accounts::accounts_sport::tests::t02_c_ -- --test-threads=1
cargo test --manifest-path MANIFEST --locked --offline --lib --features sport-workbench-candidate -- --test-threads=2 activity:: sport_tests:: accounts::accounts_sport::tests::t02_ tests::account_and_member_boundaries tests::ia1_archive_is_not_deletion_and_old_sessions_cannot_resume tests::ia1_account_identity_and_concurrent_member_edits accounts::network::tests::captured_member_lease_is_frozen_and_never_refreshes_either_idle_clock accounts::network::tests::real_menu_renewal_member_switch_and_login_retire_every_prior_lease accounts::family_backup_tests::ia4_member_restore_rejects_unknown_layout_without_publishing accounts::family_backup_tests::family_snapshot_excludes_active_selected_member_without_partial_output
cargo test --manifest-path MANIFEST --locked --offline --lib -- --list
cargo test --manifest-path MANIFEST --locked --offline --lib -- --test-threads=2 activity:: sport_tests::
python -I -B -X utf8 -c "import runpy,sys;sys.path.insert(0,FROZEN_DOCS_SPORT);runpy.run_path(FROZEN_MARKER_TEST,run_name='__main__')"
python -I -B -X utf8 docs/sport/schema_test.py
```

## T02完成边界/下一门

此项完成本轮原生只读历史、比较和owner行为覆盖；不宣称全量T02产品已完成。固定合成单场FIT支持、明确UTC/固定offset，未知/旅行中途偏移变化/实物复杂FIT/实际picker仍须另验。PersistedFitReview仍唯一Unknown，实时暂存exact重复不表示持久已导入或可提交。正式持久来源身份/恢复mapping和版本冲突仍不得跳过T03/T04。

原运动工作台独立候选 b89ca718ef402336227b33be1c9867e529aa1e1b（tree 3dd1e176a6d9f4557b566f7094b19b3738fb7f50）与本链 accounts/lib/activity/tcx/FIT/sport_tests/family_backup 均有差异，b89的 synthetic marker/限定家庭W12恢复 Linux90及容量门不得作为本树持久写/旧EXE/正式+3200批准。H9 d57d5cc 仅Linux手录体重接收1/1和原R3含复跑9/9，Windows0/1，旧R3只接weight/sleep_session/daily_steps，不支持sport。统一契约/真实授权、原生来源/事实与版本、备份范围及新owner映射、旧回执exact reconciliation，必须以未来同一冻结整合树复验，不能合并历史测试数。

下一步 T03 受控真实 typed SportRef proof，仅旧Vault事务rollback或独立声明性合成scratch；旧事件严格序列化/拒未知sport动作、缺少事实ref/错member/source/revision/hash、TCX和sport互斥仍需原生负控。T04持久化及原子事件/事实/索引/回执、精确持久去重、旧布局拒写、家庭恢复/W12和真实双端授权与同步，须另外设计评审/批准，不在本候选实现。未执行全量库/Windows实际程序UI、真实厂商/手机/跨端、安装日用、远端CI或主线合并。
