# W-S4c · 私有运营控制面与逐源策略：暂停交接（UNVERIFIED，2026-12-26）

用户在本阶段开始后明确暂停 Dot 天气开发，准备转交本机 Codex。**本分支只有方案及未编译测试草稿；没有 S4c 实现、没有实际 RED/GREEN、没有新通过或生产许可。** 产品源码继续保持已验 S4b 基线 `761f01548be48ce10112edd57c3855d1329f987b` / tree `8b8209f95c8b9c4640812b4deeb0bf64c118b092`。[S4b 验收证据](S4B-NATIVE-TLS-INTEGRATION-20261226.md) 18/18 回环、90/90 Broker、C21/21。独立草稿 [operator_tests.rs.txt](evidence/s4c-operator-tests.UNVERIFIED.rs.txt) **不得直接视为可编译测试**，未纳入 Cargo build。已停止所有本批执行，不改主线、现有 S4b、Windows、日用安装或真实供应商。

## 1. 实际已核对及当前边界

- 已从精确基线逐 blob 核验读取 [AGENTS](../../../AGENTS.md)、[项目进度](../../../PROGRESS.md)、[P4进度](../PROGRESS.md)、[应用级决策](../28-E2天气应用级服务账户与气象代理改造方案.md)、[S0c 25产品目录](policy-v1.json)、[S0c复审](design-review-v1.md)、[S4计划](S4-BROKER-TRANSPORT-PLAN-20261226.md) 与 [私有范围](w12-transfer-review-v1.md)，并恢复31个相关源码/夹具，Git blob 全部匹配。
- 用户已确认每供应商由 HealthDesk 运营方统一单一应用身份、终端无需供应商 Key，禁止自动付费及绕额度；并确认私人加密家庭备份/有授权接收人跨本地账号恢复、持续署名、不公开再分发的目标。用户14:00说明已取得许可，按既有 S0c 记录保留其说明，不能代替逐供应商适用产品、计划、地区、免费硬停付和留存/授权恢复/派生输出等独立证据。无权将该说明推成五家全部商用免费或批量原始分发批准。
- 现目录5×5=25、15种候选源产品组合，真实生产允许0、WA36实际执行0。QWeather current/hourly24/daily7/airCurrent；VC current/hourly24/daily7；WeatherAPI 仅forecast3；MET current/hourly24/daily7；Open-Meteo current/hourly24/daily7/airCurrent，现 hosted personal 非商用模式明确否决。全部 real provider 运行仍关闭；合成合同 current 不能冒充其它产品。
- 本轮云重置，恢复 Rust/Cargo 1.101.0 后尝试 exact 基线 `cargo test --locked --offline --manifest-path services/weather-broker/Cargo.toml` exit101（离线 registry 缺 tempfile，非源码断言）。后续仅请求官方锁定 Rust 依赖，日志只有 `Updating crates.io index`，收到停止指令后 Ctrl-C exit130。未运行新测试、未访问天气供应商、未接触生产密钥或任何健康数据。

## 2. 本机Codex接手：推荐最小实施批次（待正式执行）

较优路线不是另建每实例账本、独立控制面DB与现账本异步双写，而是在 **同一个独立 HDWB SQLite 权威**中以测试模式建立 `fixture_operator_*`，复用原 IMMEDIATE + savepoint、时钟高水位、原四窗口与缓存/nonce/dispatch，保持生产闭锁。

### A. 测试入口与受控 schema

1. 先确认本机工作树 clean、最新目标候选基线 `761f015` 及本 docs-only branch，严格不改 main/其它候选，不移动日用版。完整基线回归后，审查草稿9个 tests 含字段/签名/固定枚举，再由 Codex将 **测试草稿**复制到 `services/weather-broker/src/operator_tests.rs`、增加 `#[cfg(test)] mod operator` 及预期失败证明；当前故意未提交 module 注册或实现。
2. `OperatorFixture::initialize` 仅能对全新空 HDWB 合成库显式初始化（无 fixture_policy、nonce、dispatch、normalized/cache、budget）；独立 managed schema版本（建议2），`fixture_operator_meta/current/audit` 三表、检查完全布局，拒旧库隐式迁移。原 schema1 行为保留；检测受控表的版本降级/残缺 fail-closed。任何正常非测试编译拒绝 managed schema。真实全 DB 回滚、跨主机权威和账本丢失仍需独立单调锚、停 egress；不能宣称已解决。
3. 默认全部 deny。只为 synthetic current 给两个窄正控（QWeather Request、VC Record，参数为 **合成计量样本而非供应商真实计费声明**）。目录映射与现 S0c 25产品/15候选严格一致；仅返回 fixed symbolic endpoint ID，绝无 URL/代理。QWeather 实际项目Host待供应商审，MET应用标识、WeatherAPI三日、Open-Meteo合规计划/自托管不自动开放。

### B. 合成策略结构（测试草稿接口暂定）

- `ApprovedPolicy` 严格有限 JSON（例如16KiB、deny_unknown_fields、重复字段拒绝）：provider+product、fixed catalog endpoint id、已知区域/公共城市（仅深圳/北京、不可GPS/任意地址）、固定唯一 synthetic application account_ref、只含类型与generation的 credential metadata（无Key/任意 Host/真实用户名/客户端设备ID/成员ID）。`SecretStore` 只设计 future opaque versioned interface，不读取真实Key；本批**不创建**外部证据/账号、费用/控制台/secret store。真实服务端密钥/KMS、身份校验和获取/轮换仍是后续独立边界。
- 明确 synthetic 商业且零超额计划、terms/license revision、source evidence digest、有效期、署名/TTL；缺失/过期/未知/非商用一律 deny。许可证证据只是 synthetic digest 形状，不自证供应商合同。固定 `fixture-license-` + policy revision，现 synthetic attribution 和 TTL≤900s/观测1800s规则不变。非当前输出不修改现有 frozen wire。
- 独立 capability：display、operational_cache、archive_new、retain_existing、private_backup、authorized_family_restore、derived_export、raw_redistribution。allow 必须各自显式证据；unknown只关闭相关能力，若display未知则无发送；cache未知可仅显示且不缓存。家庭跨账号恢复须独立许可并保留基本privateBackup/retain规则，不能从用户产品方向推导。原始公开批量分发恒拒，未获许可不新增W12、不输出，已存旧档案不删除且显式 healthOnly 核心备份仍独立。此结构**只是配置证据**，不接真实 W12 archive/restore rights 或产品入口。
- 计量保守：明确供应商计划的成本单位、计费日/月及固定时区（首轮仅 synthetic UTC）、app-wide 与 product caps、单次 worst_cost 正值、上游可验证免费硬停付证据、paid_fallback=false。QWeather synthetic Request=1、VC synthetic Record=3 展示两种单位，同源所有安装共享且固定 account_ref。实际供应商真实 cost unit/window/plan 需书面独立确认。未知/不一致禁止开始发送，绝不靠切 Key 或新账号重置用量。

### C. 原子集成及保守恢复（设计，未实施）

- [broker.rs](../../../services/weather-broker/src/broker.rs) `policy` 是原 authorize/admit/final gates 统一检查路径；建议提取 raw_policy、install_policy_tx、revoke_policy_tx 内部 helper，managed 路径每次正操作核对 `fixture_operator_current` 的完整 typed config、digest、审计当前generation、状态及对应原 `fixture_policy` 逐字段投影；旧 fixture API 在 managed schema 不得绕过安装。不要把两次公开事务串接冒称原子权威。
- 应用一个新 policy revision/credential generation 时，同一 IMMEDIATE/savepoint 中 CAS 期望旧 generation，固定账户与单位、独立旧revision墓碑，生成实际原 `FixturePolicy`，更新 control metadata/audit，旧授权 `authorized_nonce` （及存在的 `fixture_transport_grant`）精确取消，原缓存删，原四窗口预留/已消费、已完成/unknown dispatch/回执不变。旧载荷与旧许可不可读、不可复活。策略换代/凭据轮换不是新计费窗口。若当前计费窗口存在未解决 pending/consumed/unknown，推荐最保守阻止正向换代复开；不自动 refund/retry，负向 stop 仍立即可尝试；真实核对或权威窗口复开另设计。
- 撤权走原 `negative_transaction` 同库 CAS，不受无钟/回拨阻挡；原有效状态、metadata/audit、nonce及cache在一笔 transaction，已过 gate 的真实/合成发送不可召回。若负写 SQL 失败，不能声称撤权成功；原 Broker实例/clone本地 latch 闭锁，不代表独立实例或重启已全局停；需要权威读回或独立运营 stop。
- 拟加实际 SQLite SQL trigger 派生故障/事务回滚，独立连接/进程期望 generation 竞争，旧 cache/nonce、unknown和四窗预算、凭据和策略换代、负时钟、重开与降级拒绝。原S4a/S4a3/S4b一切真实 fixture 正负控及 C golden 继续复跑、不改生产 registry、native owner 或冻结 wire。

## 3. 草稿及交接验收

9项未编译草稿：25对目录/default deny/旧fixture绕过；不同计量单位/共享账号预算；无证据/错route/region/plan/成本/凭据/redistribution/重复字段；独立家庭备份/恢复与缓存权；换代旧缓存及nonce；缺钟撤权/unknown/重启；两独立连接CAS和直接stop；SQL trigger原子回滚/负写失败；stored projection篡改/schema降级。

先由本机 Codex 按实际代码审查草稿语法/接口，拆小批 RED/GREEN，真实SQLite测试，原Broker90+新增、原 C21+validator、Release/fmt核验，再独立审查/留存日志、按用户要求推进。不要启动真实供应商账号注册/付款、发送或部署；不得用终端Key、IP/健康身份或宽松时间替代实际许可。生产恢复、签发、运维责任及合同另请用户批准。**当前仅暂停交接，不声称 S4c 完成。**
