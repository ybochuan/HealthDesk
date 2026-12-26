# W-S0 安全复审：撤权、缓存完整性与 wire 边界（候选）

日期：2026-12-26。复审基线为已封存 S0 合体 `c98495269c721c6b9c22635c8186942d3b490416`（树 `415b0faab1d069042ea5efa79a18518a27c299d1`）。仅独立合成候选修补，不属于任何真实生产暴露。云机执行器中途重置，重新从精确 GitHub 提交恢复独立工作区和 Rust stable 1.101.0，未借用 Windows、日用库或真实气象资料。

## 1. 发现、实际红测与修复

| 优先级（候选安全风险） | 可复现现象 | 修正与负控 |
| --- | --- | --- |
| P0/P1：负向撤权被时钟误阻 | 原 `Broker::transaction` 对所有操作检查 clock.now 与 durable high_water。独立审查在时钟回拨和不可用分别观察：取消返回 Expired，故障期虽拒正向，恢复后旧 pending 仍可消耗预算并拿 SendTicket，已有 cache 的旧 nonce 可重读；企图以普通 policy 安装 deny 也因时钟故障未持久化。 | 用同一个 SQLite BEGIN IMMEDIATE 线性化点但无 wall-clock 依赖的私有负向事务；`cancel` 持久 cancelled、`mark_unknown` 仅 consumed→unknown、明确的 fixture operator `revoke_provider` 只降权，当前 policy display/cache 为 Deny、代次递增、取消该源已有 grant 并删除该源 normalized_result。旧 revision/nonce 不复活，只有可信时间、新 revision 与新明确 nonce 才恢复。控制面正常 install、授权、admit、begin_send、complete、cache 及 usage 仍严格依赖可信时钟；不改变 high_water、不发请求、不退款、不重开窗口。 |
| P1：负事务写失败后本实例误恢复 | 实际临时 SQLite trigger 拒止取消 UPDATE：原行为虽然返回 SourceUnavailable，解除 trigger 后仍可从该实例旧 grant 获得发送票据。 | 负向写/提交不能确认时返回 SourceUnavailable；同一 Broker 及其 clone 共享互斥的失败闭锁，后续所有正向操作拒绝。显式重试**负向**操作可以核实持久撤权，但不会自动解除该实例闭锁；不重试发送。新增取消、provider stop trigger 失败的安全回归。这是实际 SQL 写失败注入，并非证明了所有真实磁盘/提交不确定故障。 |
| P1：持久 cache 行读回缺少规范校验 | 实际合成 SQLite 篡改缓存：缺失必填 nullable、dispatch provider/范围错配、sourceAt+1800 后仍输出成功；包括 SQL expiry 与 JSON expiry 同时被改一致也可能越过来源寿命。 | 读取时验证原 dispatch provider/generation/固定范围（原始日而非强用读取日）；要求 payload 与 done/had_cache/允许 cache 相符、JSON 字节上限64KiB、严格 DTO（两个 nullable 必填）、规范 UTC 秒；复用原 producer normalize 合同核对实际数值、source kind/署名/许可/规则/时区、原 receipt/source/有效期及 resultId，并校对 SQL expiry。损坏/不匹配 fail closed 为 SourceUnavailable，不生成伪 Success、不自动开新飞行。没有引入 schema 摘要或声称任意合法形态篡改可由本地数据库自证。 |
| P2：C 静态 checker 与已审 wire reader 边界不齐 | A/B token 为1–96 ASCII；旧 C 8–64，且 UTC 小数仅整秒。 | 独立 C 修补 `7438e5a830e2003bda27cc892fb5fbf413c6a27f`（仅 checker/test），正常合入此候选：A/B 保留原 parser；C 允许 1–96 ASCII 字节，读时间均须 UTC Z 且 0–3 位小数，精确毫秒 round-trip，拒绝 offset、超精度、日历归一化、错误或空值，不作近似时间。旧 C README 的 UTC 秒描述是黄金 fixture/producer 发出格式；本次明确 source time 与可选 retryAt 的 reader 语法与 B 一致（A 仍产整秒、不自动重试、不合成 retryAt）。C 新增4组边界测试，黄金 51 vectors 完全不变。 |

真实安全期待 red→green：新增 `services/weather-broker/tests/clock_revocation.rs`，先在原 c984 基线和拒绝型新 API 占位运行，11 组实际失败 exit101（已有审查观察绿只作复现证据，不能当修复）。修正后11/11 exit0：

- 回拨/None 两种分别实际执行取消→时钟恢复，pending 不能再消费、原 nonce 不重授权、共享 cache 不再由取消方读取；其他未取消等待者仍能合法共享。SQLite high_water 未改变，预算不加、已消费不退。
- 明确 provider revoke 在两种故障均持久化；普通 policy install 故障期仍拒；旧策略/缓存/在途结果不恢复，恢复可信时间后必须新 revision+新 nonce 才允许新明确操作；已消费保持原值。
- `mark_unknown` 两种故障仍持久终止且不重发；实际 trigger 负写失败后本-instance 和 clone 闭锁，显式负向操作成功后闭锁不自行解除。再开独立实例时以实际持久确认撤权为依据。
- 13 种真实 cache body/row 修改（缺失 nullable、无有效值、范围、署名、时区、规则、许可、类型、resultId、未来源时间、body/row expiry），2 种 dispatch provider/scope 改写，以及同时改变 SQL expiry 和 body 的来源寿命越界，全部拒绝；正常 cache、100 并发、预算及原跨边用例保持通过。

## 2. 验证和范围

合成整合基础及 25 个原 provenance 文件证据见 [S0 初始整合](S0-INTEGRATION-20261226.md)。本轮 broker 修改仅 `broker.rs`、`contract.rs`，新增精确回归测试；按 C 独立分支合入两个 MJS，原 B 5 文件与两份 golden fixture 保持字节不变。

```sh
cargo fmt --check --manifest-path services/weather-broker/Cargo.toml
cargo test --locked --offline --manifest-path services/weather-broker/Cargo.toml
cargo check --locked --offline --release --manifest-path services/weather-broker/Cargo.toml
export HEALTHDESK_SYNTHETIC_WEATHER_WIRE="$PWD/docs/p4/weather-service/fixtures/wire-v1.json"
cargo fmt --check --manifest-path p1/core/tests/weather_service_contract_s0b/Cargo.toml
cargo test --locked --offline --manifest-path p1/core/tests/weather_service_contract_s0b/Cargo.toml --features shared-fixture -- --nocapture
cargo check --locked --offline --release --manifest-path p1/core/tests/weather_service_contract_s0b/Cargo.toml
node --test docs/p4/weather-service/check-fixtures.test.mjs
node docs/p4/weather-service/validate-fixtures.mjs
cmp services/weather-broker/tests/fixtures/wire-v1.json docs/p4/weather-service/fixtures/wire-v1.json
git diff --check
```

验证成绩记录见该候选的实际执行证据：A 26 原 broker + 7 原跨边 + 11 新安全回归均通过；B 实际23（共享请求17/响应24/错误10）；C 21（原17+4）；两 Rust 包格式与 Release check、静态 validator、黄金字节/diff 校验通过。冻结 golden SHA256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94`，原 C validator ledger 22 synthetic-ready、14 not-run、正式 executed=0 不改变。

## 3. 仍需评审的生产门槛

- 故障期无法持久化撤权时，本实例闭锁不等于跨实例/进程重启的全局撤权证明。必须另有独立控制面停机/流量冻结、共享权威读回、复核持久恢复/故障协议、实际发送与交付栅栏；本轮不假称真实供应商在途请求能撤回或退款。
- 规范/行绑定重验不是防止攻击者同时重写所有合法形态字段的密码学证明，也不能检测完整 DB 快照回放。未来正式账本需可信完整性摘要与 scope/代次/存储绑定、恢复检测、并发副本的全局控制面及审计；旧代次 unknown flight 不重新发送，但明确新 revision 的合法新请求按未重置的预算受控，跨代不可确定飞行的生产运维回收另评审。
- 原 S0 只合成 current；WA02、WA10、真实供应商许可/费用/警报、生产凭据/TLS/egress、真实非UTC/DST 计费、运营部署和 W-S1/W-S2、本机 Windows/主线合并仍是独立门槛。所有实际源生产许可仍0；未启动远端完整 CI、未触实际档案或日用版。
