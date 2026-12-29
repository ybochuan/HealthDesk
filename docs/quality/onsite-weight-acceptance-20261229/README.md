# H8/H9/T08 单条体重现场验收总索引（2026-12-29）

当前产品源 cae76e58754a0efd96514ecf2ce5a293b0126c17，main f50aacf25121cc007ac95fa923b6a50aa2444809。依 V2.1 及 [前置准备](https://github.com/ybochuan/HealthDesk/blob/67b1388ba16a1e52a81d69c503d129dc13f2f4f3/docs/quality/h8-h9-v21-source-audit-20261229/receipt-archive-next-phase.md)。当前电脑离线，无实际 ADB/Android/Windows 操作。本索引只读取固定候选源，提取指定方法、列出计划和登记待独立复审的 evidence 索引。**不运行任何设备或命令，不验证真实签名、证书、系统身份、不自动记通过。**

## 统一七个验收单元
| 单元 | 测试类 | 每页计划方法 | 操作要点 |
|---|---|---:|---|
| H8 两页 | H8CurrentEvidenceNativeTest | 8/页 | HDH8Current4K/16K，m5hc app/test，健康读权限拒绝 |
| H9 两页 | H9NativeReadProofTest | 9/页 | 串行复用 H8 两专用 AVD，普通 preview app/test、独立构件与随机库根 |
| T08 两页 | T08OldArchiveGateNativeTest | 3/页 | HDT08Archive4K/16K 独立 secure guest，普通 preview 但测试构件不同、合成系统凭据 |
| Windows desktop | r3_delivery::tests::h9_single_manual_once_lost_final_reply_reopen_and_exact_receipt | 1 | 专用合成 root、隔离产品 checkout、真实 Core/Rust/SQLCipher 原生构件 |

共 **21 个独立方法、41 次计划执行、7 个验收单元**。4 个实际测试源码 blob 与固定 ref/path 一致；计划所有方法列表精确来自真实 Kotlin/Rust 源。分母只是这四个新准备套件，不覆盖完整 M8/SD02/T08 正向非空归档、M4 真局域网、Android/Windows完整验收或 H9 新 OD1 实际传输。均另门禁。

## 本次配套验收工具

- [H8 现有双页现场计划 d05c2c9](https://github.com/ybochuan/HealthDesk/blob/d05c2c90ef45f194a985c5914f808ba59d6981b0/p0/h8a-host-execution-prep-20261229/README.md)：原17/17主机测试，覆盖 H8 独立操作与取证。
- [H9/T08 被动证据适配器 c074187](https://github.com/ybochuan/HealthDesk/blob/c07418715893b7b5570563314224c1c819710e7a/p0/onsite-h9-t08-evidence-20261229/README.md)：17/17新 host 验收工具测试（本轮独立重跑），从真实模板提取9/3方法，逐方法/构件/guest/profile及原始日志核对；不执行 ADB。输出 EVIDENCE_CONSISTENT_NATIVE_NOT_ATTESTED，不能据此称原生通过。
- [Windows 接收现场计划 96d47d9](https://github.com/ybochuan/HealthDesk/blob/96d47d973d1945a748c939166bd66dabeb28811b/docs/quality/od1-h9-desktop-host-plan-20261229/README.md)：21/21 新 host 工具测试（本轮独立重跑），固定新 D 盘隔离目录及17源码锁，MSVC与离线依赖/模型哈希、精确 Core 方法、实际PE x64执行文件与日志路径检查；不运行 Cargo/EXE。其 desktop-r3-receiver lane 对应本索引 desktop-single，reported packet 摘要可用于待人工复审索引，native_acceptance 始终未建立。
- 本索引仅跨套件集中整理；上述各套的完整原始 evidence 验证先于索引，手工登记不替代原校验或签名/真实运行鉴证。

## 使用与保真
1. 将 source-lock.tsv 的4个固定源文件从授权仓库导出到 SNAPSHOT/ref/path。不得用浮动分支替代。运行 `python3 -B onsite_matrix.py --snapshot SNAPSHOT` 重新生成 plan；输出所有单元 NOT_RUN，固定计划 plan.json 供现场查阅。
2. 现场须按各候选 README 实际构建、签名/DEX/ABI、精确隔离 AVD、日志及原生执行核对。4K/16K 同一 suite 使用相同 APK/app-test 对及 signer，但不同明确 AVD/serial；H8/H9 可串行复用同两专用 AVD，两个 suite 测试包/证据独立；T08 另用独立 synthetic secure guest，避免 Keystore/凭据复用。无需重装 SDK 系统影像，不删除已有 AVD，也不覆盖日用版。
3. 为了集中检查已取得的证据，可将**逐项真实证据独立校验得到的索引**整理为 JSON list（不输入实际健康数据、证书原文件或凭据）。每个 Android entry：lane/suite/source_blob/methods/class/platform/guest/page/package/serial/status/record_sha256/app_sha256/test_sha256/signer_sha256/external_profile_reviewed，T08 另加 synthetic_credential_reviewed；Windows entry：lane/suite/source_blob/methods/class/platform/status/record_sha256/binary_sha256/synthetic_root_reviewed。状态仅规范为 EVIDENCE_CONSISTENT_NOT_ATTESTED；真实独立的 evidence digest、审核标识必须来自各 suite 经核对的原件和现场事实，不能把预期摘要当结果。字段须与计划严格对应。工具只核对登记字段的结构与相互一致性，**不读实际 APK/log、无需签名密钥、不证明哈希真实来源**；使用 `--evidence-index <review-index.json>`。
4. 若任一缺失、错套件、错方法、错页、同套件构件不一致或串用 evidence / test APK，就拒该索引；不能伪造 NATIVE_PASSED 或用 Linux 代替 Windows。即使7份都存在，也仅 REVIEW_ONLY，native_verified 永远0。实际核验后独立记录真实证据，UI 状态不由本工具构造。

真实主机验证：初始仅库存、空 review RED 14 tests /13 failures；实现后14/14；再加证据摘要不得跨 lane 复用负控15 tests /1 failure；最终 **15/15**，exit0。合成输入及无效捕获均不涉及真实设备。原日志 SHA256 f73306189a429ed46c939a45dee318af6f6cf0a1e162f413fba05d8123c35990、fefe8846b1149dcfc811327e1114cd8fb983d5955f421476cb74d630ad19b646、114df09ab59095587cb47b9825a2b1d7dadff66d90d38416c083a59dba6f96ec；生成 plan.json SHA256 cbfa8c37b1ab370d3b97eb116aa098c22e2ca1fae3825ac9fbdd405d0dcf6e67。

复验：`HD_FROZEN_ROOT=SNAPSHOT python3 -B -m unittest -v`。全部只读/合成 host 检查，实际原生0/41、本阶段0真实端间确认；未改产品、main、CI、设备或日用。
