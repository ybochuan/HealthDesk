# SD02 T02-A：native FIT 只读预览/票据最小切片（2026-12-29）

**结论：Linux Core/SQLCipher 合成候选通过；不是 T02 全量完成、Windows 验收、生产开放或发布许可。**

## 基线与隔离

- 独立冻结父提交 `2518352212ec5e0c0941e72a15eb86c5c0161a16`，树 `cb526d248608c03d93ad55d30eef44b28e4f78d3`。不合并运动工作台另一候选 `b89ca718ef402336227b33be1c9867e529aa1e1b`，不重写主线、Android、H8/H9。
- 该冻结上的 Windows T01 既有 19/19 通过是前置证据，不能替代本切片的 Windows 复验。
- 云端独立白名单导出 306 个实际原始 tracked blob，逐一验证 Git SHA1 和大小；304 原样保留，两处既有 Rust 文件仅增加明确的 test+candidate cfg 块，移除这些块后的原始字节 SHA 均与冻结一致。导出源无 Git 元数据、无符号链接。4 个 OCR 依赖按冻结校验清单验证，不随本提交分发。
- Linux 使用固定 Rust/Cargo 1.101.0，依照原 docs/sport/check_native.py 的独立库构建方式保留真实 Accounts/Vault/SQLCipher、动态 OCR；临时 Linux manifest 排除 Tauri 壳，锁中的 287 依赖均逐项匹配原冻结锁，执行时 offline+locked。原产品 manifest/lock、DDL、IPC、网络均未修改。

## 本次切片

仅在 `cfg(all(test, feature = "sport-workbench-candidate"))` 下存在，复用原生 Accounts、MemberAuthority、AccessBarrier、活动历史 replay 和冻结 FIT parser。支持显式 UTC 确认的 FIT 只读预览、同一 owner scope 的稳定数据摘要、内存持有的待处理票据、二次只读校验以及取消。真实成员授权、epoch/token 与原 guard 共同限制；读操作不延续任一原认证闲置计时。raw 临时内存用 Zeroizing 保存：单文件 4 MiB、总 16 MiB、20 张票、单次 4096 点/合计16384点、300秒 TTL，原有授权/TTL 任一失效即拒绝。成员/账户切换、锁、真实并发屏障销毁或使票据失效，重放不恢复旧票。只读读取既有活动，原活动修订改变导致旧票无效。不引入新数据库表、持久化、实际文件/路径访问、接入接口或正式授权。

### 新增七组真实原生合成用例

- t02_native_owner_read_only_preview_and_cancel
- t02_member_switch_aba_and_lock_retire_tickets
- t02_real_os_barrier_after_decode_denies_preview
- t02_tamper_ttl_bounds_and_cancel_are_fail_closed
- t02_existing_activity_revision_invalidates_readonly_ticket
- t02_two_accounts_same_file_have_distinct_native_scope
- t02_final_delivery_fence_checks_exact_deadline_and_real_guard

测试使用独立临时合成 Accounts/Vault，冻结 base.fit SHA256 `d765fbe9791a29c21ced24c861cac18f7c958f9c4d7b726b31128beab1437753`；真实 guard 并发撤销、原生 member lease 和 SQLCipher 场景，不替换为模拟授权。只读断言包含原数据库 user_version/schema/history/total_changes 无变化。

## 实跑证据

固定 `CARGO_BUILD_JOBS=3`、冻结 fixtures、独立 target 与临时 Linux manifest（下称 MANIFEST）：

| 步骤 | 结果 | 日志 SHA256 |
|---|---|---|
| 冻结 T01 单例 native baseline | 1/1 | `6674c867ef1d7678f30fd3d52b3c686a88af070c7bd53a6972fbc90f2dc67ed1` |
| 先写 6 个测试，缺接口编译 RED | exit 101 | `b0571da99af86496f10e9bab38507c6f33667799889e8b6e734758e2970fef24` |
| 最初 6 组 GREEN | 6/6 exit 0 | `6b37eedea50f4375c2eef8d2963029542eb85c745cacc4056fcbda6cfe4db38c` |
| TTL 最终交付 fence 先写确定时点测试 | RED exit 101（3处缺方法 E0599） | `34afebf446f84219caea3599f3ccdadb6cc7a58f6d60aab8b05f1b418c53c424` |
| 最终 T02 | 7/7, 0 fail/ignore, 690 filtered, 16.94s, exit 0 | `065faaedef28057c67e1d46a7da576537d03b2dca2e912dc4c5bab6ca427c728` |
| 候选联合回归（含七组T02，不重复累计） | 28/28, 0 fail/ignore, 669 filtered, 49.62s, exit 0 | `90c1967405065387516e6db715a2fea29ce61e42ba8de0254e180624b77ab853` |
| 默认清单 | 681，总候选T01/RB/T02注册0，exit 0 | `f54be81c036d8c79b0e8683a9f1425aa126efcf5451cdd0450675ae51f62b4eb` |
| 默认旧域 | 5/5，0 fail/ignore，676 filtered，4.69s，exit 0 | `66b92956fb62644f801dd78d973fafd9b2680fa2d080bedc9c2f7a2fd1eec453` |
| 原 marker guard | 6404 raw values，exit 0 | `20d0cdd0629f05da0c22005f282023d700184f6aa8af4f0e5275f47bbe451f83` |
| 原 schema 检查 | 4/4，exit 0 | `119eb158af9c8a17b35e94789e871de6f57880473f2db9e480f799d8e7a49d2d` |

候选 Linux ELF SHA256 `7afdadefc9139d64628bcc67530a9968e20538450ccb0591d8b6270bcefb965e`，默认 ELF SHA256 `0fba369e5f04e72f5bd51e353b5741fc282d5ab0552d4d586705f23a099b199f`。

```sh
cargo test --offline --locked --manifest-path MANIFEST --lib --features sport-workbench-candidate accounts::accounts_sport::tests::t02_ -- --test-threads=1
cargo test --offline --locked --manifest-path MANIFEST --lib --features sport-workbench-candidate -- --test-threads=2 activity:: sport_tests:: accounts::accounts_sport::tests::t02_ tests::account_and_member_boundaries tests::ia1_archive_is_not_deletion_and_old_sessions_cannot_resume tests::ia1_account_identity_and_concurrent_member_edits accounts::network::tests::captured_member_lease_is_frozen_and_never_refreshes_either_idle_clock accounts::network::tests::real_menu_renewal_member_switch_and_login_retire_every_prior_lease accounts::family_backup_tests::ia4_member_restore_rejects_unknown_layout_without_publishing accounts::family_backup_tests::family_snapshot_excludes_active_selected_member_without_partial_output
cargo test --offline --locked --manifest-path MANIFEST --lib -- --list
cargo test --offline --locked --manifest-path MANIFEST --lib -- --test-threads=2 activity:: sport_tests::
python3 -I -B docs/sport/marker_test.py
python3 -I -B docs/sport/schema_test.py
```

## 承接与非完成项

T02仍需显式日期/真正时区与 offset 规范确认（当前仅 UTC，unknown 拒绝）、完整预览/来源/重复冲突语义及正式写入前条件；T03 的成员/来源持久引用、T04 原子提交/拒绝/回执均未实现。候选仍为 test-only，没有生产可达入口，不运行 UI、IPC 或真实设备。后续 Windows 必须对同一新源码冻结用真实原产品 Rust/MSVC、固定 OCR 依赖和合成 Vault 独立复验 7组、联合回归、默认0注册；不借原 T01 EXE。之后才可考虑评审 T02 正式实装，分别对齐 SD02-B 的混合同成员备份/恢复/历史来源及 W12 隔离、H8/H9 的数据契约、来源/revision/授权/回执。备份/恢复和跨树同步必须在未来整合候选再次 native 验证，不能保留未经确认的旧执行凭据或复用票据。未运行全量库、Windows、远端 CI 或真实健康数据测试；没有主线合并、日用安装或发布许可。
