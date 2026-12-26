# W-S0 A/B/C 云端整合及跨边契约验收（合成候选）

日期：2026-12-26。用户批准独立云端并行，不占本地 HealthDesk 日用与现有专项收尾工作树。本候选只完成 W-S0 的独立 broker、未注册 native wire 和静态策略/夹具；没有生产 HTTP、网关部署、供应商凭据、真实气象请求或健康档案。正式 WA0–WA5 的实际验收不能用本记录替代。

## 1. 来源与可复核的整合

共同父提交 `9854057874e4cc86f994a37ffc88f8069468fb50`（方案冻结树 `6ddb541b6cf809915211a3ab51339e603a1a5d9d`）。实际从 GitHub 拉取以下三条独立候选后，采用正常 Git 多父 merge（`--no-ff --no-commit`），无冲突；整合前逐文件核对全部 25 个不重叠 Git blob 与原候选一致。

| 独立候选 | 精确提交 | 原始树 | 文件数 |
| --- | --- | --- | --- |
| A / broker | `4ebf04ef1bc5b01f6fc51a0a7f0eaa073b36cac4` | `0cecfa4e037ca95adb8a543da570414a5ce05c16` | 11 |
| B / native wire | `405aebf439978245ce3a2acee0c079d6ce9e3f28` | `cd426e221434d0855dae8e5d25dfd0be8e51fdfc` | 5 |
| C / policy oracle | `47bee0a853de40c659a4610ed33b38bf1cd63d91` | `d08e6eedd20a448d0a8c2c19de52dd31e3b1fe5d` | 9 |

独立原候选保留不变。相同黄金文件 [wire-v1.json](fixtures/wire-v1.json) 与 broker 测试夹具复制件逐字节相等，SHA-256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94`，Git blob `edcce21ce4844953efb5e1108cd4169f70804cc9`。B 的五个 blob、A/B 的 Cargo.lock 与黄金文件未被格式化或改写。生产 Tauri 模块/IPC 没有注册 B；新增测试直接按路径引用独立源码只是测试编译。

## 2. 实际跨模块 red→green 与合同澄清

新增 `services/weather-broker/tests/s0_shared_contract.rs`，真正执行 A 的临时 SQLite reservation/consume/complete，由 B 的 `Client::prepare/complete` 解析 A 序列化结果，而不是只对手抄样例作两个独立断言。第一轮 5 项 3 绿 2 红：A 可生成双 null 的成功及超 observation lifetime 的到期时间，B 正确拒绝。补湿度-only 正控及 240 秒策略用例后的第二轮 7 项 4 绿 3 红：较短 TTL 时 A 自造 `fixture-current-240s` 规则标识，B 正确拒绝未知规则。

按用户批准只修整合分支 A producer，不放宽 B：

- 允许单项缺测并保持 null；两项均缺失不能发布成功，明确合成 contract invalid，已消费额度不返还。
- r1 观察寿命上限 1800 秒；`expiresAt` 取供应商提供有效期、`sourceAt + 1800s`、`receivedAt + min(获准 TTL,900s)` 和策略租约的最小值。过期不发布、不重试、不续原接收时间。
- `fixture-current-900s` 是该已审**最大期限**规则标识，不承诺每条都有效 900 秒。240 秒等更严格 TTL 只缩短实际 expiry；实际 A→B 证明 240s 缓存回包保持原截止，截止时刻 B 拒绝旧结果。
- A producer 温度范围维持原保守 ±100℃；B reader 接受 ±150℃ 的安全契约上限。没有为对齐 reader 而扩大 producer 能力。湿度 0–100%，单位不换算；A 秒级规范 UTC 输出是 B reader 可接收的时间格式子集。服务端 synthetic 120 秒权限与 B 本机不超过60秒许可独立，本地撤权仍切断最终交付。真实来源、应用服务认证和物理权限均未开通。

同时新增 C checker 四组独立正负控（原黄金 JSON 不改）：湿度-only 正向与双 null 负向，sourceAt+1800 边界/超 1 秒拒绝，精确合成署名，B reader 温度范围正负边界。实际原 checker 13 绿 4 红；最小修改 checker 接受合法单值缺测、限制观察寿命/署名/范围。C 静态 checker 对应 B reader 合同，而非扩大实际 A producer 范围。

七组实际跨边最终均通过：miss/hit 同一内容摘要及原时间，九类 broker 错误在线路上均可由 native 精确辨识（错 nonce 和未绑定错误按边界拒绝/区分），真实 native 撤权前后交付，双 null 阻断，观察寿命约束，湿度-only，不延长 240 秒严格 TTL 和截止拒绝。B optional retryAt 支持由独立冻结 C 带 deadline 案例验证，A producer 不合成不存在的 retryAt。

## 3. 云端完整验证命令及结果

独立 Linux Rust stable 1.101.0，不使用 Windows、本机日用数据或既有构建 target。A/B 分别指定不同 `CARGO_TARGET_DIR`，Rust 依赖由固定 Cargo.lock 控制。B 首次 offline 因缺准确的通用开发 crate proc-macro2 1.0.107 未能执行；按原 lock 获取该 crate（仅依赖下载安装，不请求任何气象供应商），未更改 lock 后复跑。

```sh
# 在仓库根目录，各 Rust 包独立目标目录
cargo fmt --check --manifest-path services/weather-broker/Cargo.toml
cargo test --locked --offline --manifest-path services/weather-broker/Cargo.toml
cargo build --locked --offline --release --manifest-path services/weather-broker/Cargo.toml

export HEALTHDESK_SYNTHETIC_WEATHER_WIRE="$PWD/docs/p4/weather-service/fixtures/wire-v1.json"
cargo fmt --check --manifest-path p1/core/tests/weather_service_contract_s0b/Cargo.toml
cargo test --locked --offline --manifest-path p1/core/tests/weather_service_contract_s0b/Cargo.toml --features shared-fixture -- --nocapture
cargo build --locked --offline --release --manifest-path p1/core/tests/weather_service_contract_s0b/Cargo.toml

node --test docs/p4/weather-service/check-fixtures.test.mjs
node docs/p4/weather-service/validate-fixtures.mjs
cmp services/weather-broker/tests/fixtures/wire-v1.json docs/p4/weather-service/fixtures/wire-v1.json
git diff --check
```

| 实际执行 | 结果 |
| --- | --- |
| A broker 原回归 | 26/26（其中一个子进程辅助入口，父用例实际子进程崩溃边界另验），包括真实临时 SQLite、100 并发安装/两实例只消费一次、账户和产品日/月四预算窗、子进程 exit73 后持久 consumed 不重发、策略代次及 nonce、取消、TTL。 |
| A→B 新增跨边 | 7/7，前述 7 项实际 producer/consumer。 |
| B 独立 native harness | 23/23（其中共享用例实际解析 17 请求 + 24 响应 + 10 错误 = 51 vectors），不编译 Tauri。 |
| C 独立 checker | 17/17（原13+新4），静态 validator exit0；黄金请求2正/15负、响应2正/22负、错误4正/6负；policy 9正/50负。 |
| Rust 两包 | fmt 检查、独立 Release build 均 exit0（A 52.76s、B 4.39s）。 |
| 数据/契约 | 双份黄金文件 cmp / SHA 一致；B的5个原始 blob 全等；git 差异检查通过。 |

C 原 [WA readiness 台账](acceptance-v1.json) 保留 22 synthetic-ready、14 not-run、0 个正式 WA 执行结论；5源×5产品的生产许可仍 0。新增 A/B/C 合成证据分别补充 WA01、WA03–WA09、WA11–WA12 的已覆盖子场景，不可当整项正式验收全部通过或真实费用证明。

## 4. 尚待 W-S1/W-S2 与独立开放评审

- W-S0 仍仅 current 合成契约；不注册生产 IPC、不运行 HTTP，不实现凭据、真实上游 TLS/DNS/redirect、防滥用生产认证、WA02、WA10、真实供应商账单/许可。
- 生产服务必须进一步实现和验证受控运营许可、可信计费时钟的非 UTC/DST 规则、失联/重启/未知消费保守恢复、各产品真实协议/署名/计量、分布式实际发送/发布栅栏。合成单飞不等于跨副本生产部署保证。
- 本机联网目的授权、P4 现有 owner/生命周期、旧直连和天气 Host/Key 入口实际下线、W12 原生封存及限定备份恢复、界面多语言及 Windows 实机仍未接线/验收。未经许可的新源仍不可保存或输出；AI 自带 Key、健康档案、既有 W12 历史均未改。
- 本轮不合入 main、不启动远端完整 CI、不更新实际日用安装。后续由主线质量收尾后另行审核 W-S1，并按用户最新明确许可调度。
