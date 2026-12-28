# SD02 / T02 真成员文件预览票据：后继 RED 设计及独立合成负控

2026-12-29。依据 `d7236fb053034a65c6bc917b3c53c19ba5bff9f7` 的 [原 SD02 真实业务接线计划](sd02-native-business-wiring-plan.md) §3.2/T02，冻结 T01 父 `2518352212ec5e0c0941e72a15eb86c5c0161a16`（[T01 证据](sd02-t01-tx-helper-evidence.md)）。本批只做只读源码核对、文件级验收设计和独立 test-only 合成负控。T01 真实 Windows Vault 门禁由另一责任人执行，**未获其绿灯之前不开始真实T02实现，不改Accounts/Vault/Schema/marker/IPC/UI，不写生产资料，不启日用或CI**。之前 R2/R3 对账、T01活动事务及SD02-A合成Gate的既有通过证据不重复运行、不混作本次结果。

## 1. 实际源码边界（精确2518352）

|路径与位置|实际事实及 T02 复用限制|
|---|---|
|`p1/core/src/accounts.rs` 119–164、248–369、659–695|MemberAuthority 是 native-only，含 account、actor、member、持久 access_epoch、会话 token 和原 OperationGuard。capture_member：validate_member → current().operation_guard → 原签入成员取回；current 将两 idle clocks 取最早；revalidate_member 先验当前会话token，再原 guard，再比较账号/actor/member/epoch；不是每次读 persisted epoch 查询，真实成员激活状态另由 native 入空间+OS lease约束。lock_current 移出 SignedIn，仅保留 LockedAccount 身份/OS lease；resume重新创建 Vault lease/token，旧 ticket 无权复活；leave锁当前Vault。成员共享 lease 阻止现实另一进程 archive/relabel 的 exclusive 转换。不可伪造这些 native 权限，也不把 scope JSON 当凭据。|
|`p1/core/src/lib.rs` 183–201、694–775|Opened拥有唯一强SessionLease、generation/profile/token/last/db；lock drop active，unlock新lease/token；checked拒过期、错token，不续期；operation_guard_ref 的冻结 deadline 和 OS代次不可因预览或明确 touch 之后续长。expire_now现只prune已有私密/导入等状态，当前**没有**sport_pending；后续必须同一生命周期 drop/prune，而非另设长寿全局缓存。|
|`p1/core/src/access_context.rs` 5–45|AccessBarrier用AtomicU64 SeqCst、invalidate不等Accounts mutex；OperationGuard仅Weak lease且绑定冻结deadline/generation。生命周期/OS锁和昂贵解析完成之间均可能失权。network_stamp的serial也只是进程本地lease证明，不进入持久来源ID。|
|`p1/core/src/main.rs` 140–160|现有OCR先capture真实authority、独立blocking解析、再拿Accounts revalidate，提供已有昂贵读取边界的结构参考；不是文件选择证明，不套用它的renderer base64输入作为可信路径。新运动无需新IPC；以后主窗真正picker还需单独审批。|
|`p1/core/src/accounts_ingest.rs` 154/240/312 及 `sport/candidate.rs` 10–16、31–64、149–194|R2家庭菜单票据可跨成员选目标及两库路由预留，其权限与T02当前已开member不一致，不直接复用。SD02-A中的真实guard+合成SessionKey/Stage提供4MiB/20票/16MiB/300s、实际文件及规范fact hash和重验参照；它是独立test-only scratch，不是产品MemberAuthority、文件选择或原生Vault接线。Stage::preview里的合成最终guard检查不是新异步交付T02的验收结论。|
|`p1/core/src/sport/parsers/fit.rs`、`ratio.rs`、[原合同](contract.md)|实际有限FIT parser与canonical/ratio须由后续获准 native test-only调用，不另造产品解码。源文件SHA、原factHash、稳定locator、parser版本、精确原值时间及投影规则不可替换。UTC不自动证明当地日界；原当前第一批仅显式已确认 UTC 或经后续批准的时间证据，不猜offset/zone。|

源码blob冻结索引（实际GitHub@2518352读取）：
- accounts.rs `f564b8712e17ea47dfe2485225534c83df883ac8`
- lib.rs `10cc7baab42349bcd6796c0d6b011e461de41a6d`
- access_context.rs `f62f4fe1a1272c57185df5bcdb2a7a1ecb0eae01`
- main.rs `395170185bfb6e560c887cabf82d9217840047e5`
- sport/candidate.rs `4c15e8a1e2341f8efd87eda2315883621d47779a`
- sport/parsers/fit.rs `aee6cc5e0722f7fb0f716473e786cb78651138e4`
- sport/ratio.rs `40a70a14226dee948c2159828af64c798d96c6bd`

## 2. 下一阶段设计：Sealed file snapshot + 当前成员票据，不接写入

在 T01 真 Windows 门禁确认后再按独立获准实现以下 T02 **native-only、test feature** 切片。以下接口/模块是拟实现，不是本批生产代码或已存在调用点。

1. 在 `accounts.rs` 下未来私有 `accounts_sport.rs` 同模块访问 MemberAuthority 私字段；主线程在 picker 或 test-only fixture handle 产生前 capture_member(token)，冻结原authority。不能从 IPC/renderer接受 account/member/source ID 或路径；test-only selector只开启固定生成的临时合成FIT，不能成为通用文件入口。真实native picker需再审批，只在正主窗/当前成员主动触发；选中后由原生立即打开并核对 regular file handle、大小上限及失败/取消。绝不根据旧文件路径再次确认读取后写入；路径变化或用户重新选择时必须另行原生选择，不延续旧授权。Windows文件替换/重解析、symlink/reparse点、可换介质/同名、路径泄漏等由正式OS picker/handle专项验证；当平台不能可靠确认时拒绝，而非相信文件名或普通fixture已证明真实picker安全。
2. 用单个明确选择的 handle 有界读取成不可变逻辑 snapshot，`take(4MiB+1)`并检查EOF/大小，不把整文件先读入再限流，不以mtime/名称代替实际 bytes SHA256。实际 Rust 用 `Zeroizing<Vec<u8>>` 原生持有；昂贵读/parse完成前不建可见票据。移出Accounts锁执行有界工作时，将**原捕获 authority** 移交或保存在独立原生工作项（不克隆强lease、不再capture新session给旧worker）; 原 guard.check在读取/解析前后，返回原authority所有权及结果；在Accounts mutex内 revalidate_member，旧member/过期/OS barrier/re-login或取消均销毁。只在仍合法的原Opened放 bounded SportPending。
3. SportPending置在 `lib.rs::Opened` 未来 test-only字段，随lock/leave/logout/OS失效drop，watchdog及请求定时扫TTL；失败/cancel/中断/异常清理仅属于原请求。票据上限20，staged 原文件总计16MiB，每文件4MiB，TTL300秒单调（保守本候选从选择开始计时），而且不得超过原OperationGuard两时钟最早deadline。预览/review/reconcile不 touch；即便用户另有合法显式活动，也不延长已捕获旧guard。受控串行解析或先在mutex内保留 in-flight 容量/并发槽（包括读取工作缓冲）防两worker都在16MiB前通过再同时发布；解析后及插入前后重新检查实际容量。合成模型只测最终staged容量及迟到发布，不证明生产heap峰值、真正并发或 Rust内存清零。
4. Staged 内部冻结原 file bytes/raw SHA、canonical fact SHA、native origin+member scope，原始时段、source kind、稳定locator、parser/projection rule版本及允许的日界选择。票据原生opaque随机ID，非来源ID/操作ID；局部 UI 只给当前合法member的最小可审查摘要/opaque review id/原因，禁止带 token、路径、未授权原样本、其他成员存在性。用户明确确认只能从原preview的 day/候选选项；不同 raw/locator/day/parse version/projection/成员/epoch/authority digest 一律拒或要求重新正确预览。源ID今后按真实native持久scope/文件SHA/locator/版本另定，不把这个带token和deadline的易逝确认digest作持久身份。T02没有正式 operation digest、ActivityEvent、回执或提交。
5. 只读交付前再次原 guard.check+Accounts revalidate_member，若插入pending后失权/异常则同步移除本次ticket并清理；不交付旧票据或详情。最终check到IPC显示之间无法声明任意线程时序绝对原子，后续UI request generation/lock时清drop还需T08；当前不注册或开放IPC。错误、过期、跨成员都返回不泄露原成员/文件存在的中性拒绝，不借历史/新授权自动复活旧票据。原合法明确的本地review尝试后消费旧票据是保守T02测试口径；T04/T05持久回执及未知恢复另设计。

## 3. 真实 native T02 文件级验收计划（尚未编写 native 测试）

T01真实Vault旧回放/实际回滚先通过；本计划不重复T01。独立工作树按冻结SHA和本机严格 offline/locked，实际合成 Accounts temp root、A/B两成员和独立两账号，各自真实 SQLCipher；fixture enrollment由测试内部账号API使用合成凭据，不访问用户现有库。先用现有合成fixture目录 `fixtures/sport-contract/v1/encode.py` 生成完整18件并比对 `fixtures.sha256`；`base.fit` SHA256 `d765fbe9791a29c21ced24c861cac18f7c958f9c4d7b726b31128beab1437753`，`maxbytes.fit`/ `overbytes.fit` 及 `crc.fit` 等全部核对原摘要。正式 T02 使用真实 `fit::parse/canonical`与实际原值证据，不使用下文 toy_fixture parser。合成文件由测试的明确原生选定 seam 提供打开handle；真正用户picker/reparse/移动介质/W11外部文件权限另验。

拟 `p1/core/src/accounts.rs` 的 `#[cfg(all(test, feature="sport-workbench-candidate"))]` 私有子模块 `accounts_sport_t02_tests`；同样限定T02只在测试编译，默认功能与实验feature生产包都不增加业务接口。计划实际 test-on/off 分别跑：

|拟测试方法（T02）|应当观察到的真实证据|
|---|---|
|`t02_owner_and_picker_capture`|真实 Accounts 当前 A capture，选文件时切 B／A再授权或另账号同一FIT，不允许旧 selection/result落新成员；错token、错当前账号/actor/member/epoch、锁后resume旧ticket拒；Native不向其他成员泄露路径/hash或旧ticket存在，不通过手动编辑已开账号数据库伪造epoch。同一冻结FILE在两个独立合成成员重新显式选择仍是各自独立review。|
|`t02_handle_bytes_and_review_binding`|实际原生test选择real file handle读取有界bytes，文件名/路径改变不复读：若平台许可可替换路径但原handle/snapshot原hash不变；若Windows共享模式拒路径替换，仍验证同handle一次快照和后续不读路径；`base.fit`实际原hash、canonical事实hash/locator/parser/projection/day一致。通过合成test-only mutation篡改暂存bytes、digest、locator、版本、日界/未证时间，重新解析/核对时拒，原文件保持。不能由renderer提交路径/猜day/同名换源。|
|`t02_deadline_quota_and_purge`|20票／16MiB／4MiB，在真实fixture包含overbytes时有界拒绝；不因两个worker同时完成超过预算；300s等号过期，较短原guard deadline先失效（用测试内部冻结deadline/可控时钟，不修改正式900s会话门槛，不做真实15分钟等待替代）；显式touch不续旧proof；取消、失效、锁/账号退出/watchdog扫后原pending销毁。实际Rust Zeroizing/drop审查和可控缓冲区释放检查，不以Python bytearray证明零化。|
|`t02_barrier_after_parse_and_delivery`|在真实AccessBarrier、测试专用线程与事件屏障精确同步：读后、真实FIT parse完成后/mutex复验前、插入后读回/return前、review重新计算前后分别跨线程invalidate；旧lease真实drop/重新进入，旧结果一律不交付、不保留pending；不要用固定sleep或假guard替代。模拟worker错误/取消同样drop且返回中性错误码。留原错误而不盲重试。|
|`t02_zero_write_and_default_fence`|在同一个实际旧layout的合成成员库预先建立旧活动历史金样；所有成功preview/review与失败路径后查询同原member connection的 `total_changes()`、activity_events及旧历史/receipt/schema/PRAGMA user_version、业务计数不变；没有新sport表/marker/临时明文业务库，原文件hash不变；锁/关闭前后对比SQLCipher完整性与稳定原文件指纹（SQLite已知housekeeping需独立解释，不能只靠mtime或强行假定文件字节）。默认无新模块/业务IPC。|

按精确源只运行新增目标，命令中的函数目前尚不存在，需在T01获准通过后先编译/真实RED再实现：
```powershell
# 严格使用隔离 worktree 和已核验的单worker Windows/MSVC/SDK环境；
# CARGO_TARGET_DIR 不指向 D6、日用或他人正在跑的target。
cargo test --manifest-path p1/core/Cargo.toml --locked --offline --lib --features sport-workbench-candidate accounts::accounts_sport_t02_tests:: -- --test-threads=1 --nocapture
cargo test --manifest-path p1/core/Cargo.toml --locked --offline --lib accounts::accounts_sport_t02_tests:: -- --test-threads=1
```
第一条必须实际5个明确方法/子边界全部运行，记录每项/退出码/无跳过，任一失败保留。第二条预期0条是未编译测试模块负控，不等于测试了日用App。另按实际源影响重复原RB/Activity/TCX兼容门槛，T01负责人完成的旧测试不要冒称T02新通过。新测试与实际交付权限/零暴露须明确证据，未获真实 T02 绿灯不做 T03真实事件、T04事实/索引/receipt同事务；T07 marker/备份/旧EXE需另审批。**本批不生产接线。**

## 4. 本轮独立合成负控：真实临时文件句柄，不是真 native

`t02-preview/preview_contract.py` 只实现 test-only fixture owner/虚拟单调时钟/不可变票据与真实临时 OS file handle 的读取练习；toy_fixture仅识别人工synthetic marker，不是FIT parser也不解析真实运动数据。没有数据库、Accounts/Vault/真实会话/OS picker、网络、IPC、任何提交/ACK。输入的Owner/epoch/token/lease/generation由合成测试驱动，违反token不访问handle或票据，纯粹测试决策顺序；Python不能保证强密钥/内存零化，测试只证实自己持有的bytearray被抹0；真实Rust清理与操作系统防护独立待验。

```bash
bash docs/sport/t02-preview/check.sh
```

Dot Linux Python3.12.16 实跑，12项起步固定拒绝基线RED（12测试含20失败断言/子测试），实现后12/12；增加同token不同scope及异常/晚交付反例，旧初轮实现15项中2个异常RED，修后 **15/15**（不把子向量算独立测试）。真实小型临时文件handle测试：选定后Linux替换同路径仍读原handle原始bytes、预览后文件变更不改冻结snapshot；超过实际4MiB bounded读取、20票/16MiB staged、worker插入竞态模拟重检；不同账号、operator、member、epoch、A/B/A、同身份新lease、错token、撤权三阶段、TTL及较早捕获deadline、explicit touch不续旧ticket、取消及过期、sha/hash/locator/parser/projection/day篡改、复审交付前失权/异常均拒绝；操作只读且测试临时文件保持原样，stage缓冲区清理。Linux路径替换不得外推Windows文件handle/Picker；模拟交错不是实际跨线程OS barrier证据。

第一RED log SHA256 `dd5b84506964a999d5e6d406276b858d955cf9bed122313cdf3df3797d0e0852`；第一GREEN `a91f9faebf995b9e4513a6e6f0b8314e3c9e2d3949c1e3f2e322c127f8247dfe`；第二RED `d5f6609971d2984142ecc0b677f3001b4aa90da5b183b4d4fc9a350f68caec7a`；最终15项 `ee20dbc5c9b69fa418e68fbc4d1ab81bb5ec0fbed011508f990f46cf9b5e0aab`。

未验：实际 Windows native Accounts/Vault/AccessBarrier、真实当前token/OS/文件picker、真实FIT解析到preview、数据库零写及实际原生内存清理；本批只有方案/fixture negative control，不是native T02通过。未执行T01、未改main/产品/DDL/IPC/UI/日用、未启远程CI。


最终 `t02-preview/check.sh` 复跑15/15，日志 SHA256 `68739c0f54fbef65c4bf7cd07d3838ea1569726c94c16c22661ccd972d739859`；没有执行 Windows 或原 SD02 其它门禁。
