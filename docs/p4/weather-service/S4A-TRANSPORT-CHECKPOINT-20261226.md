# W-S4a 合成 HTTP 入口及原子签名授权 · 初次保全

父方案 `cacece19c51d36f30b61511234870de4dd89f209`，产品基线 S2 `64ec379dda27cb5cc1e1293fa96adf23a05dc9ea`。**仅 broker 的 cfg(test) 模块、合成数据；无实际监听/HTTP/TLS、供应商、真实 Key、用户身份、档案、费用或产品入口。** 生产源码只把现有 authorize_fixture 的原 transaction closure 抽为同一内部 helper，原规则未更改。新增 ring 0.17.14 仅 dev-dependency，沿用 HealthDesk 已锁定基元。Cargo.lock 仅新增14个依赖项，不打开生产加密路由。冻结C wire-v1不变。

实际 Rust/Cargo 1.101.0，本地独立缓存工作区：14个S2 broker文件逐Git blob重建。初次依赖从官方 crates.io 获取（不是供应商请求）。RED `cargo test --lib broker::transport_fixture --no-run`，实际 exit101，缺 `src/transport_fixture.rs`；GREEN `cargo test --locked --offline --lib broker::transport_fixture`，exit0，**8/8**、0 failed/ignored/filtered，0.04s。原始日志SHA256 RED `c5eecf5b100a9e31b3afaf30ea5a2fb8146bac6aee56e37297817dbf692d974b`、GREEN `76e1919777e6e40f5002f02dd275abe0517e5524d308ac1732ddfbed34cd00e0`。

实际覆盖：
- 固定GET capabilities（synthetic=true、runtime/actualAuthorization=false）、POST query、POST cancel；未知URL/path/method、body>4096、重复/未许可header拒；query仅返回**测试内Admission**，不伪装HTTP天气数据/真实transport。
- 合成临时Ed25519私钥签发、错key、原始JSON重排/空白（typed digest相等）拒、错城市、exact method/path/domain、一期服务authority epoch。
- 同一个实际SQLite BEGIN IMMEDIATE/savepoint，核验当前注册安装、公钥/代次、policy generation、raw/typed digest、requestId/权威issued/expiry/nonce后，原子消耗transport proof与现有authorized_nonce；SQL trigger制造插入失败时spent回滚、无grant/预算。授权成功再走原broker admission预算，不另建第二权威。
- 两个独立Broker连接的线程竞争同transport nonce仅一胜；不能称不同进程或真实网络实例。现有reserve/consume四窗口、无第二SendTicket、unknown保持消耗，旧proof拒绝。
- 精确30s过期和clock回拨拒；install撤权阻断已有等待者实际begin_send且保留预留；cancel签名单独path、已到期/时钟失效仍做精确下行撤权、重复取消安全；cancel不发实际网络。本fixture cancel签名使用**原始v1查询body+nonce**，只固定负操作，最终正式cancel DTO/注册合同另案。
- 保留真实风险：已有 `begin_send` 之后实际字节写的final fence、`complete` 后response delivery CAS/真实writer、跨实例负写未知/整体权威快照恢复、真实服务身份及供应商硬停付未实现；真实部署无许可即保持 S2 closed。S4a 尚未完整 broker regression 或格式复核，所有生产/WA实际通过数不变。当时预计原47 + 新8合计55；后续实际结果见下。

## 格式化与完整独立回归

在按不可变S2文件及 checkpoint 精确重建的仓库布局，实际 Rust 1.101.0 / Cargo，官方 rustfmt 1.12.0-stable（同一rustc commit 4fe83d837，官方归档SHA256验收匹配）：
- `cargo test --locked --offline --manifest-path services/weather-broker/Cargo.toml`：实际 **55/55**（8新 + 26 broker + 11 clock/revocation + 7 S0真实跨语言native contract + 3 S1实际nativeRuntime/合成Broker），0 failed/ignored。
- `cargo check --locked --offline --release` exit0，生产构建未编译 `cfg(test)` transport/real proof fixture，未配置正式listener或实际服务。
- C `node --test docs/p4/weather-service/check-fixtures.test.mjs` **21/21**，validator exit0；原 wire SHA256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94` 不变，原36 WA（22synthetic-ready/14notRun）实际执行0。
- 定向 rustfmt 只格式化 src/broker.rs、transport_fixture.rs、transport_fixture_tests.rs；全crate `cargo fmt --check` exit0。格式后同锁全量 **55/55**、Release检查 exit0，无失败/忽略。其它原始broker文件/锁均相同。

本机实际日志 SHA256：
- `full-broker.log`: `e4b733cb55a5c531486296e9efe8d1c34f3efa6138cc3cb5e170788820e40506`
- `release-broker.log`: `6c31e9de04e13602e6ef9fa7f5b9724ec522c7e82f33906b309d642ba1fcbdfd`
- `c-test.log`: `db1aae8f63325d636d755890902428c43d37f502a3d556fcfe603f6410029cef`
- `c-validator.log`: `d62d489560c38d499dc7677a6aa99a2e17c7669a93848e43739d436fc7467e73`
- `fmt-broker.log`: `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`
- `full-formatted-broker.log`: `3f7ab09602e5b3cbeaf6a9cfe2d884c3c389db0818135c255048c26b6c448c98`
- `release-formatted-broker.log`: `7b62eb2f5adf0bd7e1e16f77b6b3e57afde3ff21a7a45903be440fc93e371804`

本批关闭条件是**无socket的合成HTTP语义、真实临时签名及同权威一次核销**；严格 query授权后才内部Admission，尚无HTTP成功天气body/真实签名capabilities、真实sender/response writer fence、安装身份/运营控制面及真实TLS。下一批 S4a-3 需要故障窗和最终发送/交付CAS；单实例/整库回滚防护为正式运行阻断，真实账户与计费、供应商权益/硬停付、S2/Windows真实本体验收一律未开启。此次不运行远端CI、不合main、不改其它候选或真实W12。原始失败和成功测试均独立保留。