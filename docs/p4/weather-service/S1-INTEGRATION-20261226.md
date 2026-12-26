# W-S1 天气共享服务 · 云端合成整合及闭锁原生 owner

日期：2026-12-26。**独立开发候选，非正式联网开放、Tauri 整机验收或发布许可。** 用户要求云端并行且不占本机桌面收尾。本轮不动 main、日用、P5、真实资料、真实供应商、账号、密钥、费用与远端完整 CI。

## 1. 可重现基线与来源

- 四父 staging `a93a3adb1ab644514d8f625a23a82bd42ccb2619` / tree `e16402f9906abbd4606724b0b60988833b1821d0`：以 S0 安全复审 `b3cf93d05e51d4984551be055fb2189643912bcd` 正常 octopus 合并 native lifecycle `e04d9e5e490633da5fc6fca75f4cb86f6646a289`、设置预览 `0febf15b210212284df20c7aae3829c0ecc26d68`、W12 审查 `1cd42b9849488c9a17abb1dfcff5e6c86b6c56c1`。真实本地无冲突合并逐项比较 6+15+1＝22 个原候选 blob（包括 7 张原设置截屏），两份黄金 wire 字节一致。云执行器随后重置；按相同树、相同有序四父封存为明确 UNVERIFIED STAGING，重新克隆验证树后进行下列实际复验。
- 另以共同祖先 `e04d9e5` 无冲突普通合入闭锁 owner `022482e10e11f1ec299744d607f5c362a9d3ef41`（tree `2adbd04639f750a5e08287ce116acd0a66e7a3f1`），合体原始树 `c6a0a9b8a73ee48dc4d497a83a7d96f2cd0bd532`，逐 blob 核对 12 文件。原 native wire 仅 Provider/City/Product 三个枚举增加 `pub(super)` 可见性，不变 wire 字段、判定或权限；黄金及原截图、原独立分支均保留。
- 黄金 SHA256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94` / blob `edcce21ce4844953efb5e1108cd4169f70804cc9`。S0 broker 安全边界与 C 的毫秒/ASCII 约束不变。

## 2. 整合内容及边界

1. **原生生命周期**：实际 AccessBarrier/SessionLease/OperationGuard，测试上下文为 synthetic-only。单槽准备、用户确认、单次 dispatch、迟到结果、取消、时钟回退/缺失、撤权水位；默认 release 不能铸造正向 grant。
2. **闭锁 owner**：实际核心源码注册 `p4_weather_service_capabilities/prepare/start/cancel` 四命令，主窗受控、本地 capabilities 始终 disabled / runtimeAvailable=false / actualAuthorization=false，许可数组为空；prepare/start/cancel 只验证原生成员权限并明确拒绝，既有原生 lock/idle/member/exit/OS 失效路径调用 retire/prune。真实网络、第一方 endpoint、费用和 W12 写入均未实现。旧直连候选路径仍待同批迁移退役；不可因本 owner 存在就认为已移除旧天气 Host/Key。四个命令的实际整机编译与 OS 验收仍为门槛。
3. **设置面板**：沿用真实 SettingsCenter 测试 slot 的独立 [synthetic preview](settings-s1-ui-20261226.md)，五源偏好、严格合同、撤权隔离、缓存/已识别旧配置清理确认及焦点/深浅色/中英/窄窗。当前尚未挂载生产 SettingsCenter；合成 UI DTO 不是原生 capabilities、许可或真实配额。原实际截图不覆盖；正式迁移应同一最小提交将旧入口替换为真实闭锁状态、未获授权仍不连接，AI 自带 Key 不变。
4. **W12**：[跨账号私人备份、健康-only 范围及恢复审查](w12-transfer-review-v1.md) 只落实设计，尚未实现。必须区分核心健康范围与每个天气源的留存/备份/接收方跨账号恢复及导出授权；旧档保留，未知授权不自动转移，不借恢复绕过许可。
5. **实测跨边三条**：`services/weather-broker/tests/s1_runtime_contract.rs` 直接使用实际 native Runtime 生成的七字段 query body、实际 SQLite broker、成功与错误 envelope 的序列化及 native 单次结果消费，不手抄 transport。冷 miss→独立新 nonce cache hit 只耗一次额度/不延长时效/摘要一致，双方明确调用取消后迟到拒绝且不退款不重发，实际 broker revoke 形成 typed error 并使 native context unavailable。均无 HTTP；双方取消测试显式调用两端，不声称已实现真实网络跨进程撤销送达、OS 与 IPC 最终 fence 或生产授予。
6. **盘点修复（RED→GREEN）**：基本 staging 实际 npm 381/383（新增 UI 7/7，两个固定 inventory 断言失败），检查器报告 1426→1442、132→134。owner 合入后检查器四条错误；实际 scanner 新增旧值 GET/POST 各1、camelCase 10、lowercase 5、nullable 3，和新 DTO mode `disabled` 1，后者只出现于 `service_owner.rs:66`，不是错误码。使用原 `--sync` 生成 registry 与 docs/14，两个固定计数同步并加唯一来源断言。不改任何规范码、映射、判定逻辑、65 旧码/481 迁移/0 残留规则或原负控。最终 104 码/26 域、491 非错误标识/1447 处/135 文件；18/18 既有门禁测试全过。

## 3. 云端真实复验（仅合成）

| 检验 | 最终结果 |
| --- | --- |
| Broker `cargo test --locked --offline` | 26+11+7+3 = **47/47**, exit 0；前三组原 S0 测试，末 3 新跨边。Release check、package fmt exit 0。 |
| B wire harness（`--features shared-fixture -- --nocapture`） | 23/23, exit 0；17 请求 +24 响应 +10 错误，真实读取 C 冻结文件；Release check exit 0。 |
| S1 Runtime 独立 harness | 22/22, exit 0；Release check exit 0。包级 fmt 原失败（既有 compact access_context.rs + harness lib.rs），未无关格式化；新 runtime.rs/tests.rs、owner.rs/account_tests.rs、wire 与 owner tests 的定向 rustfmt check exit 0。 |
| S1 closed Owner 独立 harness、wiring | 5/5 Rust、3/3 Node 静态 main/ACL/生命周期合同，均 exit 0；Release check exit 0。 |
| C checker & validator | 21/21 + validator exit 0；51 wire vectors、59 policy cases，25 产品生产允许 0。36 项 WA 初始台账仍 22 synthetic-ready /14 not-run / **正式执行 0**，未将局部用例升级为 WA 正式验收。 |
| Web | 全量 383/383（含 7 设置模型 tests 与18 error tests），exit 0；Vue/Vite build exit 0，6119 模块，20.40s（既有大 chunk warning）；普通生产 bundle 尚不挂载新预览。 |
| 真实 Chromium 143.0.7499.0 | 测试入口实际编译 + 5/5 布局，exit 0：1280×820 zh 浅、960×680 en 深、360×640 en 浅、390×740 zh 深、800×640 en 深强制颜色，键盘/确认/状态/撤权、零 native IPC 与零外部 URL；非 Windows WebView2。 |
| 完整 core / 真实 Accounts 生命周期测试 | 两次明确尝试 `cargo check --locked --offline --manifest-path p1/core/Cargo.toml` 与 `cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib p4_weather::service_owner_account_tests` 均 exit101，isolated registry 缺 argon2，未到完整应用编译；本机 Windows、WebView2、OS 锁/休眠、真实端到端均未验。 |

Rust 1.101.0 的既有 `access_context.rs` Atomic fetch_update 弃用 warning 真实出现，未跨范围修改。新跨边测试对外部已存在 compact module 使用 fmt skip，未改原核心文件；保持 broker 包 fmt 门禁。命令摘要、真实退出码及关键测试输出见 [s1-integration evidence](evidence/s1-integration-20261226.txt)。

## 4. 后续不跳过的门槛

- 独立真实 Windows/完整 core 编译、真实 Accounts test 与真实 Tauri 命令生命周期；本轮不动日用。E2/W12 现有默认与已批准回归需在主线整合时重新验证，不能用本候选测试替代。
- 生产实际统一应用级第一方 endpoint、限额运营身份、节流/硬停付与跨多实例可信撤权、控制面、TLS、运维权限、供应商逐产品许可；现仍生产 deny。不得通过旧凭据、旧真实公网路径或 synthetic fixture 复活请求。真实 IPC/renderer generation 与最终发布/发送 fence 必须单验。
- W-S1 的 UI/明确旧配置安全清理/旧直连退役与真实只读 capabilities 绑定；W12 继续按已审查 scope/receipt/backup/recovery 流程实现（含 healthOnly），不自动复制来源授予；W-S2 真实性和费用门槛独立。
- 保持原有 QA/main、实际档案、Windows 日用、D6 与 P5 不变；不运行远端完整 CI，正式候选须另获批准。
