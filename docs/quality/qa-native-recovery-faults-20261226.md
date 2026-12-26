# Q-D · Windows 独立 Rust 原生恢复故障及在途授权补验

2026-12-26 · 本文只登记 **候选 8631682efe9623442afd5d3ea30caf8a1f5eac1a**（产品源仍为 76e60071b0e09e3821b847f82ad36aafb61d9826）的新增本机工程证据。前次真实 WebView2 合成 [普通成员/恢复与默认 smoke](qa-native-scope-recovery-20261226.md) 独立保留；原 `33000ba` 证据基线、48/144 拟定分母及最终评分 null 不变。不将历史绿灯、编译通过或单一测试数扩大为整个 Q1–Q8 验收通过。

## 1. 新编译与真实性

- 独立 Windows x64 工作树、全新独立 Cargo target。只读复用本机 Rust stable 1.100.1、MSVC 14.51.36231、Windows SDK 10.0.26100.0、Perl、锁定 crate 缓存及已有 ONNX Runtime 静态库/三个 OCR 模型和字典，未下载依赖、未使用共享编译 target、未修改生产权限、未覆盖日用安装或接触真实健康档案。
- 启动时 D 盘可用约 184.41 GiB，最后约 181.63 GiB；Cargo registry 锁定离线解析 `metadata --locked --offline --no-deps`、`tree --locked --offline -e features -i ort-sys --target x86_64-pc-windows-msvc` 均 exit0。本次独立 target 的 vendored OpenSSL/SQLCipher 真实冷编，不复用旧测试可执行程序或改成非加密 DB。
- 构建命令（路径占位按本机真实独立 target 与既有工具缓存配置）：

```powershell
$env:CARGO_TARGET_DIR='<独立新 target: qa-native-recovery-target-20261226>'
$env:CARGO_HOME='<既有本机 cargo cache>'
$env:ORT_CACHE_DIR='<既有本机 Pyke ORT cache>'
$env:CARGO_BUILD_JOBS='8'
$env:TEMP='<独立 target>/temp'
$env:TMP=$env:TEMP
cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib --no-run
```

- 2026-12-26 14:02:38 北京时间实际启动；exit0、589.7 s（Cargo 9m49s），26 个编译 warnings、无编译错误。ORT build-script stdout 实际链接缓存中锁定分发 hash `f99aaef23f12986abb05924c944d8433521263ad756b462df762a5a982c98405` 的 static onnxruntime，含 shell32/dxguid/DXCORE/DXGI/D3D12/DirectML；没有把 `cargo check` 当作可执行测试构建。
- 新生成 test EXE `debug/build/healthdesk/df2cee4d85f8005a/out/healthdesk-df2cee4d85f8005a.exe` 及依赖 SHA256：

| 产物 | SHA256 |
|---|---|
| 新 lib test EXE | `E2AB63E0DE378B12DDFD484845744B8C18FC0EC80F10586ACF8FBAF218089CC4` |
| 静态 ONNX Runtime cache lib | `62264C006C6071C95D0A2A08E50082015F8DA1DFA2DE08A8909086C6F76D0A47` |
| 独立 target DirectML.dll | `9C9E6D822561C6C41B90E6994B3E8857CF1D66DBFB1E0C4C799C7C89B4E92DA1` |

该 EXE 是 Rust test harness，不是可签名 Release、不证明显式 `safety-card-candidate` 或其他运行时 feature 开启。没有复用原默认 GUI EXE 冒充本次测试。

## 2. 实际执行与逐项范围

在 `p1/core` 下，以独立目标内的 temp 作为唯一合成目录，PATH 指向该 target 的 DirectML，清除测试 worker 外部变量，以 `<test exe> --list` 读取 614 个当前 lib test 名称并逐一核对下列 21 个存在，随后运行：

```powershell
& $exe --exact --test-threads=4 @names
```

**实际原始输出**：`test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 593 filtered out; finished in 22.67s`，进程 exit0。以下每条都在实际输出中显示 `... ok`。原始日志中的 SQLCipher HMAC/decrypt 拒绝来自合成负例测试，保留而非删去；总计 593 个其它 lib tests 本轮未执行，不称全量 614 通过。

| 测试 | 证据边界 |
|---|---|
| `accounts::family_backup_tests::family_input_bounded_exact_and_strict_inner_password` | 真实 SQLCipher 外/内包：缺 chunk、错误内钥、额外表、未来版本、篡改 payload 拒绝；正确源包原字节不变、不发布坏账号。Windows 不运行该测试 UNIX symlink 条件分支。 |
| `accounts::family_backup_tests::family_menu_only_explicit_scope_and_new_locked_target` | 只备明确选人及归档状态、拒重复选人/错范围/口令，测试现场 `max_page_count=1` 导致 SQLite 实际 `ErrorCode::DiskFull` 后返回 `storage.failed`，再正确恢复新身份、私密独立凭据、提醒默认关闭。不是填满物理卷。|
| `accounts::family_backup_tests::family_restore_round2_ready_gate_rejects_incomplete_targets` | 真实恢复 staging 的 ready gate 拒缺件/不完整目标，不冒充完整家庭容量实测。 |
| `accounts::family_backup_tests::interrupted_family_restore_preserves_source_and_never_publishes_partial_account` | 确切三阶段 `member-staged`、`ready`、`published` 子进程退出码87；发布前目标不可登录，发布后完整新身份、源包原字节不变，回收己方 staging。 |
| `accounts::lifecycle_tests::either_clock_locks_whole_member_and_forgets_old_authority` | 原生单调时钟测试回拨触发两种超时、旧票无效、再次授权；未等待实际15分钟或系统睡眠。 |
| `accounts::lifecycle_tests::private_write_after_durable_commit_suppresses_result_and_replays_once` | 私密真实持久事务完成后的确定性回调拒迟到交付，同操作重试不重复写历史。 |
| `accounts::lifecycle_tests::native_revocation_during_work_rejects_old_results_and_private_tickets` | 私密写的确定性 guard 调用 `AccessBarrier.invalidate()`，原生错误、旧授权拒绝、重入原 book 无半写入；不是实际 OS 事件。 |
| `accounts::network::tests::asynchronous_os_barrier_checks_before_commit_and_before_return` | 真实账号 SQLCipher 事务 commit 前 guard 拒并回滚、正常读取完成前失效拒迟到返回；不联网。 |
| `export::lifecycle_tests::interrupted_export_removes_unpublished_plaintext_and_consumes_permit` | 实际 staged `output.partial` 明文存在的正控，交付检查中止、目录为空且旧许可耗尽。 |
| `p4_analysis_runtime::tests::a21_member_restore_does_not_inherit_analysis_export` | A21 成员恢复：本机回环合成模型接收实际 API 数据，保存确定分析，源许可仍未过期；旧许可不得导出新成员数据，历史/原始 PDF、原包字节核对，源/目标均无意外明文。 |
| `p4_analysis_runtime::tests::a21_family_restore_does_not_inherit_analysis_export` | 同样的 A21 真原生家庭备份/恢复新账号、新成员负控和回环合成服务；非真实模型厂商。 |
| `p4_weather::history::tests::w12_authorization_linearization_three_barriers` | W12 synthetic owner 的确定性三边界授权结果和提交状态；默认 cfg(test) fixture、无真实气象来源。 |
| `p4_weather::history::tests::w12_confirm_three_barriers_reopen_committed_only` | W12 实际确认路径三边界注入、重新打开 SQLCipher 验证仅合法已提交者保留，旧许可拒绝。 |
| `reports::lifecycle_tests::lifecycle_invalidation_before_report_commit_rolls_back` | 真实 PDF 报告事务中 guard 失效，重入后报告元数据仍为原报告，未提交篡改名称。 |
| `tests::damaged_pending_member_cannot_block_original_or_publish` | registered 阶段后篡改合法 SQLite 的私密密文；结构仍可校验但私密内容认证失败，禁止发布；截断后原成员仍可读，正确还原才可发布。 |
| `tests::portable_restore_and_private_exports_are_isolated` | 合成便携包复制到不同家庭、原家庭移除后独立凭据逐原件字节/链接/私密记录核对，缺包/错口令/截断/未来 schema 拒绝，正常导出不包含私密哨兵。 |
| `tests::publication_never_replaces_and_live_jobs_survive_reopen` | 原生 staging 不允许覆盖同名已有文件，回收己方遗留暂存、不删除不认识的文件。 |
| `tests::recovery_after_process_exit_at_three_boundaries` | 确切单成员 `writing`、`verified`、`registered` 子进程退出码86；源成员/原备份逐字节未改变，错口令不触发恢复、恢复私密原件字节/历史/链接、提醒默认关闭。 |
| `tests::restore_new_profile_and_reject_damage` | 真实新 profile 恢复和损坏包拒绝。 |
| `tests::w12_bound_backup_interruption_never_publishes_unbound_file` | `backup-bound` 子进程退出86；旧包原字节、审计次数、未发布暂存的恢复和后续合法新备份。 |
| `tests::w12_registered_stage_recovery_verifies_intent_and_digest` | W12 restored-stage SQLCipher 真故障注入，三边界后去掉应有四表，拒绝不完整档案；原注册阶段副本修复后按意图及摘要恢复、enabled=false。 |

## 3. 夹具边界与后续

- 单成员和家庭中断测试走实际独立子进程，在 `#[cfg(test)]` 精确阶段通过 `std::process::exit(86/87)` 直接停止，未运行 Rust Drop；验证 Windows 实际文件/SQLCipher/进程锁收尾，**不是**随机关杀、断电或物理盘故障。
- 盘满是原生 SQLite 页数约束产生的真实 DiskFull 错误，不是任意返回错误码；不耗光宿主盘，不将其升级成实际 Windows OS I/O 空间耗尽测试。
- 原生在途撤权用被测真实数据库/持久化/文件与注入的确定性 barrier 和回调、重开检查分辨 commit 之前拒绝和 commit 后只抑制过期结果；不宣称实现任意物理时序的原子回滚、真实 Win+L、休眠/Shell 已通过。
- 本次对 Q2-06、Q5-05.c、Q6-01、Q6-06、Q8-04.a/b 及 P5 账本 01(A21)、部分 W12 恢复/授权关口增加当前候选 Windows 真实原生证据，不修改原 48 高层/144 子项评分基线，不把 21 条 Rust 窄测试转换为 21 条产品高层验收通过。H40/H41/H42/H43、物理/授权仍以各自证据为准。
- 未运行完整当前 Rust 614 项与 binary harness、未新编 `safety-card-candidate`/其它显式 feature 运行时、未实际 OS锁/休眠/通知/VM清洁断网安装、多屏全DPI、真手机/云厂商/正式授权/签名/发行依赖来源证明、真实物理盘耗尽或突然断电；仍单列。不启动完整远端 CI，本次只追加文档，后续由主线整合一次性验收。
- 精确构建、列表、测试完整日志保留在本机独立 target 的 `native-recovery-build.log`、`native-recovery-tests-list.log`、`native-recovery-targeted.log`。三份原始文件 SHA256 按上述顺序为 `CB3CDAE8A2B660CFA0291CD1D270BEBFF8561EA8846D3C2B1C7D28EA1AF4F282`、`AA99332735A51C85A7BE4EDE3A3A3677A0EFA005EA844F8C8BD64BD3F7DFB645`、`7DEF5ADE3459A6444047937682D0E373D913508CE34DD346448027B1EE9CFF78`。不提交可执行程序、缓存、日志、合成数据库或任何用户资料。
