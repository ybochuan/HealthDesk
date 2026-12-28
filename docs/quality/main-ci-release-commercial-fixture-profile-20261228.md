# PR #18 / run #30 Release 红灯：历史商业天气正向夹具的 profile 不匹配

冻结父：`1b9a9371e78053f53569437070b75efff8af13e7`，已确认 R3/主线并行与正式 Release 门禁不回退。本候选仅 native 测试配置/新增负控及独立复现工具，不改产品、依赖、工作流、权限、配置、真实天气服务或日用。

## 真实失败（保留）

GitHub Actions Release job [161779242100](https://github.com/ybochuan/HealthDesk/actions/jobs/161779242100)（PR #18 / run #30）原日志 2026-12-28 14:47:03 UTC：默认实际 `cargo test --locked --release --no-default-features --manifest-path p1/core/Cargo.toml --lib`，672 passed、3 failed、4 ignored、669.47s，错误均 `ai.permissionDenied`，stdout 对应：

- explicit_activation_exact_preview_single_charge_delivery_and_replay_denial
- invalid_products_and_busy_slot_do_not_replace_or_charge_existing_ticket
- pause_revoke_and_superseded_ticket_cannot_publish_or_refund

该 Release job 真实失败；后续 release bins/link/真实 OCR payload/provenance 与 isolated WebView2 smoke 尚未获得通过证据。原其余业务 lane 与快检通过不能代替聚合 verify，聚合失败正确。不覆盖任何已存在 CI 结论。

## 根因与保守修复

`CommercialProduct::compiled` 必须 windows、debug_assertions 和指定feature。就算进入历史 `cfg(test)` compatibility fixture，`CommercialProduct::enabled` 也显式要求 debug_assertions，Release 的产品全部 disabled。上面三条正向测试的注册只按 feature 条件，恰在零feature Release 进入必须成功激活的历史 debug 交易断言；响应 permissionDenied 与关闭设计一致。没有为使灯绿而开启生产路径。

- 七个原正向交易测试统一加同样的 debug_assertions 约束（feature选择不变）；七个函数完整正文逐字一致，旧 Debug 运行门禁继续承担正向成功、额度/单次/回执/撤权/冲突验证，无 ignore，不删测试、不降低断言。辅助夹具按所在 profile 编译。
- 新增只在非debug_assertions 执行的 `release_refuses_configured_products_without_activation_ticket_or_debit`。对 QWeather / WeatherAPI 两个真实合成 Accounts、provider、host、memory-only key metadata，明确期望空产品目录、全部五产品及未指定产品拒绝、确认激活也精确拒绝、没有 ticket、sender 不进入、不得验证交付，quota 未激活且窗口额度为0。撤掉测试专用 compatibility fixture 再核对共享服务生产围栏 INTERNAL_UNAVAILABLE 和空目录。只使用临时合成数据/Fake vault，无真实网络或用户凭据。
- 生产 commercial、weather_access、Cargo.lock 与原工作流被测文件不动：`release-verify` 正常执行真实默认 Release lib、bins、link、OCR和隔离烟测；原 Debug 默认及组合 P4 继续有原正向测试；候选 release 编译检查不修改。不存在 test-only 疏通发布权限或全局忽略。

## 本轮独立编译证据

云端从 Rust 官方 release 下载、校验 SHA256：
rustc 1.100.1 x86_64 Linux archive `e8e8f0a79da23a7526aea34f2da59e96ea8f51e4ef5e5a3831f71f41e63a495e`、rust-std `27c6ff8ce7d6a968dc98c74e0c214a92a1e7b61d7c2b027189040bc649a4bdc1`；与失败 runner 同版 rustc 1.100.1/commit 20ddd0171（平台不同）。`p0/verify_p4_commercial_test_profile.py --repo <frozen_checkout> --rustc <verified_toolchain>` 使用冻结生产 CommercialProduct 整段（真实 cfg、enabled、compiled、select、available_for）和实际测试注册属性，通过 `rustc --test -C debug-assertions=yes/no` 运行。外围类型声明是本地最小Stub，正向测试投影仅验证产品开启的前置条件，不声称真实账户/SQLCipher/交易测试跑过。

|配置|原/新 Debug oracle（同名注册）|新 Release oracle|
|---|---:|---:|
|零feature|4/4|2/2|
|QWeather current|4/4|2/2|
|WeatherAPI|3/3|2/2|
|全部扩展|8/8|2/2|

旧零feature Release oracle 1 pass/3 fail，恰为 CI 的三个名字；真实Rust编译后运行红。新八组共27/27 oracle，0 ignore。旧/新 debug 注册列表逐组完全相同。独立 RED 日志 SHA256 `3134fc46253e33e752d5844ff75ff4204ff3df2faee42fdefdb83e34b853fe59`；GREEN `46c19eead59d212ad7d1cf5b6aa82dc434455ad6243965258274601385a3cc8c`。

**未完成**：Windows/Tauri 全 crate 重新编译、上述新增真实 native 负控在实际 Windows Release 的执行、完整 Release bins/链接/OCR/provenance/隔离启动，以及实际 PR 五路。当前只在独立修补支保存，原 PR/run #30、main不动。下一轮由负责人确认安排新冻结 SHA 完整验证；不以 oracle 或旧失败 job rerun 冒充新 SHA 成功。
