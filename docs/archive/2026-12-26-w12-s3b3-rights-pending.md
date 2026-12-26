> **历史资料归档，非当前验收状态。** 原始来源：cc4f063a3242108c0487b5f6000d7ff1b3c44faf。其“未执行”仅描述当时中断的检查点；后来 [B3 第三轮实证](../p4/weather-service/w12-scope-copy-s3b3-evidence.md) 已记录撤权专项 1/1、10/10。保留原始报告叙述、日期与失败边界，唯一变动为本归档说明及适配相对链接。当前生产许可和实机边界仍以最新验收为准。

# W-S3-B3 · 现存 W12 历史撤权后的显式范围附加用例（**未执行 checkpoint**）

基线独立 remote `4be2360c45995c40fd0dafc8be38c0e62a564335` / tree `7d1bb2bec167f429180dd130dd78a2544b99faeb`，对应 [已实测9/9的B3单成员范围与故障证据](../p4/weather-service/w12-scope-copy-s3b3-evidence.md)。本 checkpoint 与上面已验候选分开保全，**不将追加测试列为通过，不新增生产行为，不允许据此合并/启用权限**。

## 追加用例
- 只在原有 `p1/core/src/p4_weather/history/closeout_tests.rs` 中新增 `w12_s3b3_withdrawn_full_permission_still_allows_explicit_health_only`，直接用既有私有 thread-local RAII `Withdraw::now()` 撤回现有自有合成 fixture 许可，并不引入新 producer/白名单或真实来源。实际 native Accounts、实际已有健康和天气记录、原独立 Full v1 加密备份。
- 先明确选择 Full、然后撤销。预期该已准备 Full 确认失败（原 native `internal.unavailable`），新 Full 选择也失败，目标未发布，不能自动降级。随后明确从新的 Native member selection 选择 HealthOnly，预期其源历史结构完整、健康核心可被受控重建，新有scope v2 metadata与固定空三天气内容表、无源天气具体原件/来源摘要/ID；原 Full v1 与源档实际 bytes 不变，需实际测试才能声称通过。
- 不增加任何产品IPC、不真实转移、不误将合成授权等于真实授权；HealthOnlyRestore/FAMILY外层仍待独立实施、正式签名/Windows/许可未验。

## 目前证据边界
- 独立候选4be2360截至阶段故障验收 **9 passed / 0 failed**，准确证据见B3主文档。按该精确源码开始实际 `cargo test --locked --offline --manifest-path <隔离>/p1/core/Cargo.toml --lib -- --test-threads=4`，日志观察到366个 `ok` 后云电脑实际 transport disconnected；全量共641个测试未取得最终 summary/退出码，不判为全量通过。该运行缓存/原始中途日志随云重建清空，也未取得非test lib编译终态。
- 重连成功后从正常 GitHub git clone 读回4be2360及精确 tree，重新构建隔离 core-only harness（不改实际 Cargo/GUI/OCR源码），官方Rust组件和独占cache还需恢复。此追加 test 未获执行证明。后续实际先跑 `cargo test --locked --offline ... --lib w12_s3b3_withdrawn_full_permission_still_allows_explicit_health_only -- --exact` 时须传完整测试名 `p4_weather::history::closeout_tests::w12_s3b3_withdrawn_full_permission_still_allows_explicit_health_only`；再跑 `--lib w12_s3b3_ -- --test-threads=1`、完整 `--lib -- --test-threads=4`、非test `cargo check --lib`，获得真实退出码及新日志SHA，然后决定该附加用例是否可合候选。原完整 Tauri/OCR/Windows独立不可混同。
