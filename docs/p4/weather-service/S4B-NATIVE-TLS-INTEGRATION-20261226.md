# W-S4b · 受控真实回环 TLS 与原生响应合成验收（2026-12-26）

**独立候选，不是生产网关、真实供应商、真实身份或 Windows/发布验收。** 基线 [S4a-3](https://github.com/ybochuan/HealthDesk/commit/b4b27809c103242f65730d6503a4f49563b8a93a)，tree `dc10a88614338bb8f8513f4e2a3374cfafdfa76e`；第一批检查点 [aa9734a](https://github.com/ybochuan/HealthDesk/commit/aa9734a3cc18d064a266897ea385828296ec65c8)、[证据](S4B-TLS-CHECKPOINT-20261226.md)。接续 [S4 计划](https://github.com/ybochuan/HealthDesk/blob/docs/weather-broker-transport-s4-20261226/docs/p4/weather-service/S4-BROKER-TRANSPORT-PLAN-20261226.md) 和 [S4a3 持久发送/交付](S4A3-DELIVERY-CHECKPOINT-20261226.md)。本轮落实 **S4b 的独立受控回环合成合同**；不更改 S2 closed-only native owner、生产路由、W12 scope、设置、用户数据、供应商凭据、real TLS 信任配置，不访问真实天气、不部署、不安装/修改本机或主线、不触发远端完整 CI。

## 1. 真实源码边界与最小设计

- 复用项目已锁定 rustls 0.23.49/ring、httparse 1.10.1、rcgen 0.13.2 的依赖版本及 [native dial](../../../p1/core/src/network_policy/dial.rs)、[transport](../../../p1/core/src/network_policy/transport.rs)、[wire](../../../p1/core/src/network_policy/wire.rs) 受控单请求与临时合成证书经验。新增依赖全是 Broker **dev-only**；三者及 ring 在 `cargo tree -e normal` 不存在。使用 pinned ring TLS1.3 测试 profile，不宣称后量子能力。客户端显式根、固定 `weather.healthdesk.invalid` 的 SAN/SNI 和ALPN http/1.1，无系统根 fallback/明文/早期数据/重连或重定向/代理/DNS；实际 TCP 只允许 127.0.0.1:OS随机端口。一次 accept 随即 drop listener，4s 绝对 **I/O** deadline，线程 join；不等价于生产应用处理器资源限制。
- [transport_tls.rs](../../../services/weather-broker/src/transport_tls.rs) 在 Broker 原 `#[cfg(test)] transport_fixture` 内，单次 HTTP/1.1 报文、TLS close_notify 半关闭后完整读取处理。**不是通用生产 HTTPS server/client**。httparse 负责解析，不引入自写通用协议；固定受众的 Host、Connection close、唯一合法 Content-Length、严格 CRLF 与半关后完整长度、16KiB/64 header 约束及4KiB/64KiB请求/响应；拒绝混淆、重复、编码/代理头、任意 URL、目录替身、未知路由、错误状态。仅 GET capabilities 固定 synthetic/disabled、POST query/cancel；无外部注册、status、真实 key/目的或上游 listener。
- 请求签名绑定原始 bytes、固定 method/path/authority、现有精确 scope 与代次，调用原 S4a3 `handle → send_fake / prepare_cached → publish` 单次授权、消费四预算、final sender/receipt CAS。成功响应由独立临时 Ed25519 issuer 签发，固定域、原 challenge（nonce/epoch/代次/有效期/原始及语义请求摘要等）、实际 HTTP status 和实际 response body SHA256；客户端只接受预置 issuer 与根，不从报文推导信任。仅 **签名且 200/ok** 允许进入真实 native typed parser；畸形/重复、200+error、未绑定错误、错误 issuer、重定向全部失败关闭。本批不发认证错误回执、不把HTTP错误伪造成原生许可撤回或安全成功；未来正式受审响应错误契约和可观察状态另做。
- [native_fixture.rs](../../../services/weather-broker/src/native_fixture.rs) 仅 cfg(test) 路径直接编译实际 [service_contract.rs](../../../p1/core/src/p4_weather/service_contract.rs)/[service_runtime.rs](../../../p1/core/src/p4_weather/service_runtime.rs)/[access_context.rs](../../../p1/core/src/access_context.rs)/error_codes.rs。**上述原生源码 byte-exact 不变**。真实 RootLease 类应用 owner、Tauri/IPC/OS 最终交付不在此测试编译。合成 native 路径 `validate_dispatch → TLS 认证 → validate_dispatch → 实际 HTTP 单写 → validate_dispatch → issuer proof + strict 200/ok → Runtime.finish → native validate_delivery`。最后辅以共享合成权威钟前后核对挑战期限、拒已见水位回退；本机原 Runtime 保留原 Scope 中账户/成员等只在本机、独立 wall/mono、会话与 barrier。不能将共享测试钟替代真实跨主机受信时钟/持久防回滚。原生 ticket 一次；失败只撤当前准确票据，不自动重发/换源；仅本机取消不强制联网。终态报告只能说明原生显示数据已合法消费，不能证明后续真实 IPC/WebView 在 OS 事件下原子绘制。
- 原 `fixture_send_control`/`fixture_delivery_control` 和预算 **byte-exact 未改**。本轮实际 HTTP 物理写与 DB CAS 不原子：持久 publish 以后可能未发完、丢包或客户端已锁定；不伪造成功，不重复发布，不退已消费预算，不承诺 exactly-once 或撤回已经发出的请求。真实持续可用性、故障恢复、服务独立单调世代与运营 egress kill、可信注册/轮换、供应商权利/成本硬停仍未满足。

## 2. 实际 TDD 与复审记录

Rust 1.101.0 `4fe83d837`、Cargo 1.101.0、rustfmt 1.12.0-stable，Linux 云端隔离本地；仅新生成临时数据库、合成公钥/证书、真实本机回环连接（无第三方服务）。原基线完整 72/72。

| 阶段 | 实际结果 | 原始 log SHA256 |
| --- | --- | --- |
| S4b-1 RED | exit101，缺 test-only `transport_tls.rs` | `a9f6bf8d349adab373def56148e0022962fdf4f391c66b844cc50dc7d07c6340` |
| S4b-1 format 后 GREEN | 9/9，0 fail/skip | `9ba0c734e948ee000a8828c2dfa02daceedfaf4f64db5f9e301900d09e749b6f` |
| S4b-2 RED | exit101，实际 native_query 尚未定义（3 E0425） | `d50d704351b2a764d39ebb36254a82ea340042d20dd0c92e1d770c8716db6a49` |
| S4b-2 GREEN | 17/17、0 fail/skip | `20dd831f9b9a9e321e342ee010ac37a97d91131b04762475d0095a6ee23a326c` |
| 复审实际 RED | exit101，1/1 失败；在通过签验/native finish 后、最终消费前更短 transport challenge 过期竟可显示 | `80077a4b7a70161393c67e90d784862a54809799067e3ae7efea35c40d2a1c9e` |
| 修复复审 GREEN | 18/18、0 fail/skip；过期和已见水位回退两负控；在本机最终交付前后取共享合成权威钟 | `b13fb163a3cf7add9107c888007200c1de9571d1982a8158b3bf0bc21fc336b8` |
| Broker 全量 | 43 lib +26 broker +11 clock +7 S0 +3 S1=**90/90**，0失败/忽略 | `8090fd9173e18dd6cdfca242442fb28f93fc012c4280b0b4d911f3ac990c70f7` |
| Release check | exit0 | `78a35a0a2f69e042d75a1824fd7eb692836de6ab0f0882c7a5efc70eca58a36b` |
| Release normal dependency tree | exit0，grep 确认 rustls/httparse/rcgen/ring 无匹配 | `ac958d63d52f716ac5740b9510d40686eaccef841c9c45dd038e22d20ef54f61` |
| cargo fmt --check | exit0，空输出 | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| 原 C fixture tests | **21/21**，0失败/跳过/取消 | `efac0b907fb7fabf90d84e73cda5785675956b3c53fa6d75ee6162e449a092b9` |
| 原 C validator | exit0，51 wire vectors，25产品允许0，WA36实际执行0 | `d62d489560c38d499dc7677a6aa99a2e17c7669a93848e43739d436fc7467e73` |

首次新 dev rustls ring API deprecation/未使用导入已在合成模块明确处理，actual core access_context.rs:23 既有 `fetch_update` Rust 1.101.0 deprecated 编译警告保持原状。原 native wire 和 C golden SHA256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94` 未改。

实际 [18项 TLS/native 合成用例](../../../services/weather-broker/src/transport_tls_tests.rs)：
1–9 首批实际 CA/SAN/SNI 负控、caps/query真实成功、Host/路径/长度/编解码走私、超大/畸形/重复JSON、取消实际HTTP、响应状态/原字节/签名/请求/期限绑定、过期/撤权/回拨、unknown和publish后丢HTTP结果不重发、本机发送前最终gate拒。
10–17 实际 native 源 miss/hit 单费、TLS后OS barrier负控、服务器已发布后本机cancel不交付、A→B→A、finish后原生锁/代次、独立服务钟及本地 wall/mono、带合法 issuer 的坏JSON/重复/200与error不一致、无绑定错误/错issuer/redirect不重试。
18 复审发现并修正：native finish 后 transport challenge 短期限过期或不单调仍可显示；现最后 native delivery 前后核对，远端已提交状态仍存在，旧票据消费失败而服务不补发。
  
```sh
cargo test --locked --offline --manifest-path services/weather-broker/Cargo.toml --lib transport_fixture::tls
cargo test --locked --offline --manifest-path services/weather-broker/Cargo.toml
cargo check --release --locked --offline --manifest-path services/weather-broker/Cargo.toml
cargo fmt --check --manifest-path services/weather-broker/Cargo.toml
cargo tree --locked --offline --manifest-path services/weather-broker/Cargo.toml -e normal
node --test docs/p4/weather-service/check-fixtures.test.mjs
node docs/p4/weather-service/validate-fixtures.mjs
```

## 3. 下一阶段与正式准入

S4b real loopback + native pure source contract 证据已取得。后续 S4c 仍须单独评审私有控制面、服务注册/客户端密钥受保护存放/查撤/轮换、签发挑战及本地真正授权、可信独立主权威恢复、高水位与生产并发/预算、正规HTTP框架与第一方固定 HTTPS 信任、实际 errors、正负取消边界、经批准的单账户供应商 adapter 与合法条款/硬停。真实供应商连接、收费/部署、真实 OS/Windows/Tauri、W12/P5 不在本批，不启任何权限。不能以 fixture/ring/固定 .invalid 通过作为生产来源、真实账户/设备身份、安全根、商用或跨主机承诺的证明。
