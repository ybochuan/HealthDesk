# W-S0-C 供应商策略与合成契约

本目录为 [应用级天气方案](../28-E2天气应用级服务账户与气象代理改造方案.md) 的独立实施材料，不是运行时配置、供应商授权、云服务开通、真实天气结果或生产功能。仅用合成数据；没有 API Key、真实账号、坐标、家庭身份或健康档案。官方公共来源 URL 仅为证据指针，不发请求。设计审查见 [10分标准复审](design-review-v1.md)。 2026-12-26 14:00 用户确认已取得许可（应用级服务、授权家庭私人使用的产品方向）；供应商和各产品的真实许可、免费硬停付及加密备份/恢复/派生输出具体范围仍需核验，不能由此推认五源全能力。按用户最新要求，独立候选完成后封存，现有专项先合并主线再启动天气整合。

## 文件

- `policy-v1.json`：版本化默认关闭注册表，5家×5产品，权利逐位 deny/pending，生产已批准数0。实际 plan/territory/terms/license/书面 evidenceDigest/leaseUntil/attributionRule、计量及硬停付/实际 TTL 都未确认并显式 null/false；公共指导值不是实际计费或授权。运营身份配置只声明所需方式，不含生产凭据。用户家庭私人迁移决议是产品方向，不代替供应商授权。
- `fixtures/wire-v1.json`：精确冻结的 current-only 合成请求、响应和错误样例。文件根包含 `schemaVersion,fixtureOnly,now,requests,responses,errors`；每个样例 `id,expected,message` 或 `id,expected,rawJson`。每组可有同名 id（如 request/response 的 valid-current），跨组引用以 `requests/`、`responses/`、`errors/` 限定。正向只代表契约形状，而不是供应商可用：正样本按方案原文 visual-crossing/shenzhen/current、synthetic receipt、UTC观察时间；未冻结历史日期/预报/空气字段在 W-S0 **解析阶段拒绝**，错误 null requestId 仅 contract_invalid，optional retryAt 为 UTC 秒。
- `fixtures/policy-v1-cases.json`：各场景通过基础合成对象 + 受限 overrides 描述，**不是 wire DTO**，不向网关发送。覆盖默认拒绝、账户额度数学边界、TTL/冻结、授权撤销/重放、一次性 W12 sealed receipt、闸门与家庭私人 scope 备份恢复、禁止原始批量输出；不模拟真正数据库、并发、IAM、密文、系统生命周期或实际供应商费用。源许可未知的显式 health-only 备份不依赖该源许可、有效期及天气署名，仍要求核心档案的加密/目标授权/manifest/保留原档。
- `acceptance-v1.json`：WA01–WA36 的初始台账，每条明确实际证据缺口；22 个 synthetic-ready（有部分夹具），14 个 not-run，实际 WA 执行数 **0**。后续真正实现/测试逐项追加可核实证据，不得直接因为本检查通过就将状态标为 passed。

## 复现

Node 24（不依赖 npm 安装、网络、供应商、生产 DB 或 Windows）：

```sh
node --test docs/p4/weather-service/check-fixtures.test.mjs
node docs/p4/weather-service/validate-fixtures.mjs
sha256sum docs/p4/weather-service/fixtures/wire-v1.json
```

冻结 wire SHA-256：`7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94`；Git blob：`edcce21ce4844953efb5e1108cd4169f70804cc9`。A（broker）/ B（native）须以同一实际文件源/精确 SHA 读取比对，不用手抄样例冒充跨语言共享测试。它们各自的实际 parser/拒绝用例及输出/数量由各组验收记录，未在本 checker 中自动验证。

当前 W-S0-C test-first 证据（纯本地 Node）：第一轮 RED 0通过/9失败（缺夹具、校验器），GREEN 9/9；复审追加四项负控 RED 9/13（核心备份不依赖未授权天气署名和合同有效期、4KiB raw 体边界、源凭据模式对应、WA阶段范围），修后 GREEN **13/13**。静态校验统计：请求2正/15负；响应2正/22负；错误4正/6负；策略9正/50负；25产品、0生产许可；22/14 readiness 记录且0项实际验收。此证据仅证实 *fixture 内部一致/负控可捕获*，不代表 Rust JavaScript 运行时、真实上游、费用、部署或回归通过。A/B 实际合并后才补统一证据，并保留真实未验场景。最终本轮原始验证输出见 [S0-C检查记录](evidence/s0c-check-20261226.txt)。

冻结协议若需新字段/产品，先独立评审、更新版本与黄金样例，确保 A/B/C 同一字节；旧检验结果不能自动继承新树。W-S0 产品展示默认关闭，外部服务授权与部署独立推进。
