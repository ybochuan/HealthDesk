# W-S4a 合成 HTTP 入口及原子签名授权 · 初次保全

父方案 `cacece19c51d36f30b61511234870de4dd89f209`，产品基线 S2 `64ec379dda27cb5cc1e1293fa96adf23a05dc9ea`。**仅 broker 的 cfg(test) 模块、合成数据；无实际监听/HTTP/TLS、供应商、真实 Key、用户身份、档案、费用或产品入口。** 生产源码只把现有 authorize_fixture 的原 transaction closure 抽为同一内部 helper，原规则未更改。新增 ring 0.17.14 仅 dev-dependency，沿用 HealthDesk 已锁定基元。Cargo.lock 仅新增14个依赖项，不打开生产加密路由。冻结C wire-v1不变。

实际 Rust/Cargo 1.101.0，本地独立缓存工作区：14个S2 broker文件逐Git blob重建。初次依赖从官方 crates.io 获取（不是供应商请求）。RED `cargo test --lib broker::transport_fixture --no-run`，实际 exit101，缺 `src/transport_fixture.rs`；GREEN `cargo test --locked --offline --lib broker::transport_fixture`，exit0，**8/8**、0 failed/ignored/filtered，0.04s。原始日志SHA256 RED `c5eecf5b100a9e31b3afaf30ea5a2fb8146bac6aee56e37297817dbf692d974b`、GREEN `76e1919777e6e40f5002f02dd275abe0517e5524d308ac1732ddfbed34cd00e0`。

实际覆盖：
- 固定GET capabilities（synthetic=true、runtime/actualAuthorization=false）、POST query、POST cancel；未知URL/path/method、body>4096、重复/未许可header拒；query仅返回**测试内Admission**，不伪装HTTP天气数据/真实transport。
- 合成临时Ed25519私钥签发、错key、原始JSON重排/空白（typed digest相等）拒、错城市、exact method/path/domain、一期服务authority epoch。
- 同一个实际SQLite BEGIN IMMEDIATE/savepoint，核验当前注册安装、公钥/代次、policy generation、raw/typed digest、requestId/权威issued/expiry/nonce后，原子消耗transport proof与现有authorized_nonce；SQL trigger制造插入失败时spent回滚、无grant/预算。授权成功再走原broker admission预算，不另建第二权威。
- 两个独立Broker连接的线程竞争同transport nonce仅一胜；不能称不同进程或真实网络实例。现有reserve/consume四窗口、无第二SendTicket、unknown保持消耗，旧proof拒绝。
- 精确30s过期和clock回拨拒；install撤权阻断已有等待者实际begin_send且保留预留；cancel签名单独path、已到期/时钟失效仍做精确下行撤权、重复取消安全；cancel不发实际网络。本fixture cancel签名使用**原始v1查询body+nonce**，只固定负操作，最终正式cancel DTO/注册合同另案。
- 保留真实风险：已有 `begin_send` 之后实际字节写的final fence、`complete` 后response delivery CAS/真实writer、跨实例负写未知/整体权威快照恢复、真实服务身份及供应商硬停付未实现；真实部署无许可即保持 S2 closed。S4a 尚未完整 broker regression 或格式复核，所有生产/WA实际通过数不变。下一步补完整57?项实际数量以实跑为准（原47 + 新8目标55），不预填结果。