# W-S4 · HealthDesk 应用级天气 Broker 传输、身份与运营控制专项实施计划

日期：2026-12-26。评审基线：封存 W-S2 `64ec379dda27cb5cc1e1293fa96adf23a05dc9ea`，tree `551c1852197c2c9f1320d0e4c7b010fd8744bced`。**设计/TDD 计划候选，非生产开放、真实许可、计费或 Windows 验收。** 用户要求每家供应商由 HealthDesk 运营方集中一套服务账户/身份，终端无需填写供应商 Host/Key，费用必须硬停。保持 S2 旧直连闭锁、S3 W12 独立；不启动真实外联、注册或付费，不接触真实本机档案、用户身份、现有供应商凭据。正式安装及 P5 手机采集、AI 自带 API Key、程序更新不在此批。

关联：[应用级方案](../28-E2天气应用级服务账户与气象代理改造方案.md)、[S0 复审](design-review-v1.md)、[S1 整合](S1-INTEGRATION-20261226.md)、[S2 封存](S2-INTEGRATION-20261226.md)、[W12 私有范围](w12-transfer-review-v1.md)、[WA 台账](acceptance-v1.json)。冻结 [wire-v1](fixtures/wire-v1.json) SHA256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94`；5×5=25 产品正式允许0，WA36实际执行0。不得用本批合成通过篡改原证据。

## 0. 推荐路线与首个最小批次

| 路线 | 优劣 | 决定 |
| --- | --- | --- |
| 各终端直连五源或轮换免费账户 | 每机独立额度、凭据泄漏及供应商条款冲突，不能实现应用总预算 | 否决，S2保持生产硬闭锁，不提供回退。 |
| 单个独立 Rust Broker + 唯一持久 SQL 权威 + 小型受控第一方 HTTPS | 复用现有原子预算、共享缓存、单飞、未知结果及严格契约，最小运行与部署复杂度；单写权威故障时宁可不可用 | **推荐**。首批不建立 HTTP listener，先离线验证 HTTP 语义及真实签名/持久核销；后续经批准选择受审标准 HTTP/TLS 库及独立运行容器。 |
| 多实例/多云/无状态函数 | 需要相同共享控制和预算权威、分布式栅栏与恢复，复杂度高且各实例独立 SQLite 会重复额度 | 暂缓。只有压力与故障证明需要时，另审 PostgreSQL/其他事务权威迁移，不并行双账本。 |

首批 **S4a** 仅 `services/weather-broker` 独立离线 fixture 路由处理、合成预置安装公钥、签名/一次 nonce 与同一个 SQLite 权威；固定 current + 两公共城市 + 合成样例，不编译进应用可达的生产 owner、不增加大众代理入口。有界内存请求/响应模拟 HTTP（method/path/headers/body/status），不使用 TCP、真实 DNS、TLS 连接、Key 和供应商 API。采用现有 Rust 类型、serde、sha2、rusqlite；加密实测可复用项目已锁定 ring 0.17.14 的 Ed25519 基元，测试密钥临时生成，若独立 lock 依赖无法取得则如实记录而非用伪签名替代。先 source-only 合同，生产工厂明确 Disabled/Unavailable。S4b/c/d 以后分别落实受审 HTTPS/native、运营与供应商、真实验收。

## 1. 现有源码盘点和必须补齐的接口

| 实际源码/定位 | 当前实际可复用 | S4 缺口或警戒 |
| --- | --- | --- |
| [broker.rs:74–99](../../../services/weather-broker/src/broker.rs#L74-L99)；[budget.rs:47–113](../../../services/weather-broker/src/budget.rs#L47-L113) | 专用 HDWB SQLite、FULL/IMMEDIATE；account×daily/monthly + product×daily/monthly 四窗口同时 reserve/consume；pending/consumed/unknown/done；nonce、规范缓存。 | 同一供应商仅一生产账户，预算键不因密钥/政策版本/安装/重试变化；现仅 UTC synthetic，实际计费时区/单位/窗口未核。单一真权威、恢复与难以确认的写入必须停，不能每进程本地扣账。 |
| [broker.rs:268–352](../../../services/weather-broker/src/broker.rs#L268-L352) | schema/application_id、时钟 durable high-water、savepoint 保留失败时可信观测。 | 当前 `open` 可初始化空文件，实际部署必须显式 provision/open-existing 不自动创造遗失账本；整体回滚会重置额度/nonce，SQL内时钟不能证明独立防回滚。 |
| [broker.rs:354–405](../../../services/weather-broker/src/broker.rs#L354-L405) | cancel/revoke/unknown 无须正向时钟、同 SQLite 事务负写；clone shared latch。 | 失败 latch 仅同一实例/clone；跨进程及重启须持久确认或独立运营 egress kill。正向恢复不得只重开服务或恢复旧备份。 |
| [broker.rs:407–460](../../../services/weather-broker/src/broker.rs#L407-L460) | 仅 fixture policy revision 单用；`authorize_fixture` 把 identity + typed request digest + generation + expiry 写入 nonce，32/min。 | `fixture-install-*` 字符串不是身份；生产不能直接暴露 `authorize_fixture`、由HTTP body/header 自报安装身份、签发任意策略。需要预登记 key/授权、独立 transport nonce、同一权威事务核验/核销，不接受外部异步判断当作原子许可。 |
| [contract.rs:100–180](../../../services/weather-broker/src/contract.rs#L100-L180) | 4 KiB，7个严格字段、schema1/current、未知/重复/非法类型拒绝；ErrorEnvelope 只安全码与有效 requestId，null 强制 contract_invalid。 | typed JSON digest 有意忽略 whitespace/order（第153行）；用于业务幂等，不等于实际 HTTP 原始字节签名。两者同时绑定；不得改变冻结 wire-v1 或把重复字段先经 Value 解析吞掉。 |
| [broker.rs:464–559](../../../services/weather-broker/src/broker.rs#L464-L559) | 精确 grant/revision、cache/flight lookup，同粒度合并；`begin_send` atomically consume reserved, non-Clone ticket。 | `begin_send` 后到真实网络写之间存在间隔。增加最后权威发送栅栏，撤销先提交不得发送；consume 已发生仍不退款。不得把 ticket 暴露 HTTP 或 serialized job 重新铸造。 |
| [broker.rs:564–617](../../../services/weather-broker/src/broker.rs#L564-L617) | complete 重查 policy/active waiter/deadline，规范缓存/无缓存单次结果，失败 commit unknown；cancel 无退款。 | 已消费 ticket 移入 complete；外层失钟/DB失败可能尚未转 unknown，只能保守视作已消费/不确定，不重发。明确 durable dispatch 核心元数据、受控负向 reconciliation 及独立最终 delivery CAS（裸 Success 非可重放交付凭据）。 |
| [adapter.rs:33–113](../../../services/weather-broker/src/adapter.rs#L33-L113)、[125–196](../../../services/weather-broker/src/adapter.rs#L125-L196) | fixture-only 策略、整数最坏成本、UTC、TTL、两城、Current 固定；规范来源、nullable值、失效时钟。 | 不是生产 entitlement/provider adapter。当前 broker温度范围[-100,100]（143行）、native v1 [-150,150]（[service_contract.rs:467](../../../p1/core/src/p4_weather/service_contract.rs#L467)）；S4a有效服务输出取更严格交集，不回写 v1 golden，另立跨边负控/受审规则。 |
| [service_contract.rs:9–26](../../../p1/core/src/p4_weather/service_contract.rs#L9-L26)、[341–394](../../../p1/core/src/p4_weather/service_contract.rs#L341-L394)、[415–501](../../../p1/core/src/p4_weather/service_contract.rs#L415-L501) | native FirstPartyRoute 固定 GET capabilities/POST query；严格原始 bytes、双时钟、独立短一次 Pending；固定源/署名/许可/expiry。 | 实际 origin 未配置、规则只在fixture铸造。HTTP status与body/认证回执先验证，再进 `Client.complete`；签名须绑定实际不可变响应 bytes；capability不得伪造成可用或作为授予。 |
| [service_runtime.rs:19–27](../../../p1/core/src/p4_weather/service_runtime.rs#L19-L27)、[439–605](../../../p1/core/src/p4_weather/service_runtime.rs#L439-L605) | native Scope 含本地 account/principal/member/installation、原生 guard、单槽 prepare/start/take/validate/finish/validate_delivery/cancel；仅 cfg(test) 可铸 fixture，真实 prepare Disabled。 | Scope绝不序列化到网关；真实 owner 必须在 Accounts 锁内读取/同代次检查，释放锁再网络I/O，final IPC/renderer generation 和 OS事件栅栏另验。不得把 mutex 称为外部 OS/网络原子屏障。 |
| [service_owner.rs](../../../p1/core/src/p4_weather/service_owner.rs)、[weather_access.rs](../../../p1/core/src/weather_access.rs)、[weather-service-route.ts](../../../p1/web/src/weather-service-route.ts) | native capabilities实际固定disabled/全false/空数组，旧直连编译固定共享模式，UI独立closed-only parser。 | 保持现状不改实际入口；未来远端能力消息与本地closed-only DTO分离，只有原生权限和实际部署都通过才投影UI，不由远端 capabilities 或 renderer 打开。 |
| [network_policy/transport.rs](../../../p1/core/src/network_policy/transport.rs)、[wire.rs](../../../p1/core/src/network_policy/wire.rs)、[core Cargo.toml](../../../p1/core/Cargo.toml) | 现有受控单请求、TLS/证书/有界 codec、无重试/redirect、取消与最晚实际 gate 的经验，ring/rustls/zeroize 有锁定版本。 | 不解除旧 `require_legacy_weather_access`、不直接复活旧 supplier endpoint，不将旧 AI/天气 permission 扩为新用途。新第一方 native adapter 审查单独入口；服务端不导入整个 Tauri/core/vault/Accounts。纯来源解析规则与数据夹具可移植独立包，不能复用旧实际发送或安装-local额度。 |

现阶段源码明确：`services/weather-broker/Cargo.toml` 无 HTTP server/client 依赖、无真实 credential provider。旧服务端、真实 Windows 位置、S3 W12范围化备份不得被当作 HTTP 相连证据。

## 2. 数据流与权限模型

```text
本机 UI（无服务或供应商 secret） -> native明确公共城市/产品/来源/联网用途
    -> 原生短期guard + service-only安装身份（独立随机密钥/ID，不是本机账户）
      -> 固定第一方 TLS 1.3（仅核准受众和路径）
        -> ingress limits / 严格wire / proof + one-use grant CAS
           -> 全应用唯一SQL authority: provider policies / identity+nonce / budget / flight / cache / final publication
           -> 只读规范结果或唯一持久 consumed SendTicket
           -> 独立固定 provider adapter / bounded egress（服务器密钥）
           -> 上游；规范值/来源/署名/严格expiry -> 权威缓存/交付
     <- 验证TLS+受众、签发代次、响应绑定、原生guard、最终IPC
本地 W12/健康档案只经另一次本机合法封存/备份许可；完全不连接Broker数据库。
```

三个不同的授权面：

1. **运营授权**：operator经审计的实际书面依据、产品/地域/用途、期限、计量、硬停付、密钥版本、来源投影权利。服务启停、轮换和限额变更是独立私有控制面，不与 query endpoint 同网权限。任何 metadata/试验fixture/控制面请求的用户文本不能授真实许可。
2. **服务入口**：受控试用分发的一次 enrollment 许可、随机 service-install ID 与公钥（不同安装生成，服务端只收窄用途标识）。不提交姓名、手机号、邮箱、登录账号、成员ID、系统设备指纹、精确位置、设备硬件序列。公钥 possession 证明安装凭据持有人，不证明真实自然人或不可复制硬件。禁止用 IP、健康记录或设备指纹作为用户识别/家庭关联/授权依据；无需用户手填供应商或服务 Key。首批合成公钥预置在隔离测试控制面，不实现真实注册路由。生产 enrollment 发放/设备受保护密钥库/防刷/轮换及控制面认证需要独立授权和真实验收。
3. **本机逐次目的授权**：联网总暂停/天气开关/前台当前身份/确认公共城市、来源、产品、第一方目的/发送字段。native绑定当前 member/session generation、consentRev 与固定 route；本地上下文不外发。锁定、切人、休眠、关闭、退出即本机失效；已经发出的字节或已由 Broker 准许交付的响应不能召回。禁止后台静默授权、定时重试或自动换源。

服务端短期许可不替代本机真实成员授权；服务端仅看到随机安装级主体和公共城市。匿名注册即使被滥用也不得突破唯一账户预算；但会影响服务可用性，需要全局入口并发、受控分发及短期速率门。服务不能成为通用公共下载接口。

## 3. S4a HTTP 语义与签名——不修改 wire-v1

### 3.1 路由与大小

真实目标待批准，文档示例固定 `https://weather.healthdesk.invalid` 不可解析/不使用。无 socket 的 fixture router 接收已结构化 method、path、header pairs、raw body；不自己实现 HTTP framing/TLS，也拒绝 caller supplied authority/host。只有：

| 路由 | 请求 | 响应/说明 |
| --- | --- | --- |
| GET /v1/weather/capabilities | 空body、禁止query/fragment/cookie；受控合成环境可查固定纯公共可用性 | 返回精确 per(provider,product,city) 策略组合，而不是独立数组笛卡尔积；fixture明确synthetic，真实默认disabled/无可用产品。现有 native local capabilities DTO 不是远端 schema。S4a 只合成 mode 与固定目录、规则/许可版本、expiry、各权利，未知/unsupported 关闭。 |
| POST /v1/weather/query | 仅现有4KiB v1 JSON，exact Content-Type application/json、identity content encoding；短期服务授权+原始 bytes PoP 在独立传输层 | 成功固定wire-v1≤64KiB；错误固定 ErrorEnvelope。不接受真实 Key/Host、地址、坐标、日期范围、用户、历史/air/forecast/alerts 等。 |
| POST /v1/weather/cancel | 拟新增独立负操作路径，初期仅合成测试；不改变 Query 的七字段 | 限已核验同一安装、精确原 requestId、epoch/generation及原 grant摘要；只负向撤，不返回内容或新授权。重复确认为已撤可安全读回，未确认不宣称成功；本机取消不等待远端。若本机已关闭网络，不发取消网络包，服务许可固定到期和后台 stop 覆盖。 |

初期不提供 public enrollment、status proxy、通用 provider、批量查询、认证健康接口、公开原件/下载或后台管理 HTTP 路由。首批 fixture 授权通过受信本地 test harness；S4b设计受控服务端签发一次 challenge 的独立 enrollment/session 协议。最大头部 16KiB、64 headers、每 header固定长度、总请求4KiB、当前响应64KiB、绝不自动解压客户端请求；真实框架须拒绝冲突 Content-Length/Transfer-Encoding、重复鉴权头/Host、非法 header whitespace、smuggling、multipart、URL绝对形式、双重路径编码及代理注入，不手写解析器。上游 gzip 只在逐产品批准并固定双限字节+解压时间时允许。远端 caps 不可配置任意 source URL。

### 3.2 传输授权冻结建议（v1 auth envelope，与天气 wire-v1 分版本）

最小合成实现不需要额外登录/网页：控制 fixture 预登记一把新临时 Ed25519公钥与安装级许可，权威库签发一次短 gate context，经独立 fixture 通道交 native/test signer。**本协议是待实证的受控产品 profile，不冒称 OAuth/DPoP 全标准实现。** 正式 HTTP 使用已有成熟 structured-field/HTTP message signature 解析库评估 [RFC 9421](https://www.rfc-editor.org/rfc/rfc9421.html) 及 [RFC 9530 Content-Digest](https://www.rfc-editor.org/rfc/rfc9530.html)，不要手写通用 HTTP签名 parser；[RFC 9449](https://www.rfc-editor.org/rfc/rfc9449.html) 的 sender-constrained token/nonce 观念可复用，DPoP自身不承诺body绑定，必须独立覆盖原始bytes。

合成 profile 固定域 `healthdesk.weather.transport.v1.fixture`（正式不同域，不兼容 fixture）。规范签名字节使用共享固定顺序、严格类型 tuple/长度前缀，Ed25519 签验，拒未知字段、额外算法、重复组件；不能凭 `serde_json::to_value` 后再自报hash。签名至少绑定：

```text
profile, issuer/audience (pinned, synthetic .invalid), deployment_epoch,
method, exact route path, content-type, raw_body_sha256,
service_install_id (opaque, random), key_id/key_generation, access_grant_id,
policy_revision/generation, transport_nonce (server-issued one-use),
issued_at, expires_at, requestId (from parsed body), typed_query_digest
```

令牌/授权 opaque 短期（最多120 s且不超运营许可、本机许可）；server challenge ≤30 s 且取所有相关期限最小（S4a统一合成权威钟），只允许一次原始签名消费，不能以客户端 Date.now 定义服务窗口。native 本机单次许可现有60,000ms及单调 clock，不延长。署名/strategy/subject/key/epoch 均来自已登记上下文，不能从 untrusted packet自己推导期望；proof签名是原始 bytes 防篡改而不是隐藏provider secret。域、受众、method/path、digest、key/epoch、nonce、过期签名任一错误拒绝且不 reserve。所有字段边界需 fixture 测试，不把任意公网 header 当可信身份；反向代理不可重写 authority/path/原body，外部已授权身份头在入口剥离后由真正受控连接产生。

关键区分：

- `requestId` 是原 wire 业务去重 ID：现有 Broker typed digest使语义相同 JSON whitespace/order等价。原始 bytes digest + transport_nonce 则证明本次具体报文，不允许复制签名重放或替换 JSON 序列化。合法另一次明确的同ID读取若曾授权、同语义/范围/代次且未过期，只能在新独立 proof下读已完成有效许可缓存，绝无第二 provider SendTicket。S4a不开放自动恢复请求；未知 send/finish 不生成新 nonce 自动重试。缓存否时不重放已返回payload。
- 服务端同一主权威账本 `BEGIN IMMEDIATE` 校验当前 service install/key generation、授权范围、policy gate、原始+typed digest、未消费challenge；**签名校验和数据库核销不可被异步外部状态插空**。简化初期同步验签放进短事务；后期若验签在事务外，事务必须CAS核对完整公钥指纹、授权、策略代次、nonce摘要和 expiry快照。核销和建立 `authorized_nonce` 同事务（提取现有 `authorize_fixture` 内部 SQL，不调用两个独立私有库/两个不受护事务伪装原子）；正向开启需要权威确认，不盲补发。
- `provider_dispatch` 中 reserve/consume沿用现有唯一SQLite CAS，不另有 sidecar“额度数据库”。transport nonce table与授权/预算属**同一真权威**。token 不携带授权之外的健康/身份信息，不在日志、URL、聊天或源代码中记录。fixture签名不能用于正式生产，服务实例不允许凭静态客户端字符串自行登记其他用户。
- Native 签验最终响应（TLS与确定来源，若跨TLS边界/未来签名profile则独立 issuer，绑定 requestId、raw request digest、response bytes digest、policy/generation/expiry/status），然后严格 `Client.complete`，在现有 guard 和最终交付代次消费。响应 header/status 不匹配 body/frozen request即拒；错误回执也受撤权。不得以远端返回“allow”绕过本地总暂停。

## 4. 权威数据库与收据

复用已有 HDWB 事务；S4a 不改变正式 DB schema 或兼容已有真实状态，所有测试专用临时 DB（新增独立 schema版本/fixture namespace，如果共享同一个合成 DB必须有明确初始化步骤、旧schema显式拒绝）。建议最小的内部扩展：
- `service_install`：随机 install_id、pub_key/fingerprint、key_generation、service_epoch、state；只 fixture 预登记。未来范围建立/撤权由独立可审计运营控制，不接受客户端自报。
- `transport_grant`：install/generation、grantId、method/path、raw body digest、typed query digest、requestId、provider政策代次、challenge nonce、issued/expiry、state issued/spent/denied；主键一次性且有界。授权范围明确只有 public-weather-display/current/固定城市。认证成功不自动授其他产品。
- `authorized_nonce` 和 `provider_dispatch` 继续为业务授权/实际预算的唯一来源；不可导出 service-install 映射，也不创建健康数据。
- `delivery_receipt`：仅权威操作状态（id、grant/dispatch、响应摘要、epoch/generation、expiry、状态）与最终核验；不保存额外原始响应或个人数据。生产规划让重复请求只读安全状态，不二次实际交付；当前 v1 同 nonce有效缓存读取只限明确独立证明和仍授权。初期不公开 status 查询。

事务次序和故障注入位置：
1. 严格解析/限流/证据验证后，主库时钟观测/nonce核销+授权记录原子提交。拒绝/超时未确认禁止自动重新签发原操作；当前主库精确状态可读才协调。
2. `admit` 复验服务身份、当前授权和策略，缓存命中不扣上游、不续TTL、仍服务限流；未命中当前 scope key（provider/product/city目录版本/purpose/单位/字段/策略代次/original billing day）。等待者分别授权；不共享凭据。
3. `begin_send` 原子 consume四窗口预留；**实际发字节前**，只有唯一 non-Clone SendTicket 在受控出口获取最后发送栅栏，核对当前主库 revoke/lease/epoch/期限/账户预算/adapter credentials版本。撤权先于最后 gate 则零上游请求（已经consume仍保持消耗）；gate先提交即已准许一次在途，随后撤权不能承诺物理召回。任何误差/不确定不重发或退款。S4a用 fake one-shot sender计数并注入撤权；不把SQLite CAS误称与真实 socket 写原子。真实单实例必须同步关闭发出路径，分布式另验 fencing和 egress ACL。
4. 响应规范化成功后同权威事务 `complete`；失败/失钟/进程崩溃后 durable consumed/unknown 不复活。complete丢句柄后的未知记录交受控只减权 reconciliation 按 dispatch身份/代次、安全元数据改unknown（不搜索真实供应商日志作自动重试）；无已确认退款路径。
5. 交付前再取本次授权/策略/expiry、原始响应digest、是否已发布，CAS一次性 grant/delivery状态，撤权先则无内容；已准许在途无法召回。HTTP边缘与DB不共享物理事务，真实writer fence单独验收。Native 仍验证当前局部会话/最终IPC；不因Broker成功而写W12历史。

**恢复**：本机清理/重装/密钥轮换、改策略、进程重启不重置供应商窗口；完整旧 HDWB DB 恢复可令预算/nonce/时钟回滚，当前无独立信任根证明。生产第一次初始化只经运营控制面，运行时必须open-existing并核对外部受控当前 ledger epoch/head/官方实际额度；DB遗失、缺表、校验失败、回滚、负写未知时外部 egress kill/服务 hard-stop，停止而非重新初始化空账本。恢复需独立不能随同备份回滚的运营额度依据或权威日志/epoch，核对实际 supplier 使用、保守记所有未知项消耗、新代次永久失效全部旧permit/cache，明确运营签核。两个异步写入不等于原子；即使未回滚账本上的合成多实例测试通过，也不能称全面防回滚/分布式生产通过。S4a负控保存旧投影但不回滚权威；另用独立旧整库副本证明生产缺口，不触任何真实账本。

## 5. 供应商适配、配置与零额外计费

### 5.1 封闭适配器接口

S4a仅私有FixtureAdapter；后续生产另立 sealed adapter traits，不允许用户输入 URL、动态插件或通用请求：
```rust
// Proposal (source-only, no network).
struct ReviewedProviderPolicy { provider, product, directory_revision, account_scope,
    policy_revision, generation, lease, rights, cost_unit, billing_window, hard_cap, secret_slot }
struct PreparedProviderRequest { fixed_provider, fixed_product, public_city, max_body,
    worst_units, generation, permit_binding }
trait ProviderAdapter {
    fn prepare(&self, query: &ReviewedQuery, policy: &ReviewedProviderPolicy)
        -> Result<PreparedProviderRequest>;
    fn normalize(&self, frozen: &PreparedProviderRequest, received_at: AuthorityInstant,
                 bounded_body: BoundedBody) -> Result<NormalizedObservation>;
}
// Only gateway's private sender can take SendTicket + reviewed fixed plan +
// currently permitted SecretView. One-shot, no retries, no fallback and no
// arbitrary URL, HTTP method, path/query, host override or caller-provided Key.
```
实际发送 transport 与纯 parser 分离，测试可复用之前的 wire候选：
- [qweather_wire.rs](../../../p1/core/src/p4_weather/qweather_wire.rs)：专用Host语法及有界gzip不是实际Host所有权；[qweather_products.rs](../../../p1/core/src/p4_weather/qweather_products.rs) 和 qweather_v1纯来源校验；不复用旧实际 endpoint。
- [visual_crossing.rs](../../../p1/core/src/p4_weather/visual_crossing.rs) 与 [record_cost.rs](../../../p1/core/src/p4_weather/visual_crossing/record_cost.rs)：日期自由、单城、cost evidence 只作为纯合同，不能用硬编码1冒充实际计划。
- [alternative_forecasts.rs](../../../p1/core/src/p4_weather/alternative_forecasts.rs) 纯 MET/WeatherAPI DTO，WeatherAPI 的敏感 query key 有独立 byte-writer [secret_wire.rs](../../../p1/core/src/network_policy/endpoint/weatherapi/secret_wire.rs)；移植有界、零化、拒echo语义而非复活旧本机 sender。
- [open_meteo.rs](../../../p1/core/src/p4_weather/open_meteo.rs) 及 open_meteo_air 纯规范转换，不能复活原个人非商用托管发送。
- 任何上游解析失败、来源时间/城市/单位/逐字段 attribution不符、原body异常或secret echo，均丢弃不缓存不返回；规范投影不复制 raw provider payload，不能伪造实际观测时间/健康解释。每家产品各自冻结 DTO和实际 cost测量，当前仅 fixture current；预报/空气/预警/历史另版本评审。MET 模型预报不能假冒实际观测，WeatherAPI 3日不能冒充7日；AQI标度不混，QWeather预警上下级关系/覆盖另验。

### 5.2 每家实际审批关口（基线 policy-v1 的已读证据，而非本轮重新授权）

| 供应商 | 单一运营身份方式 | 当前产品候选/真实开启必需条件 |
| --- | --- | --- |
| QWeather | 审核专用项目/固定经验证Host + 该项目支持的服务端key或受控JWT版本；服务器持有 | current/hourly24/daily7/airCurrent 在注册表 pending；预警独立。核套餐授权及每端点计量/硬停付、业务地域、专用Host所有权/TLS/gzip限制、署名/cache/archive/私有转移分别批准。 |
| Visual Crossing | 一个 HealthDesk 运营账户、固定 Timeline 投影、服务器Key；不得让最终用户分别注册 | current/hourly24/daily7 pending；按已核具体计划核 account级 request/record cost、最坏字段/日期范围、hard cap、单应用条款、持久可见署名及缓存和家庭加密恢复范围；基线公共指导1800/21600s不是已批准TTL。匿名fair-use、多个Key和代理转售都非额度方案。 |
| WeatherAPI | 一个运营项目Key（敏感URL query只允许封闭字节写，不让通用URL/log见到） | 仅 forecast3 pending，其余 deny；核免费计划实际硬停付、范围/天数/计量、署名/cache/留存/恢复；不能将forecast3适配器直接挂current v1。 |
| MET Norway | 供应商若不要求key，则用审核的单一运营应用标识/联系方式；不虚构账户 | current/hourly24/daily7 为待审核目录，不证明现况真实观测语义；核托管条件/forecast模型、请求限制/条件请求与缓存、许可署名、区域、实际允许的费用及数据保留。无法量化安全配额则关闭。 |
| Open-Meteo | 核准实际商业托管或另行批准自托管、运营密钥/模型授权依真实模式 | hosted free 非商业明确deny；current/hourly24/daily7/airCurrent pending商业模式。实际商业计划/自托管资源/费用、模型归属、API托管与数据权利分别核准；不默认使用旧免费候选。 |

用户确认集中服务/家庭授权私人使用/无额外计费方向；不能自动推出每家产品域、套餐、留存、转移及硬停付的当前书面合同。沿用 [policy-v1.json](policy-v1.json) 事实：25 productionEnabled=false；所有实际 plan/territory/terms/license/evidenceDigest/lease、verified hard cap、approved TTL 为空或false。运营控制面应逐产品核验官方现行服务及书面协议，保留允许公开的来源URL与审批证据 digest、review/expiry 日期，绝不记录私人邮件/真实Key。基线公开来源见 [design-review-v1](design-review-v1.md) 及 [应用级方案§5](../28-E2天气应用级服务账户与气象代理改造方案.md#5-供应商许可能力矩阵从书面依据到运行字段)。本轮未调用真实供应商 API，也不声称新许可。

服务器专用 SecretStore：只按已审核 provider + immutable credentialSlot/version 取密钥，服务进程最小权限、内存短时 zeroize，生产/测试隔离；运营配置仅 opaque ref + 审核过的固定 Host/计费账户引用、产品策略、地域、期限。禁 secret、真实URL query、header、raw provider body 进入 stdout、追踪、异常、诊断包、仓库、安装包、WebView/Tauri IPC或聊天；禁在命令参数/env dump中泄露。运营轮换先停止旧代次新发送→校验新credential真实授权+同账户剩余额度→权威CAS切换→旧Key撤销、旧缓存/授权/结果清除；未知状态全停。不得通过新Key、IP、账户、服务重启/地区切换改变预算账本键。

**所有费用硬停止**：现有数学 reserve+consumed+worst <= cap 只在实际 supplier计费单位、时区/日/月对齐、报告滞后和硬免费上限可验证时有效。真实供应商必须证明 overage/自动付费/充值关闭且服务可硬停止；运营另设低于实际硬上限的安全余量（供应商账户外调用保持0且对账）。未知/偏差/非UTC或DST规则未实现/超过cap/未知发送立即关闭该产品或整个服务，不更换源、不花费；条件请求/304/失败成本亦按最坏核准单位预留，不能假定免费。部署/托管本身的预算、流量和自动升级须单独批准且硬停，当前未批准任何付费或平台。运营验收每源/计划/产品月日对账，0额外成本不是由mock证实。

## 6. 第三方网络、TLS、限流与安全日志

- 新第一方协议选择 TLS 1.3，服务身份按证书链/Hostname/SNI、可信根验证；不允许自签生产例外、关闭检查、环境任意代理/地址/自定义根、TLS 0-RTT。参见 [RFC 9852](https://www.rfc-editor.org/rfc/rfc9852.html)（新协议TLS1.3）、[RFC 9325](https://www.rfc-editor.org/rfc/rfc9325.html)、[RFC 9525](https://www.rfc-editor.org/info/rfc9525/)。服务需固定审定域名和独立TLS终止；证书轮换有审计，未明确真实端点不发连接；上游TLS凭据/支持能力逐家核对，不支持则不开。SSRF防线：只编译/运营审批的固定provider origin，严格 DNS 所得公网地址/IP族/重解析、拒 loopback/linklocal/private/multicast/metadata/内部地址、无redirect或任意 Host/URL/代理；允许受控公网出站ACL。所有具体TLS网络在 S4b实验时另批，S4a无网络。
- 入站全局并发/队列、每安装短授权/请求速率、有界nonce/dispatch记录；现有 fixture32 grants/min、128 live flights、16,384 rows 仅合成安全边界；生产容量需核 actual 占用、retention/恢复、受控校准，缓存读也限流。IP 只是连接必须的瞬态元数据，**不用于识别用户/地理位置、家庭关系、授权或持久关联**；只全局资源保护及已批准短暂线路防护，不保留轨迹。避免“按城市+安装日志”留下行为轨迹。
- 熔断持久或由统一控制权威：provider/产品/故障类别，不含个人；真实上游 429/5xx/超时等按评审阈值关闭，冷却后至多一个明确用户触发的half-open请求仍必须通过全套预算、许可和签名。禁止自动探测、轮询、retry/fallback、边缘重试或代理重发POST。初期未实现真实 breaker，保持保守失败，不宣称 WA10 已通过。
- 最小运营日志：聚合每provider/product、bucket 粒度请求数、缓存命中、reserve/consume/unknown数、粗粒度延时/错误类别、策略版本、release/部署版本；内部授权审计只必要opaque ID/hashes+short retention（拟 nonce→期限后仍保留最小安全 tombstone，未确定清理上限不得静默重放），管理审计另隔离。无用户ID/健康数据、详细地址/坐标、原始IP、持久设备关联、Key/Host明文、HTTP body、authorization/signature/token、私人备份路径；日志采集/CDN/APM/第三方服务也要验证实际脱敏/保留期限/地域及访问权限，未验证不部署。

## 7. 错误及 UX 状态

沿用 [九个冻结安全码](../../../services/weather-broker/src/contract.rs#L68-L88) 与 [native ErrorWire](../../../p1/core/src/p4_weather/service_contract.rs#L163-L201)；正式错误码注册按 [唯一注册表流程](../../14-错误码与错误处理方案.md)，本批不新增实际产品码。S4a HTTP约束如下（待测试）：

| HTTP/情况 | 处理/安全wire |
| --- | --- |
| 200 | 仅严格合法 success/current，精确 7项scope 与原 requestId、署名/ttl；禁止把错误body当成功。 |
| 400/413/415 | 畸形/过大/类型错；无可信 requestId 时 `ErrorEnvelope::new(None,...)` → contract_invalid，绝不 echo未核验字段。 |
| 401 / 403 | 认证缺失、签名错/不明来源：空安全body或无标识固定错误（不得回显请求/安装存在性）；已验证的当前主体范围或撤权失败才生成绑定requestId的 permission_revoked。Native transport gate在 `Client.complete` 之前解释认证失败，不能把 null error当作成功/绑定回执。 |
| 410 | 绑定后过期；weather_service_expired，不自动更新时间/nonce。 |
| 429 | rate_limited 或 quota_exhausted（区分服务资源/实际账户额度，只展示用户友好状态，不透露其他安装或个人配额）；S4a不输出Retry-After/retryAt，绝不自动重试。 |
| 503 | disabled/license_pending/source_unavailable/circuit_open；无法确认的消费或写回执仍safe unavailable，不返 raw provider status/URL/Key/stack。 |
| TLS/DNS/断流/签名无效/未知HTTP或schema | native source unavailable/contract invalid，保守未知，不自动重发，保留原健康和合法本地历史。 |

真实UI仍在S2 closed-only；设置中心天气服务开关、明确公共城市/源选择与未连通原因/额度用尽，不出现供应商Host/Key。仅真实许可、可信native runtime及本机交付都通过才显示active；曾经合法已保存的历史不当实时，不因服务故障自动清除档案/备份；W12与S3源留存另验。

## 8. 可执行 TDD 分批及验收（未执行）

### S4a-1 · 合成 HTTP dispatcher（本批最先）
新增 `services/weather-broker/src/transport_fixture.rs`、`tests/transport_fixture.rs`；通过现有 Query/ErrorEnvelope，不注册真实listener；保留所有测试。新合成 transport 数据用 private/fixture only 类型，production unavailable。固定 method/path/host + header/raw body界限，capability只合成且生产全false。测试 HTTP status/固定错误、拒未知route/query/重复header/任意URL/IP/raw body identity/health fields/超过限制；复用同一 C 原始 golden wire SHA，不替换。

### S4a-2 · 合成签名和原子授权核销（最小可审阅实现）
扩展专用authority schema/fixture helper与 `broker.rs` 内部 transaction helper，新增候选 auth模块/测试生成临时Ed25519密钥和公钥指纹。信任fixture控制面登记id/key+固定grant；生产构造器闭锁。RED：错误key/伪造 install、签名交换、原始body重排但 typed hash相同、scope改城市/route/代次、nonce重放/future/恰到期/回拨、无授权/撤权、并发同nonce只能一胜；每个拒绝验证四窗口/dispatch未增加。GREEN：核销+authorized_nonce建立同SQLite事务；故障在两写之间rollback，不重发；进程未知提交后只读状态不铸新grant。必须记录原真实RED与GREEN。

### S4a-3 · Broker唯一发送/终交付 fence 与故障测试
从已有 `Flight/SendTicket/complete` 最小抽取预核验，fake adapter 只计数并返回 frozen synthetic current或失败。新增 broker final gate；`SendTicket` 不跨进程serialize；避免多个等待者发两次。RED：撤权在 consume 后/真正 fake write 前，0 write/已consume保留；四独立进程在同scope 1 send；关闭/过期/错误source/cap/unknown、fault-after-commit-before-response重启拒重复；cache hit仍个人grant与 TTL 不续；取消A不影响B候选已授权 waiter。无cache rights时不得读旧payload。附 stale projection 及整库旧快照反证，正式独立恢复阻断不标通过。所有fixture测试不宣称真实供应商/同一时刻物理 socket原子性。

### S4b · 第一方 native TLS（另审，不本批开启）
使用已经锁定 `rustls/ring/zeroize` 或受审标准 transport/HTTP server实现、独立 loopback TLS合成证书（需批准监听实验，不默认开放）。先 verifier/final-response adapter 测真实错误证书、错误host、IPv4/6 private、redirect、raw body/response digest、证书轮换、代理header、不明写/取消；再在 native `Runtime` 受控fixture接 `Dispatch.validate_dispatch`、`finish`、`validate_delivery`，不持 Accounts 锁网络阻塞，不扩原正式 owner。真实 Windows 锁屏/睡眠/A/B/A及 IPC最终generation、完整Tauri/SQLCipher native build另验。当前文档无实际 listener/endpoint/registration。

### S4c · 私有运营面/真实 provider 专项（另审批）
版本化完整 product policy、secret boundary、实际单账户预算/计费窗口/硬停付对账、固定 provider adapters、数据权利、TTL和供应商正式证据、熔断/恢复/日志/托管成本及区域。先合成 source/cost/scope/echo、控制面stop/unknown/旧快照反证；正式资源申请、实际账号/Key接入、真实公开城市最小测试和控制面变更用户单独批准。首个实际产品只选择已核有商业许可+免费硬停的一个 source/current；五家未同步达标时逐家继续关闭，不要求用户逐个安装Key。

### S4d · 真实独立部署与发布（后续）
单实例隔离容器，唯一持久真正权威、独立不可回滚恢复证明及控制面硬停，签名/证书/控制面/预算/故障/撤销/真实计费、真实Windows及最小真实请求/数据来源许可/署名验收，停后再读证据，最后用户批准上线。移动端未来复用协议但须另审 native身份和权限。W12、D6和P5另案；任何WA真实证据不足不合入正式启用。

| 计划验证项 | 关联WA | 最低验收（均 notRun for S4） |
| --- | --- | --- |
| Strict HTTP+wire/畸形、签名body、身份与权限闭锁、仅固定入口 | WA01/02/03/08/15 | 负控零 reserve/consume/outbound；4KiB/64KiB 原始bytes及C golden合体，生产工厂always disabled。 |
| 多实例并发/缓存/四预算窗/故障/未知/限流/取消/final delivery | WA04–10/16 | SQLite真实竞争、fault injection、无第二票/无自动退款/重试；完整旧权威反证明确阻断。 |
| TTL、双时钟精确边界、policy/key轮换、隐私日志 | WA11/12/14/18/33 | 原始received不续、过期/回拨/撤权前后，合法当前 source，绝不泄漏secret/身份；实际跨主机与Windows单列。 |
| 真协议/实际平台/许可、成本、部署安全 | WA29–36 | 正式书面许可与实际账户hard-stop，实际供应商小规模计费、真实deployment与Windows独立通过，经用户批准开门。 |
| W12 & 私有家庭范围 | WA20–28 | S3独立，不继承S4结果。 |

验证命令：`cargo test --locked --manifest-path services/weather-broker/Cargo.toml`、`cargo fmt --check --manifest-path services/weather-broker/Cargo.toml`、`cargo check --locked --release --manifest-path services/weather-broker/Cargo.toml`；冻结C `node --test docs/p4/weather-service/check-fixtures.test.mjs`、validator、wire SHA；有改native才运行其隔离 contract/runtime/owner harness 与完整真实核心/Windows门槛。新依赖需审 lock、离线缓存与版本，失败保持记录；每一批独立候选commit与真退出证据、定向后全回归，不为测试放宽S2。新实际部署、真实HTTP/真实身份/供应商网络、真实用量及费用未经批准均不执行。

**当前结论：S4方案已可审查按批实施；所有新验收均未执行。不修改现有S2永闭锁、生产 source/provider、W12真实资料、main或Windows。**
