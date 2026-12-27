# HealthDesk P5 v1.5 · Android 16 架构边界与契约深化

2026-12-27 · [P5 主规范](P5-Android客户端与桌面同步技术规范.md)与[Android 16 原生底座专项](P5-Android16原生底座深化与验收.md)的执行补充。三项 SDK=36，目标不变，不新增业务模块、网络端点、默认授权或任务分母。所有架构检查待实现；M0 重新确认，复用 v1.4 已有代码再推进 M1。以下接口名称是建议契约，不是已注册 API。

## 1. 基于实际源码的差距

| 现状及证据 | 风险/决策 |
|---|---|
| [settings.gradle](../mobile/android/settings.gradle)仅 app、contract 两模块；[MainActivity.kt](../mobile/android/app/src/main/kotlin/org/healthdesk/preview/MainActivity.kt)直接调用 MemberStore.exists、持有 MemberGate | UI/授权/持久化耦合；先按包分层、引入 app 装配，保留现有工程。不为换 Kotlin DSL、KSP 或 Hilt 重写骨架；实际为 Groovy Gradle，当前稳定可用后再单独批准升级。 |
| [Scope.kt](../mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Scope.kt)的 SpaceLease/ReadScope 为可构造、可复制的数据类，接受 caller 提供的 live / systemPermission / systemOwner | 这是纯合成契约，不是不可伪造权限。生产权限必须由应用级原生授权内核构造并查活跃租约，拒绝 UI 自报。 |
| [Weight.kt](../mobile/android/contract/src/main/kotlin/org/healthdesk/contract/Weight.kt)的 ReceiptKey.generation 为有符号 Int；桌面 [accounts_device.rs](../p1/core/src/accounts_device.rs) DeviceGrant.generation 为 u32 且 checked_add | 桌面代次可能超出 Int 正值范围；采用 Kotlin Long/验证后的 UInt（外部 JSON 精确整数 1..4294967295），禁止溢出、截断、浮点和非法值，续权到最大值拒绝而不回绕。当前 fixture 不是生产协议实现。 |
| Weight.kt 的 ScaleFixture 固定 2026 年/Asia/Shanghai 与合成 namespace；ReceiptKey.resolve 由调用方传 sameSession，混合 transport 状态转移 | 不能拿固定 fixture 当完整 R0 codec 或授权状态机；采用纯严格契约类型与可信作用域分别校验，状态与接收权威分离。原始精度/时区/版本不丢失。 |
| [MemberDatabase.java](../mobile/android/app/src/main/java/org/healthdesk/preview/MemberDatabase.java)只有 member 单例表；[MemberStore.kt](../mobile/android/app/src/main/kotlin/org/healthdesk/preview/MemberStore.kt)先创建 key/header，再创建库 | 尚无业务、游标、发件箱、回执表；不可在 UI 假称已可存健康事实。先做可恢复创建及单一发布清单，Room schema 导出和迁移。禁止 destructive migration。 |
| [access_context.rs](../p1/core/src/access_context.rs) 原生 barrier、lease 与 deadline；[r3_delivery.rs](../p1/core/src/r3_delivery.rs)短窗、原生审查及接收账本 | 双端不复制授权结论；手机对本机读取、冻结、发送负责，桌面对接收授权和事实入账独立负责。桌面现有接口保持原语义，防止通过新增手机路由绕开。 |

## 2. 最小依赖图与装配

    app（唯一 composition root，Android 平台注入）
      ├─ feature / UI ─→ presentation state ─→ usecases
      │   └─ design（仅 Compose、令牌、状态展示）
      ├─ usecases ─→ domain（业务值、接口、纯状态机）
      │             └─ contract（R0、R3、错误与共享向量）
      └─ adapter 实现 ─→ domain / contract
          ├─ session：OS、Keystore、单调时钟
          ├─ local：每个空间的 Room + SQLCipher
          ├─ source：manual、HC、BLE
          ├─ transport：R3 mTLS 及严格 codec
          └─ export/restore：HDMB

依赖始终指向内层，不反向；feature 不 import local/source/transport、Room、Keystore、OkHttp 或 Android 系统数据读取；design 不 import 业务数据、会话或网络。contract 无 Android API、真机权限查询或数据库，允许确定性转换、严格验证、纯 reducer；domain 无 UI、平台和具体存储。app 是唯一构造具体适配器之处。模块化先保留 app + contract，M1 包级可见性与依赖扫描；必要时将 domain/design/data 拆独立 Gradle 模块，但不增加无独立责任的空模块。跨端共享的是 schema、规范字节、错误码和合成向量，不共享数据库、密钥和真实数据。

| 边界接口（建议） | 入/输出与作用 |
|---|---|
| SessionAuthority | 发放当前不可序列化的内部 capability、校验作用域、失效/新代次；UI 只见 Locked/Ready/Busy/Failed 的最小投影。 |
| MemberSpaceRepository | 显式 create/open/recover/close；持有空间私有数据库及密钥资源；不能接受任意文件路径或其他空间 ID。 |
| ScopedTransactionRunner | 在短时授权仲裁区中执行提交前校验、提交、回执/状态登记；UI 与 source 只能提交 typed command，不能直接取裸数据库句柄。 |
| RecordRepository / SourceLedger | 记录修订、事实/待核对、游标；查询限定当前租约和查询版本，返回无授权信息的不可变 DTO。 |
| CaptureAdapter | 输出原始事实/待审原因与可验证来源，不能直接写入、绑定或发送。每类 source 独立支持/授权状态，HC 只给本人。 |
| FrozenBatchRepository / R3Gateway | 前者原子冻结 bytes/digest/来源/范围/原代次与队列；后者仅发送已授权的固定端点和 bytes，返回经 codec 解析的 limited result，不直接改业务库。 |
| ReceiptResolver | 在独立手机授权与原冻结身份匹配时归约状态；未知可独立核对原批，不能自动新建批或改投。 |
| BackupPort / RestorePort | 把本机可发布内容的 manifest 及加密包处理与权限隔离，恢复为新空间，无既有有效绑定和执行任务。 |
| Clock / CapabilityProbe / DiagnosticSink | 单调期限与墙钟事实分开；真实能力/权限有代次，诊断严格白名单；纯逻辑可替换为假实现。 |

实现阶段按实际语言和依赖选择 constructor injection；可用手工装配加强可验证性，不为依赖注入框架单独重写。每个接口的合理失败返回受控错误码，不将 Throwable、真实内容或敏感信息交给 UI/日志。

## 3. 权限、事务与事件顺序

建立 process-scoped SessionAuthority，内部签发不可被 UI 或 DTO 构造的 capability（身份、空间/槽、会话序号、用途、授权与来源代次、单调截止时间），仅内存；每次读取、写入、冻结、发送、IPC/异步交付验证。普通认证证明设备操作者，不冒充家庭成员本人；真实绑定以桌面原生批准为准。父母代录多个槽是手录来源，不能把 HC/OEM 身体数据复制至其他槽。独立私密 grant、家庭共享药箱与个人记录有独立接口，不引入通用任意域读写。

授权撤销即时更新原生屏障并遮罩，不等待后台 I/O 完成；取消是协作式，已启动的 native 任务可能结束，故必须独立拦住后续发布。明确定义用户动作在何时合法递交、何时实际事务提交，提交仲裁期间只做短事务，不持锁等待网络/UI/系统认证。撤销先取得线性化顺序则禁止后续写；合法提交先于撤销，则保留已完成事务而禁止旧结果显示。不可把 “先查 epoch 再异步写入” 当原子；进程死亡，所有活跃授权清空，恢复仅查询原始账本和密文。多窗口、认证例外、顶层失焦和过期沿 v1.4 G05。

查询与 mutation 都绑定同一原生 scope；迟到查询数据不投递，已冻结操作不因界面重组再运行。UI 区分 loading、empty、locked、error、content，不从 stale 状态或缓存展示成员名/数值。持久车道仅加密草稿、事实、修订、有限回执和唯一来源映射，不存活跃授权/短凭据/明文。

## 4. 本地 schema 与三类事务（设计，不是现有表）

保留主规范 §5.2 的 domain 表与 revision，不用万能 JSON 表，也不复制桌面 SQLite。空间发布清单仅存不可读的必要结构/不暴露健康事实；真实档案每空间独立 SQLCipher 文件和 wrapping alias。业务、来源及发件箱位于相同空间加密库，明确外键与检查；系统设置（主题语言）单独 DataStore，禁止健康内容/成员票据。对每次 schema 版本变化导出 Room schema，建立显式迁移链、非破坏拒绝未来版本、迁移失败保持原库；不启用 fallbackToDestructiveMigration。预览升级，不在真实健康资料试验。恢复时新空间只 import 支持的业务对象和历史，重建身份，旧操作、游标和授权不得变成当前可执行任务。

- T-local（保存）：稳定 operationId/recordId/parentRevision + 已认证 scope；同事务追加修订、更新当前指针/索引、记录待同步状态。相同 op+相同摘要返回同一结果，异义冲突；异常回滚；修订作废不删历史；真实零与缺测分开。
- T-source（接收）：来源实例、身份/原版本/原精度及来源状态→事实或待核对记录、重放判定、游标同事务；无授权/异常不推进。进程退出只重扫授权允许范围。无可靠全量/版本的设备需待核对，不猜数据。
- T-submit（冻结/发件/回执）分三短事务：冻结确切 bytes/digest 与授权范围、成员/绑定/代次及版本集合；确认后认领唯一在途并登记；网络异步返回重新核 scope，使用原批匹配和 CAS 写回 receipt + state，绝不网络持锁。任何网络送达不确定，保留原批和已冻结 bytes，只允许原始核对。重复回执幂等，不允许终态被迟到 pending 覆盖；失权/明文错误不改变原始事实。每空间保留原限额 100 批/32 MiB，满停新冻结不逐出；撤权旧批必须保持可独立核对，不自动换代重发。

## 5. 跨端契约与产品能力演进

R0 schema 及 [golden](../p0/fixtures/mobile-ingest-r0/golden.json)、[raw cases](../p0/fixtures/mobile-ingest-r0/raw-cases.json)、[scenarios](../p0/fixtures/mobile-ingest-r0/scenarios.json) 为一套事实口径；桌面 Rust [R0 校验](../p1/core/src/ingest_contract.rs)原语义保留。M0 先复核契约输入/输出、最大长度、错误映射、精度、时区边界、u32 代次、忽略未知字段还是拒绝等；R3 真实 transport 仍按主规范五路严格 HTTP/1.1，不新增端点、不把 R0 fixture 作为生产 codec。JSON 拒绝重复键/未知 shape/超限/不合法数值，先限字节和递归/事件数量再解析；精确十进制原文不进 Double，合法 R0 revision exact 1..9007199254740991，generation 精确 1..4294967295。共享向量必须在 Rust、纯 Kotlin 双端实际跑且比较规范字节、摘要、错误、状态与拒绝副作用；增加 u32 的边界 2147483647、2147483648、4294967295、4294967296、0、负值、小数/字符串与 checked overflow；不新增真实 namespace。未知版本明确拒绝，保留原数据，错误码映射固定；新增来源/业务/传输版本先过双端契约与权限评审，公开协议变更需独立批准。

状态模型把“本机已保存/用户已冻结/已认领在途/电脑待核对/已入电脑/已拒绝/结果未知/已取消未发/暂停撤权”分别表达；终态只能由权威回执改变，暂停/撤权标志独立于已经发生的终态，未知与未发决不合并。旧授权失效不能直接重发；未知送达只有精确原绑定、原代次、原批号、原摘要和权威状态核对才解决，当前成员不能通过任意接口查询旧别名或别的成员。数据库同步只同步事实或已审域事件，不复制 SQLCipher 文件、内部 UI、密钥、私密历史；所有新增设备适配先经过 source capability、原始数据质量与去重契约，再交同一冻结/传输底座。P5 初段仍一向上传，不以预留双向接口放开自动回写。

## 6. 架构检查挂接（不新增任务分母）

| 检查 | 挂接 | 具体验收 |
|---|---|---|
| ARCH-01 | A16-G01 / 00a–00d | M0 审核真实源码、依赖方向、接口和类型边界；固定 SDK、版本/错误码、共享向量、ADR，保留 API34 历史证据。 |
| ARCH-02 | A16-G02 / 01a | 包/Gradle 配置依赖扫描、生成物与 lock 校验；UI/direct data 禁止项负例，contract JVM 可无 Android SDK 执行。 |
| ARCH-03 | A16-G03 / 01a | 统一注册表、Rust/TS/Kotlin 语义、wire 映射、错误/日志负例与 unknown fallback；u32 类型和严格 codec 设计冻结，真实 codec 按 04b 交付。 |
| ARCH-04 | A16-G04 / 01b–01c | 上层 UiState/typed event、停止生命周期订阅、折展重组不重复命令；拦截 stale UI 结果。 |
| ARCH-05 | A16-G05/G07 / 01b–01d | capability 不可由外部构造、单租约、A/B/A、多窗口、权限截止/撤销、提交先后与启动失败的确定性并发试验；权限中心只展示可信能力投影，权限变化或来源失效不复活旧租约。 |
| ARCH-06 | A16-G06 / 01d–01e | 空空间创建、密钥封装、发布标记、schema 导出/迁移、加密哨兵、备份/恢复与重启对账；未有记录表不虚报 M2。 |
| ARCH-07 | A16-G08 / 04a–04d | u32 代次、R0/R3 严格 codec、5 路、冻结、认领、CAS、原批核对及重放；断网/撤权后零重复。M2 先用 T-local 合成测试、一向业务规则核对。 |
| ARCH-08 | A16-G09–G12 / 05a–08e | 来源及游标原子提交、权限撤销、逐来源/逐业务开关、发布不可越权；真实设备与性能证据独立。 |

每项仍按 G01–G12 和 T01–T11 原门禁、任务、分母。ARCH 子检查不额外计分；先 M0 定基线，M1 只做架构和加密基础，M2 再建立真实本地体重表，M4 才真实传输，M6/M7/M8 才扩业务/设备/发布。M1 编译、实机与正式发布证据仍分列，当前方案静态内容不宣称实现。

参考：[Android 架构建议](https://developer.android.com/topic/architecture/recommendations)、[数据层](https://developer.android.com/topic/architecture/data-layer)、[离线优先](https://developer.android.com/topic/architecture/data-layer/offline-first)、[模块化指南](https://developer.android.com/topic/modularization)。

## 7. 本轮静态复核

50 个主任务、12 个 A16 子门禁、8 个 ARCH 检查和完整门禁覆盖一致；九个纯内存反例（缺/重复门禁、错任务、旧 SDK、旧兼容、缺/重复 ARCH、漏 G07、错挂接）均被拒绝；四份规范文档 109 处相对文件链接通过，AGENTS/PROGRESS diff --check 通过。以上仅文档/映射检查，不是代码实现、构建或实机验收。M0 首先冻结设计选择与共享向量，后续阶段逐项取得证据。
