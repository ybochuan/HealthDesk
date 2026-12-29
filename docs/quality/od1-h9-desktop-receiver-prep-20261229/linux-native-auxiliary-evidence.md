# H9 单条手录体重接收：Linux 原生辅助验证记录

日期：2026-12-29。状态：**Linux 原生核心 1/1 通过，R3 原有 8/8 回归通过；正式 Windows 接收验收仍为 0/1，真实双端传输未验。**

## 固定输入与安全边界

- 产品冻结提交 `f50aacf25121cc007ac95fa923b6a50aa2444809`（tree `209d72cc68d00e052e12066f14b8424d84240234`）。
- 原测试准备提交 `29c7bf6666397bd6f2b430a33d1c438602671ae0`，6/6 独立 bundle Git blob 逐一相符；原 preflight 检查 17/17 固定源码 blob、3 个原始 DDL、2 个原始 SELECT。
- 独立纯文件源码快照按 repo tree 白名单逐 blob 审核：272/272（262 从同云机 SHA 相同的源码文件复制，10 从授权连接器按固定 commit 获取）。复制过程拒绝异 SHA 文件；不复制活动 .git/工作树。不改产品源、真实数据、授权、网络、日用程序或 CI。
- 仅按原 preflight 的 `old + b"\\n" + extra` 字节规则追加冻结测试。原 `p1/core/src/r3_delivery/tests.rs` Git blob `2b3b8925c5f3bbd24902f2c233477329017f0878`，追加后精确 blob `59e9b94c09c32a15fdd87f7b43e02707720fef88`、SHA256 `6c333ffbfccf5b1c5687cd09cbb09fd351ba7cd765a68fe3bd9b797f4748f7d9`。事后再次核对，271/272 原源码保持不变，唯一差异即上述测试。四份固定 OCR 资源 SHA256 逐一相符，仅为编译所需数据，不开展 OCR 验收。

## 原生运行边界

云端 Linux x86_64 独立目录、独立 CARGO_HOME/registry/target/fixtures，官方 Rust 1.101.0（4fe83d837 2026-12-22），Cargo 1.101.0（6b5fa4792 2026-12-16），离线锁定依赖，2 jobs。无联网业务操作、真实身份、用户健康记录、手机或 Windows 桌面。测试数据均为既定合成 fixture。

仅为 Linux 原生 lib 测试使用独立临时 Cargo manifest：

1. `[lib]` path 指向原始冻结源码目录的 lib.rs；既有 crate-type=rlib 保持。
2. 移除 Tauri 壳的 tauri、tauri-build 两个依赖（无 Windows host、无 build.rs），不改产品 manifest。
3. rapidocr-core 从 download-binaries 改为 load-dynamic 以避免 Linux 云端外部运行时下载；不运行 OCR。其余 Rust Core 依赖、feature 定义保持。
4. 用同一原产品锁依赖形成对应 Linux 临时 lock，`--locked --offline --no-default-features --lib`。原产品锁和临时锁均独立保留，不能将临时锁替代正式构建。
5. `rusqlite=0.37.0`、`libsqlite3-sys=0.35.0`，原始 `bundled-sqlcipher-vendored-openssl,serialize` 仍开启；构建产物 ELF 中实际有 `sqlcipher_codec_ctx_init`、`sqlcipher_version`、`sqlite3_key`、`sqlite3_key_v2` 原生符号。不使用 Python SQLite 模型冒充 Rust。

命令（变量为独立 cloud 临时路径）：

```sh
export CARGO_HOME="$R/cargo-home" CARGO_TARGET_DIR="$R/target" TMPDIR="$R/temp" CARGO_NET_OFFLINE=true
cargo test --manifest-path "$R/build/Cargo.toml" --offline --locked --no-default-features --lib --jobs 2 r3_delivery::tests::h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt -- --exact --nocapture
cargo test --manifest-path "$R/build/Cargo.toml" --offline --locked --no-default-features --lib --jobs 2 r3_delivery::tests:: -- --nocapture
```

## 真实执行结果

第一轮实际退出 0、编译 9m59s（28 条现存编译 warning，未进行自动修改；不是功能失败），单测完成 0.35s：

```text
running 1 test
test r3_delivery::tests::h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 684 filtered out; finished in 0.35s
```

第二轮实际退出 0、同一个测试产物、总计 9/9（原 R3 8 项+同一 H9 1 项复跑，不是 10 个独立用例），耗时 2.59s：

```text
running 9 tests
test r3_delivery::tests::scope_interval_metric_member_and_retry_limits_are_native ... ok
test r3_delivery::tests::utc_daily_steps_covers_complete_last_date_but_nothing_beyond ... ok
test r3_delivery::tests::retry_rejected_receipts_do_not_block_active_inbox_or_revive_batches ... ok
test r3_delivery::tests::m3_confirmation_fences_and_atomic_revision_conflict ... ok
test r3_delivery::tests::linked_device_inbox_no_implicit_write_and_durable_one_shot ... ok
test r3_delivery::tests::one_commit_rejects_other_pending_once_batches ... ok
test r3_delivery::tests::h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt ... ok
test r3_delivery::tests::window_receipt_budget_never_evicts_an_accepted_batch ... ok
test r3_delivery::tests::rollback_and_downgrade_gate_source_separation_and_clean_restore ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 676 filtered out; finished in 2.59s
```

合成测试证明：61000.0g 原始记录保留、投影 61kg；一次性手录授权、小批次正式确认和单事务持久化；回包前关闭窗口模拟丢失最终回执，旧 session 被拒；重开加密 vault 后按原 digest 仅回放同一真实历史/账本回执、无重复写入；其他 digest/namespace/instance/generation/partition 不冒认旧回执；已消费 once 不能再开启新的发送。只证明当前 Linux native Core 在冻结合成输入下的行为。

## 证据校验 SHA256

| 物件 | SHA256 |
|---|---|
|原产品 Cargo.toml|9a5e614f54a59cf44e5d0e3ad37a14e49cac0120dfcb49626af8bae80dc21b80|
|原产品 Cargo.lock|98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79|
|独立临时 Linux Cargo.toml|69d406a8b4631165c89d22e19a2dc613425fe35fb8ffba163f3c35ea47c0d440|
|独立临时 Linux Cargo.lock|a305ea87862ba9c5f020d4fd779117479043164a38550c1557b9c3a20ae1049b|
|固定源码导出清单（含 SHA）|c640a6c301a0d09875c880c3ebcef698c1dcd28334b8e3ae99dad70a9a0da697|
|首轮完整 native.log|e264cd87fbad05e986c667219753353a3f9b313964b839dfbf7faf9dfadf2213|
|第二轮完整 r3-regression.log|2df5d129ec0f58b3bccb8f0676181c1a6c56b670a0be11a6d207c1e099289775|
|Linux x86_64 ELF 测试产物|09623620d7a0390c547429a7799f96feac96afe7e763c8ee0620ddbe16c87f7a|
|实际 libsqlcipher.a|5e7cd365bae6fc3371d929e99a311a4b2ab7c64a810a72bddeaa2f3878c87b6f|
|实际 libcrypto.a|c5e4a472a9bc3fed746a7ad3fb7408d284ecd0833fe8168a11cfa6db817fdf8b|

原始完整日志、测试产物留在独立云端工作目录；本记录只保留非敏感验收摘录和核验指纹，不上传构建产物。测试后云盘仍约 14GiB，独立 target 约 1.2GiB。

## 正式门禁不变

Windows 原验收计划 `96d47d973d1945a748c939166bd66dabeb28811b` 仍维持 **0/1 编译/正式验收**。尚需同一冻结源码、同一追加测试在干净 Windows 主机的真实工具链和正式锁依赖条件下运行；Linux 临时 manifest、运行时和测试二进制均不得替代 Windows 证明。真实 Android→Windows wire、设备配对与授权、实际双端回执与正式发布均仍未验，不能因此打开候选生产授权/入口。当前只交付独立文档验收候选。
