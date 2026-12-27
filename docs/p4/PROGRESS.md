# P4 专项进度

> 注记（2026-12-27 文档同步）：以下条目为记录当时状态，其中「main 尚未合并」等表述已过期；P4 与后续修补已合入 main（当前 `50fa6d0`），最新主线状态以根 `PROGRESS.md` 为准。历史条目原文保留。

## 2026-12-26 · 最终整合候选 293a855（本机收口）

- 天气2b080c9＋Q8 7b24738两线合并，精确源码293a855dc1df71306e6921b4a3d09cddb03d7e09。Windows 本机 Web417/417、66/66合同、18/18浏览器、默认Rust671+54、组合683+54（各4 ignored，0失败）、Broker106/106，默认/组合原生构建OCR通过。
- 最新真实独立封包772.50s、350110385字节、13探针与7/7成员回读；同包有效合成成员的P6（新增天气默认拒绝）、七日、范围恢复均 exit0。源SHA与后验收据绑定，未运行安装器/未发布/未替换日用。
- [最终工程收尾报告与21项剩余门槛](../34-桌面最终工程收尾验收.md) 区分本机通过、物理/授权/签名/真实供应商、P5与主线CI。原48/144证据及评分历史保留；Q8-05.b有直接本机来源证明，不把全部计划评分置绿。main 尚未合并。

## 2026-12-26 17:48 天气集中服务整合：本机工程候选收口

- 集中天气服务账户 Broker、W12 加密范围备份恢复、WA27/OV3 原生普通导出一体化；旧任意 renderer 导出写入不再保留，普通发布仍限明确类型、当前成员、单次票、源数据版本。合成、默认关闭，不是正式开启。
- Windows 本地完整 Web 417/417、构建、错误码 104/26 域与 P4 设计合同通过；Broker 106/106、Release 库检查通过；默认 Rust 671+54、组合 Rust 683+54（均4个原有 ignored，未冒作通过）。两套 EXE 构建通过。
- 恢复错误分类 RED→GREEN；缺件 storage.failed、损坏/错口令 input.invalid、合法不支持范围 restore.schemaUnsupported，源档/旧包保护。默认 EXE 原生19次精确拒绝、3次失败恢复及1次成功、4份摘要保护通过；七日真实合成回归32行10类、成员切换/恢复对账与16次日历回跳通过。
- 最新组合 EXE 的 W12 和 visit-privacy-native 两个实际 Windows WebView2 合成回归 exit 0。此前18套 P4/设置/交互 browser、S3c 12项与其他本机日志保留；物理 OS、真实供应商/许可/部署与正式发行单列。Q8 独立候选仍验，不合 main 或安装日用。详见 [本机接续证据](weather-final-local.md)。

## 2026-12-26 17:36 接续（本机天气独立候选，进行中）

- Codex 停在 98dd7e4 后接续：原未提交源码和新文件已独立保全；Broker 5 个文件单独本机提交 2664423。补 3 个合成边界后 RED 54 过 5 败，GREEN 106/106、Release --lib、fmt、diff 检查通过。真实供应商调用仍关闭。
- 当前 Web 417/417、vue-tsc/Vite 构建通过；OV3 合成原生定向 4/4、前端定向 5/5；七天隔离真实 WebView2 复跑全脚本 exit 0，原生导出目录独立核对 32 行/10 类、成员隔离与恢复对账。
- 原生范围恢复专项发现损坏加密头的错误码回归：预期 input.invalid、实际 storage.failed。保留失败记录，正在修正错误分类并重编复验；未把先前原生全量日志当作当前源码已绿。Q8 独立候选封包另行进行，正式许可、发行、main 合并与日用安装未执行。
- 详见 [本机接续证据](weather-final-local.md)。

## 2026-12-26 · weather-final 独立整合

[接续证据](weather-final-local.md) · 仅合成候选。受控 Broker 发送与取消按原始 transport nonce 绑定。不得以本轮回环测试作为真实供应商或部署授权。

## 2026-12-26 · P4 主线回归与天气重新设计独立候选（16:10）

- 桌面专项 PR #11 已合入产品树 7eb372d2be82e39308937abdeaf8615653e16032；[main CI 51914175473](https://github.com/ybochuan/HealthDesk/actions/runs/51914175473) 全部成功，含 P4 组合与 Release。既有 P4 正式联网、真实供应商、物理与授权门槛不变。
- 集中服务 W-S2 [64ec379](https://github.com/ybochuan/HealthDesk/commit/64ec379dda27cb5cc1e1293fa96adf23a05dc9ea) 独立候选已完成云端合成整合（412/412 Web，140项独立Rust，13定向Chromium脚本），旧直连/Key入口深层关闭，完整Tauri与Windows待验，真实服务仍关闭。
- W12 S3-A [79b6f1a](https://github.com/ybochuan/HealthDesk/commit/79b6f1a9ae15998bc8338dd2b1ba36f7dd4951da)历史完整性与当前权限分离；S3-B1 [2a2cde7](https://github.com/ybochuan/HealthDesk/commit/2a2cde7d0695dcab0698a577e32d23e629de8f78) 成员备份范围预检，已验619通过/0失败/4原ignore；Full保持兼容，HealthOnly、家庭v2、真实接收方授权不开放。
- S4a [9201403](https://github.com/ybochuan/HealthDesk/commit/9201403fb23a1c30d086e5f7cccfb10b50675b8e) 合成服务签名/同SQLite核销与防重放，Broker55/55、Release和冻结C契约21/21。无真实发送/交付、TLS部署、供应商Key或费用。WA27 [OV1 2e29b09](https://github.com/ybochuan/HealthDesk/commit/2e29b09e8cd2900187a80571eeec37bfe6b34db5) 原生前7类导出投影已验，14类完整正式接口切换仍在独立开发。所有上述新候选均未合入主线或正式开放。

## 2026-12-26 · W-S4b 受控回环 TLS/原生响应合成合同（独立候选）

- 在 S4a-3 `b4b2780` 的独立候选推进固定服务身份 TLS1.3、临时 CA/SAN、唯一回环HTTP1.1报文、原始 bytes PoP、原 Broker持久预算/final sender与交付CAS、独立签名响应；新增实际 native wire/runtime/access guard 源码直编。真实回环定向18/18，原 Broker完整90/90，Release/fmt/normal依赖隔离及C21/21、validator通过；保留两批RED和末次真实过期/回拨故障复审，最后native交付按共享合成权威钟再阻断。详见 [S4b专项证据](weather-service/S4B-NATIVE-TLS-INTEGRATION-20261226.md)。
- 仅 cfg(test) 合成临时库/127.0.0.1随机端口/临时公钥证书，生产native/五家25产品/WA实际执行0不变，不真实调用供应商、不部署、不收费、不进main/日用。正式服务信任、注册/私有运营、独立恢复世代、真实跨主机时钟与 Windows/Tauri/OS 交付待另验。S4c继续按真实业务授权逐家核定，不启正式入口。

## 2026-12-26 · W-S2 共享天气切换与旧配置隔离（独立云端候选）

- 在独立 S1 合体 `5db3d80` 合并原生旧配置候选 `8454bd6`、UI `9ffb91d` 与已验当时主线 `7eb372d`，保留 Q1–Q8 及原候选树。实际候选在 native 编译固定 SharedService，旧直连、旧 Grant/jobs/传输/Key 操作和额度均闭锁；真实设置/工作台仅原生 disabled capabilities、旧元数据与本地偏好，cleanup=false。两处实际 RED→GREEN：原生旧合法授权仍可铸造，及 native air=false 合法 DTO 为 UI 拒绝。产品树 `2bfcf30ba2b61dfbb132d6af9e9e77802f3d3ab7` /`b06fc4cb`。
- 真实云端合成独立 Rust broker47、wire23（C真实51 vectors）、runtime22、owner5、legacy10、cutover33，六组测试和 release check exit0；C21+validator、静态21、错误码门禁18、最终Web412/412及构建 exit0；13个定向实际 Chromium 脚本取得通过，其中最终设置7、工作台3、W12历史16及Q4/Q7/support复验通过，先前 Q4 一次失败保留，不替代 Windows。
- 完整 core check 与 actual Accounts 测试因 isolated registry 缺 argon2 exit101；真实 Windows、旧可执行文件退出/防降级、WinCred、可信一次性 OS 定位、实际清理/HTTP/供应商身份许可与费用仍待验。WA36正式执行0、生产产品许可0；不改 main、不动日用、不真实调用供应商。不把 W12 S3 或 P5 算作本批。详见 [S2 实现、证据及后续门槛](weather-service/S2-INTEGRATION-20261226.md)。

## 2026-12-26 · Windows 本机 P5 前补验证据
- 本机主线 fb20490 完整默认 Windows Rust 610+53/0/4 及前端376/376，实际 W12 debug 合成脚本（旧本地 9e70100 补验纳入候选）通过；H41 普通就诊摘要/打印回调/CSV/JSON 无环境历史哨兵，应用锁/解锁和成员 A/B/A 不串档。另有云端 AI/诊断/R3 合成证据，不能冒充真实供应商或打印。
- [Windows 原生240个样本](evidence/pre-p5-windows-performance-20261226.json) 2/2 PASS，天气热/重开P95 0.152/0.888ms，AI历史热/重进 0.871/2.008ms，回环首读/最终交付 91.422/103.826ms。与真实 UI、外部供应商、权限/许可分开；原始证据见[本机专项](../quality/qa-local-windows-evidence.md)。P4真实开放仍未改变。

## 2026-12-26 · W-S1 云端共享天气整合及闭锁 owner（独立候选）

- 已正常合入 S1 native lifecycle、设置合成预览、W12 scope审查及后续闭锁 owner（四父 staging `a93a3ad`，owner `022482e` 原12 blobs逐项保留）。新原生命令默认 disabled，无生产 grant/HTTP；独立预览不挂载生产设置。错误码盘点真实 RED 后使用原生成器同步 491/1447/135，104码/26域/65旧串481迁移0残留不变。
- 最终云端实际 broker47/47（含3真实 broker↔Runtime 跨边）、native wire23/23（51 shared vectors）、Runtime22/22、Owner5/5、静态接线3/3、C21/21、Web383/383、实际Chromium5布局、Vue/Vite及四包Release通过。黄金、原截图不变。完整 core/真实Accounts离线编译缺argon2依赖 exit101，物理 Windows 未验；生产许可0、36项 WA正式执行0，UI挂载/旧入口迁移/W12实现/真实供应商/控制面待后续，不改 main/日用或触发远端完整CI。 详见 [整合验收及剩余门槛](weather-service/S1-INTEGRATION-20261226.md)。

## 2026-12-26 · W-S0 安全复审修补（独立合成候选）

- 以 `c984952` 审查并复现时钟回拨/None 下取消及撤权未持久化、恢复后旧 grant 得发送票/缓存；新增实际 SQLite 负写失败和持久 cache 篡改负控。11 组 RED exit101→GREEN 11/11；负操作同 BEGIN IMMEDIATE 不动 high_water/预算，正向仍严格时钟，负写未知后本实例/clone 闭锁，旧 revision/nonce 不复活。缓存按 producer 规范化与原 scope/row expiry 重验，非密码学防任意篡改。见 [独立复审证据](weather-service/S0-SECURITY-REVIEW-20261226.md)。
- 正常合入独立 C `7438e5a` 的两个 checker/test 文件，校准 1–96 ASCII、精确 UTC Z 0–3 小数；只读解析边界，A 仍产整秒、无真实 retryAt。最终实际 A 原26+跨7+新11=44/44、B 23/23（51 vectors）、C 21/21（原17+4）、两包 fmt 和 Release check、validator 通过。冻结黄金 SHA256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94` 与 B 原五文件不变。
- 所有生产源仍0获许可；失败的负向写跨进程/重启全局阻断必须独立控制面停机并权威读回，账本密码学身份/完整性、真实发送交付栅栏、W-S1/W-S2/物理验收另审。本轮只更新独立天气整合候选，无 main、远端完整 CI、本机、真实档案及供应商操作。

## 2026-12-26 · W-S0 A/B/C 云端合成整合候选

- 用户同意独立云端并行，不占本机 HealthDesk 收尾。以方案 `9854057` 正常无冲突多父合并已封存 A `4ebf04e`、B `405aebf`、C `47bee0a`，原25个不重叠 blob 核对且原独立分支保持不变。详见 [整合证据](weather-service/S0-INTEGRATION-20261226.md)；重复 golden wire 字节一致，SHA256 `7873334dc3782949e54d82f1f22d9c11345f31f3b91d109bee4e54f9f1bcfe94`。
- 真实 A producer→B native 跨边 RED 4/7，明确三处差异（全null、sourceAt+1800、240s TTL错误标签）；只修候选 producer，B原5文件不变，C原黄金不变，静态 checker 4项RED→GREEN校准至少一有效值/源时间/署名/数值界限。最终 A 原26/26 + 跨边7/7，B 23/23含实际51 vectors，C 17/17；两包独立 Cargo Release/格式与 C validator 通过，全源生产许可仍0。真实临时SQLite/100并发/子进程中断只为合成证据。
- 尚未接入生产 HTTP、原生IPC/owner/设置、旧直连下线、W12授权备份及真实供应商、费用、署名与部署许可；WA正式验收不冒称已通过。此候选不进主线、不启动远端完整CI、不改日用及真实健康档案，待 W-S1 / W-S2 与主线独立收尾。

## 2026-12-26 · 天气应用级服务账户决策（方案，未实施）

- 用户确认五源统一应用级受控身份/全应用预算，废止逐用户天气 Host/Key 接入方向。新增 [可执行改造方案](28-E2天气应用级服务账户与气象代理改造方案.md)：实际原生/前端改造矩阵、独立网关部署、合成接口契约、权限与密钥轮换、配额/单飞/缓存/撤权、迁移与 UI、W12 独立留存和家庭授权私人备份/恢复、WA0–WA5 与 36 项验收。AI自带Key不变。
- Visual Crossing 公开条款和本次供应商澄清支持按约束的应用内服务方案；具体免费硬停付、长期私有备份与授权跨账号恢复/导出等待逐项核准，不能推及其他供应商。用户明确确认家庭私人备份/授权接收方跨账号恢复按加密、授权、署名及不公开再分发推进（产品决议并非供应商进一步授予许可）。未确认源不新增 W12 历史或输出；已有档案保留不动，明确核心健康档案备份范围，不冒称完整。
- 本轮只更新决策/工程计划，未修改运行功能、未接入或申请云服务、未测试真实上游、未开启天气。WA 测试全部待实施；历史候选与既有验证证据保持原语义。

## 2026-12-26 · P5 前专项云端补验（整合中）

- [收尾账本](../32-P5前桌面收尾与验收账本.md)：Linux 真实 SQLCipher 原生业务专项 A21 2/2，W12 H40 2/2、H41 3/3（AI/诊断/R3 及400负控）、H42/H43 3/3（两成员51条分页、清单限额、合成撤销许可）；独立 harness 不编译 Tauri/OCR，不当完整 Windows 证据。
- P4 [两轮原始样本](evidence/pre-p5-native-performance-20261226.json) 合成原生2/2各轮；缓存重开P95≤1.064ms、最近报告重进≤6.120ms，回环首包/交付/取消确认与后台停止分别记账。Windows端到端/实供费用/源许可、多城市正向/1GiB实物、H43带历史档明确剔除回退待验。不改真实功能默认值。
- `98b427f` Linux 实际 SQLCipher 合并原生源码核对：609/0/4（其中两项性能忽略已另跑），152.05s；不含 Tauri 和一个 OCR 原生用例。非完整 Windows CI。

## 2026-12-26 · W12 本地收尾复验（Dot）

- 从本地候选 e3af54d 接续 Codex 未提交的页面许可、同日测量关联、备份失败负控及组合 CI 接线。单员 W12 备份先同步暂存文件、提交绑定精确文件和 manifest 的账户回执、再发布；普通成功审计独立且只在发布后写。回执失败不发布，回执已提交后进程中断不制造可见坏备份，重开清理未发布暂存；已有备份字节不变。非 W12 旧档路径保持可用。
- 原失败用例、真实子进程 backup-bound 边界 RED/GREEN 及普通成功审计失败负控通过；W12 定向 16 项通过（容量另跑）；全量 Web 375/375，Rust 默认 602+49、组合 614+49（均另有2项忽略，容量显式运行），默认/组合构建、组合 Release check、错误码检查通过。
- W12 独立候选 Windows WebView2 w12/v2/w12-pressure 三组通过，P4 浏览器 15 组全部退出0。满容量四组原生 P95 4–74ms，82页525ms，备份14.78s/恢复22.23s；屏幕列表连续/重启 P95 38/44ms，详情17/19ms。证据见 [W12 本地候选验收](27-W12本地候选验收.md)。
- 本轮仅合成账号和隔离随机目录，未更改日用安装，真实来源仍全部拒绝。物理 OS/许可、完整外发哨兵、复杂导入组合、家庭总体压力、D6/P5/A21 分列待验，不冒称生产开放。此处记录实际本地结果；最终 main 集成与远端 CI 另核。

## 2026-12-26 · W12 本地候选 T2–T6

- 四表及审计、容量预留、关系分页、单员与家庭重建、注册后中断恢复、页面代次与原生最终授权已接入。工作台和设置页仅在有原生能力时显示历史。合成天气仅限专用模式。
- [本地证据](27-W12本地候选验收.md) 记录压力集、已测边界和未验项。定向原生 24 项通过，另 1 项压力用例独立执行通过。前端 375 项通过，构建通过。w12 与 w12-pressure 专项 WebView2 均有 HD_SMOKE_PASS。满容量列表连续/重启程序各 30 次 P95 为 29/32 ms，详情 17/17 ms。
- 待最终组合回归、独立复核。尚未合并、推送或安装。真实来源、物理授权、A21、D6、P5 分列。

## 2026-12-25 · W12 T2–T4 本地候选验证中

- 新增容量预留、作废/恢复、关系与分页、成员及家庭受控复制与发布复核。隔离调试版引入成员原生授权和一次性确认，合成发布仅限专用 w12 模式，五真实来源继续拒绝。
- 本地 cargo test --offline --locked --manifest-path p1/core/Cargo.toml --lib -- p4_weather_history p4_weather::history 通过 21/21（.p0/w12-current.log）。仍需完整回归、独立复审、界面和容量压力验收，未合入主线。

## 2026-12-25 · W12 T2 第一批，尚未交付

- 可选四表和索引按受控 DDL 比对 sqlite_schema，档案打开检查完整集合，旧库不创建、不改版本。真实临时 SQLCipher 覆盖整体创建/回滚/重开，拒绝额外索引、触发器、改列、缺表、旧版本带表。复制路径遇到带表档案暂时明确拒绝，避免缺失域被静默跳过。未接入任何产品写入口。
- 合成事务验证初始启用/保存审计、重复来源不改写、冲突拒绝、撤权回滚、规范化载荷摘要与索引和事件篡改拒绝。仅支持初始 enable/save 事件，尚未实现完整保留额度、作废、链接、分页和双恢复；事务 gate 为测试调用，T4 仍须实际原生最终授权。五真实来源 deny。
- RED 缺 layout/create/store（.p0/w12-layout-red.log、w12-save-red.log），GREEN cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib -- p4_weather_history p4_weather::history 15/15（.p0/w12-t2-final2.log），cargo check 同清单 --features p4-w12-history-candidate 通过（.p0/w12-t2-check.log），错误码 --sync/--check 仅文件数 127→129，原有测试 18/18，490/1426 不变。130f261 的 CI 已取消；d22f565 运行 51786869017 最近查询进行中。

## 2026-12-25 · W12 H31–33 合成 owner 复审

- 保留 130f261 计数修复。独立源码审查发现旧菜单清理现槽、交付期间过期、预取回拨问题。实际 RED 11/13（.p0/w12-review-red.log），移除外部 bool 交付及安装/修订/时间入参，原生成员、设备城市/暂停、来源修订和安装重读，最终交付前后双钟与会话重验。独立复核后补固定合成城市、时区及冻结同采时。仅 cfg(test) 自有源，不授予真实供应商许可。
- 独立 60s 预览许可旋转、取消、到期重预览、单次消费，旧菜单、重新进入、锁定和暂停再恢复均有负控。分字段检查署名/许可/获取时间与来源身份。cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib p4_weather::history 13/13（.p0/w12-owner-final.log），功能隔离 7/7、错误码检查通过。51785255537 查询时进行中。
- 合成 owner 不对日用暴露。真实来源五项 deny；持久成员开关、业务 IPC、真实终态、物理环境仍待。下一步 T2 可选四表与重建保护。

## 2026-12-25 · W12 候选错误码门禁修复

- run 51784005091 在 Web 阶段 369/371，两个错误码测试仍沿用旧非错误字面量计数 485/1418；W12 新增 modelEstimate、modelInitializedAt、modelIssuedAt、observation、observationAt 五个合法来源时钟标识，登记表已同步为 490/1426。仅同步测试的固定清单基线，保留完整扫描、白名单、65 个旧码/481 处迁移与负例校验，未修改产品源码。
- 本机复现 16/18，修复后错误码测试 18/18；完整 Web 371/371，error-codes --check 104 码/26 域/65 旧串/0 剩余通过。重新触发候选 CI；完整原生、组合门禁待终态，不据此宣称 W12 已验收。

## 2026-12-25 · W12 T0/T1 原生内核候选

- history.rs 收窄至模块私有。自有合成源经原生成员激活、单槽请求、交付检查、随机一次句柄，重入覆盖、锁定与回拨失效。固定字段规范摘要与来源身份分离、毫秒溢出/值冲突拒绝，五真实源无存档权。5 个天气枚举加入非错误白名单，未新增错误码。
- RED 缺 Deadline/PublishedHistory 与 keys 等，GREEN cargo test --locked --offline --manifest-path p1/core/Cargo.toml --lib p4_weather::history 12/12。后续收窄 freeze 可见性并改为先验成员再接收，--features p4-w12-history-candidate --lib p4_weather 171 通过、1 原有忽略。node --test p1/web/tests/p4-feature-isolation.test.mjs 7/7，E0 check-contract 与 error-codes --check 通过。证据 .p0/w12-{red,green,keys-red,keys-green,weather}.log。
- H35 基于 29b402f 独立 Windows debug build、关闭开关实启 exit 1 且两个目录不存在，加载 .p0/p1-env.ps1 后显式开启的 V2 合成桌面注册与布局通过；同 feature cargo check --release 通过，未打包。证据 .p0/w12-{build,release,v2}.log 与 .p0/w12-start.err。
- 未完成 H31 业务终态接线。当前 final_delivery 为内核回调，安装与设置 revision 仅合成传入，尚待实际 owner 重取、生命周期和持久开关接线、独立复审。真实 owner 没有合规 Snapshot，不可从旧票或缓存补造。尚未开始四表、恢复、IPC 和 UI。旧 SHA 的 run 51779497158 最近查询仍进行中。

## 2026-12-25 · W12 T0 启动隔离子项

- 从 main 251fa94 快进后分支开发。Windows debug 独立 p4-w12-history-candidate 需要 HEALTHDESK_W12_CANDIDATE=1 与 32 位十六进制 HEALTHDESK_TEST_ID，在 Builder 前校验数据根、WebView2 目录并获取 RootLease。仅依赖系统 COM 功能。
- node --test p1/web/tests/p4-feature-isolation.test.mjs 先失败 3 项，后 6/6（静态 1024+8）。首次独立实编缺 COM 已修复。cargo test --offline --locked --manifest-path p1/core/Cargo.toml --features p4-w12-history-candidate --bin healthdesk session_runtime 8/8（本机 .p0/w12-session.log），node p1/web/scripts/error-codes.mjs --check 通过。
- H35 仅部分验证，未验 Release 与实际窗口启动。T0 发布桥、T1–T6 与实机待办，五真实源继续关闭。

## 2026-12-25 · 常设回归门禁 PR #10 合并完成

- 18:43，PR #10 按用户明确批准合并为 `f78f2bd7b9ba3aeb20188146f49867f5bb877f62`。独立 PR run 51766332063 所有步骤 success：369/369 web、14 套 P4 browser +7 通用 browser 全过、7/7 打包与7/7隔离工具、582+48 默认 native（1 ignored）、155 network/263+48组合（1 ignored）、build 与 Release check 通过。合并后的 workflow blob c96413463f5d3bbe9fdac543b62cd5e967db46eb 与绿灯 PR 一致；W12 v1.1 两份资料及 AGENTS/两进度完整保留。main push run 51772428406 已实际触发，尚在运行。合并未修改产品源码、未触日用/真实数据/网络开关。
- 当前交接：用户要求 Codex 新会话先核对本地工作区、快进 main，再从最新版新建 W12 独立候选分支按 v1.1 T0/T1 先行；真实厂商与实机仍关闭待验。


## 2026-12-25 · 常设主线回归门禁候选

- 依 [主线持续回归门禁](24-主线持续回归门禁.md)，新增 Windows 2025 自动 main/PR 回归（仅源码/测试/契约/生成表变化触发，支持手动）；完整历史、只读 contents、不持久化 checkout token、同 ref 同事件旧运行取消。动态执行全部 P4 browser（当前14套），另跑7套通用 browser，复用最终全绿 Windows 默认原生含 OCR 与显式组合 feature 命令。
- actionlint 1.7.7 与 PowerShell 7.5.4 实际解析4个步骤，无语法错误；静态核对 main/PR 路径一致、权限、全历史和14套范围。产品源码未改；候选实际 GitHub CI 尚待终态。物理 Windows/真实厂商/许可、W12、E0冻结、D6/P5 不改变。

## 2026-12-25 · 主线合并后查漏补缺

- 以 `2f7b69f9397860afa9a58d940444614990fb9e17`（842 个受控文件）独立完整历史复核；[最终绿灯 CI 51753721562](https://github.com/ybochuan/HealthDesk/actions/runs/51753721562) 与主线产品/测试源码一致。77 个远程分支（main + 34 业务 + 42 CI），31 业务已是主线祖先，3 个历史非祖先分支的修复或证据已有移植记录；不重复合并，不删历史/CI。
- 最新 CI 未重跑的 6 套天气浏览器专项全部补齐，17/17 实际 Chromium 合成场景通过；前端 369/369、Vite 21.00s、PowerShell 7/7、打包契约7/7、错误码与 P4 冻结模板复验通过。没有真实厂商请求、费用或健康资料。现行交付及残余验收详见 [主线查漏补缺与剩余验收](23-E4主线查漏补缺与剩余验收.md)。本轮产品源码未修改，补正 AGENTS 的 S5、E3b-3 和主线状态。
- 发现主线现有 8 个 workflow 仅监听历史专用分支；本次主线 SHA 没有 push workflow run。下一项建立常设主线/PR 回归候选（前端、全部 P4 browser、默认原生及组合 feature、契约与隔离工具），与实机、签名、外部许可严格分离；不把临时 E4 runner 直接合入。A21 恢复后的旧导出许可专项、P4 P95/取消性能样本、真实 OS/厂商/W12/预警/D6/P5 继续明确待办。

## 2026-12-25 · W12 三路源码复审与 v1.1 方案定稿（未实施）

- 用户授权 6.3 Astra Ultra 后端限制自动回退，三路 6.2 Ultra 独立基于 main `b293b56` 核实 native published receipt、账户/成员与双恢复、前端入口和健康 source revision。初审存储8.3、UI8.0；实际尚未实现W12，无已开放P0。补正后的 [v1.1专项方案](25-W12成员环境历史与健康关联实施方案.md) 与 [独立审查收口记录](26-W12源码审查与方案收口.md)：四表（追加审计）、T0 sealed typed 句柄与真实到期、source_key+digest、最后 OS atomic 授权点、单员认证清单与完整 stage SHA、CopyIntent/崩溃后重验、合法旧版本关系、原生反查/精确跳转、成员独立设置与compact零成员历史IPC、导出正常路径边界、容量/游标/实测门槛。方案三路复核收口9.5，新增H31–H44，共44条 notRun，E0冻结85项保持原状。仅修改docs/PROGRESS/AGENTS，未修改产品源码、未实际调用厂商或触日用档。T0/T1合成协议可独立开工，其余真实许可、实际Windows和性能仍待。

## 2026-12-25 · W12 初版方案（历史记录，已被 v1.1 取代）

- 用户确认继续细化 W12，按 9.5 设计目标形成 [成员环境历史与健康记录关联专项方案](25-W12成员环境历史与健康关联实施方案.md) 与 [分任务执行计划](../superpowers/plans/2026-12-25-w12-member-environment-history.md)：公共缓存／成员加密快照／健康记录关系分离；原生可信源时钟、稳定记录身份、授权版本、一次性60秒票，三表固定 DDL、事务和单成员/家庭双恢复同阶段；温湿度基础字段、日期/城市/来源/口径、历史页及趋势对照、紧凑深浅双语、P95目标、30条独立验收 notRun。
- 现有 history.rs 五真实源仍无留存许可，禁止真实数据入库；合成底座可独立开发，不开放默认联网/日用、不改原健康记录、不推断因果。W12-1来源门槛、W12-2原生持久化与双恢复、W12-3 UI、W12-4时间线/历史产品、W12-5逐源实际许可验收；待 A21/主线 CI 收尾后按计划推进，本轮仅文档，不修改产品代码或标记任何实机验收通过。

## 2026-12-25 · E2/E4 主线整合收尾（候选默认关闭）

- E2 冻结候选 `6dfa8b1`：[Windows CI 51740270097](https://github.com/ybochuan/HealthDesk/actions/runs/51740270097) 全绿；363前端、7打包和7隔离工具、582默认原生+48 bins（1 ignored），155网络、263 P4+48 bins（1 ignored），单和风6、WeatherAPI5、定位8；默认与候选构建及Release检查成功。
- E4 第一轮 `1f7befb`：[51719403489](https://github.com/ybochuan/HealthDesk/actions/runs/51719403489) 全绿；333前端、387原生+45 bins、101网络、110 P4、构建/Edge。补录历史文档分支 `34afc0c` 的验收证据。E4 第二轮产品候选 `a0e1a9a` 包含完整 E2；独立 CI `35d7400` 的 [51753721562](https://github.com/ybochuan/HealthDesk/actions/runs/51753721562) 全步骤 success。实际日志：369/369前端、7/7打包、7/7隔离工具，Vite 18.19s、Edge；默认Rust 582+48（1 ignored）、P4组合155网络、263+48（1 ignored），debug build 与 release check 通过。Windows 2025 非管理员 Medium integrity（S-1-16-8192），8/8隔离 WebView2 逐个 exact mode/flow/退出码0及 HD_SMOKE_PASS：settings-center、p4-settings-default、p2-week、d5-week、b-line（D4）、family-backup、reference-display、reminder。EXE SHA256 582EBD2B6A5535EBBEE23A0D6DE57371960B8755D99A2DC071A5791E9C3DC6D8。
- 前两次 CI 的真实失败保留：51744121055 浅克隆致隔离工具未知祖先（改 fetch-depth:0）；51746675179 七组正式通过，提醒断言通过/退出0但缺 HD_SMOKE_PASS。信号退出 child.exitCode=null/signalCode 非空，重复 stop 等待已经发生的 exit；修复统一 cleanup 检查 signalCode，实际子进程回归 RED→GREEN，完整 CI 第三次验证 8/8。迁入已测两份测试脚本，不将临时 CI workflow 或 runner 合入产品。主线树的产品及测试代码应与 `35d7400` 一致，只有验收记录与 CI 临时文件不同。
- 历史分支复核：旧更新 `16adcbc` 四提交已逐项移植到 `integrate/windows-app-update-20261222`（后经 `d7cd400` 合入，仍默认关闭）；旧审查 `b7a1cd0` 的通用修复经 `81e777b`、剩余报告参考缺口经 `f8c608d`/PR #4 `3e96c65` 整合，保留已演进主线，不整体重复合；`34afc0c` 仅两份进度文档，证据已补录。CI 专用分支与历史分支暂保留，避免误删尚需追溯的验收记录。
- 用户批准候选整合到 main。真实供应商/费用/WinCred、Windows 物理定位权限/锁屏/休眠/DPI、WX-01–12、完整 OCR matrix、W12真实历史与官方预警、MET 本人条款/Visual Crossing正式许可、P5/D6仍待，E0冻结85项保持 notRun。候选编译开关、联网默认关闭及所有一次性授权不变；本地日用未覆盖，未接触真实健康档或真实 Key。

## 2026-12-25 · E4 第二轮组合验收（E2 实机延后）

- 基线 `6dfa8b1` 包含第一轮 E4 修复，另建独立候选。用户不在家，E2 WX-01–12 待办，暂不启正式联网，不阻断 E4。[E4 第二轮计划](../superpowers/plans/2026-12-25-p4-e4-second-round.md)、[验收账本](10-E4整合验收账本.md) 增量记录。实际 6.3 Ultra 仍遭账户拒绝，按用户授权回退三路 6.2 Ultra。
- 模型连接测试真实浏览器复现：键盘打开确认，activeElement 正确但屏外/被裁剪，原两处 focus({preventScroll:true}) 导致。最小修复使用 focus()，确认或计费勾选框及取消回跳均可见；旧版 RED，修复版 GREEN。未修改发送/权限、数据结构、Key 处理。
- 1280×720 四种语言/主题组合加入 P4 设置、模型探测、分析工作台、分析发送、多产品天气、定位选项共六套现有真实 Chromium 合成浏览器；继续保留既有宽窄、键盘、减少动态、无外发、费用同意、切源/过期与失效断言。默认生产 dist 增加设置无 P4/P5 业务 IPC、更新默认关闭、参考阅读独立滚动的 1280 代表场景。Cargo dependency closure 5 项，涵盖512天气/定位/夹具组合、8 AI 组合、默认不启用及负控；只证明 manifest，不是520次编译。
- 基线 Web 363/363、Vite 23.36s；整合 Web 368/368、Vite 24.29s、打包7/7、错误码104/26域/127文件/485非错误标识、E0 85 notRun +5负控。实际 Chromium 合成复验13套/77组：P4 设置7、probe8、analysis workbench8、analysis send8、多产品天气7、定位7、设置集成4、设置业务2、参考库5、参考焦点1、程序更新6、V2 2、modal-keyboard12；各 suite exit=0。预装 Chromium 壳缺失，官方 Playwright CDN 请求失败，改用 npm @sparticuz/chromium@143.0.4 解压后的 Chromium 143.0.7499.0 运行，无系统安装。
- E2 709d574 [Windows CI 51735097266](https://github.com/ybochuan/HealthDesk/actions/runs/51735097266) 终态全绿（默认561+46、候选网络153/P4 239+46、release check；1 ignored）；6d26ac7 [Windows CI 51737824763](https://github.com/ybochuan/HealthDesk/actions/runs/51737824763) 终态全绿（567+46、155 network、248 P4+46、单和风6/WeatherAPI5、release check；1 ignored）。最新6dfa8b1 默认含OCR及构建成功，显式候选仍待 CI；真实 Windows/供应商/配额及 W12、正式警报、P5/D6 均不据此改状态。
- 下一步独立 hosted Windows 合并 AI+weather+location feature 编译/测试、尝试非管理员 Medium integrity 真 WebView2 8组明确模式并核对 HD_SMOKE_PASS，物理系统及全量 OCR matrix 另验；失败如实登记。未接触真实健康记录/Key/收费/位置、main/日用不变。


## 2026-12-25 · E2 Windows 合成回归阻塞定位与夹具修复

- [Windows CI 51723567033](https://github.com/ybochuan/HealthDesk/actions/runs/51723567033) 前端/Edge/错误码/契约及 OCR 准备成功，默认 Rust 470 通过、3 失败、1 ignored；显式 p4 候选 191 通过、同3失败、1 ignored。实读 job 159895760090：两次均为 Windows socket 10035 / WouldBlock，失败在 `p4_air_live/tests.rs` 合成服务接收、429 的同一夹具及 `p4_weather_live/tests.rs` 合成服务接收内，尚未到实际供给商或原生 Windows 位置的构建/实测。
- 根因是 Windows 接受非阻塞监听器连接可能继承 nonblocking；测试夹具直接 read_exact，设置 timeout 不会切换阻塞模式。参照已有 network_policy transport 测试，显式将 accepted socket 置为阻塞并设读/写有限期；监听器仍非阻塞有界 accept。不变更生产传输、不改断言、不降级、不忽略失败。Linux 隔离定向天气6/6、空气6/6（1 历史公开样本 ignored 前轮单验通过），再跑 Windows 独立候选 CI；未合并 main/日用，未启用真实供给商。

## 2026-12-25 · E2 多天气通道目录与 WinRT 定位候选（独立分支）

- 五种数据源在设置中心可选择：Open-Meteo、QWeather、Visual Crossing、MET Norway、WeatherAPI。原生设备级 CAS、严格固定目录和旧票失效；切换未接通的商业来源会阻断请求而非回退。展示双语许可/额度/功能/连接状态；不注册、不付款、不保存真实 Key。
- QWeather 新版 v1 固定专属 Host 公共天气/空气及独立官方警报 wire、有界 gzip；Visual Crossing 15 天固定城市候选；MET Norway 可变预报 period；WeatherAPI 1–3 天免费能力及严格缺测。仅用于合成契约和解码测试，不上线四家真实供应商，不伪造源采样、源时间或超计划能力。原生历史保存门槛仍只允许合成验证，真实长期保留权未取得。
- 独立 debug WinRT 一次定位候选（已保存意愿、前台系统授权、只提出审核公共城市、再次显式保存才改变设备偏好；锁/休眠/撤权/会话代次拒绝迟到、无精确坐标转发/持久化）。使用真实 windows 0.62.2/windows-future 0.3.2 对 WinRT adapter 交叉 MSVC 类型检查通过；外围 stub，不等同完整 Tauri Windows 构建或实机。
- [完整边界与商用接入顺序](14-E2多供应商设置中心与接入边界.md)；[天气历史保存门槛](13-E2b-15成员天气历史保存门槛.md)；正常 Release、main 和日用安装未启用。下一步实际认证、服务条款/配额和真实源物理验收；QWeather 首选，其他各自独立，不能以静态目录或合成测试宣称 E2 完成。
- 根整合：真实 SQLCipher 隔离 Linux 全库 470/470（1 OCR 排除、1 公开样本 replay ignored；前轮真实 replay 单独通过），前端 347/347、Vue/Vite 39.66s、实际 Chromium 25 组；错误码104/26域、442非错误字面量/1295次/117文件，E0 85 notRun+5 负控，打包7/7。Windows 完整候选 CI 与物理权限/真实商用来源另验，不作为已通过。 收尾独立审查修复安装标记遗失误重建及切源/撤权竞态，地点5/5、provider19/19、来源排序3单测+3浏览器复验通过；商用四源排前，原保存值不改。另 E4 第一轮独立 Windows CI 51719403489 全部通过（默认原生含 OCR、分析候选、Edge 与构建），物理 WebView2、真实来源不作通过。

## 2026-12-25 · E2b-12 空气质量开发候选、定位/预警内核与商用来源评审

- 继承 E2b-11 bb3416a，p4-air-live-candidate 独立 debug 逐次确认一次固定 CAMS global 公共空气 GET，先原生真实账号/安装/设备修订/OS 检查，分离天气许可、最大一分钟一发、单次交付、无额外 Key/真实精确位置/健康档/缓存。US-AQI 明示非中国量表，PM2.5/PM10 μg/m³，当前中国花粉不支持而非零，按模型有效小时独立失效；双语来源署名和明确未知，普通版关闭。
- 新增独立纯 Rust 定位内核（15 定位+11 现有 grants 合成红绿；已允许 OS 权限才取得一次性 grant、迟到/边界/精度拒绝，仅 City），QWeather 独立 transient wire decoder（新增10+7既有预报合成测试，完整署名和多替代ID、不把零结果当全市无警，尚无实际 Host/Key/网络/通知）；非真实 OS 定位或官方来源验收。E2b-11 公共源固定深圳直接匿名采样和真实解析通过，追加 native owner 实际公共端点试发 ai.networkUnavailable、云端 direct DNS 未解析而有代理，未绕过安全，Windows 真实网络待。
- 根整合 Linux SQLCipher426/426（1 真实OCR排除，1 公共天气样本 replay ignored 前轮单独过；独立空气公共样本 parser1/1），Web341/341，vue-tsc/Vite36.96s，实际 Chromium19组；错误码104/26域/108文件、428非错误字面量1251次，E0 85 notRun+5负控。用户优先商用免费接口：QWeather 中国、Visual Crossing 历史、MET Norway 全球预报候选、WeatherAPI 短预报备用；各自服务许可/额度及实际认证、保留/导出另核，Open-Meteo free 仅个人非商业。文档：[E2b-12 与商用来源](12-E2b-12空气质量与商用来源评审.md)。下一步 WinRT 位置实际接线、QWeather 原生专属 Host/Key/有界gzip和通知门槛、历史授权快照；当前 main、日用与真实档未动。

## 2026-12-25 · E2b-11 公共天气真实源开发候选

- 继承 E4 独立修复 1f7befb，增加独立 debug-only p4-forecast-live-candidate。深圳/北京公开参考点（不是设备位置），三条固定 HTTPS GET 逐次明确同意，原生授权期限/暂停/切档/切城、精确 native task 与交付重验；禁自动网络、重试、真实 Key、健康数据、持久历史。Open-Meteo 非商业开发用途并完整署名，当前模型估计不可冒充实况；未知官方预警不显示无警。[说明与许可](11-E2b-11真实公共天气候选.md)。
- 直接匿名公共深圳三产品真实响应成功，1/24/7 及单位/时区正确，原生 decoder 离线 replay 1/1 通过；真实源与受限 transport 端到端独立验收。新原生 5/5（冻结 HTTP 实际回环、无多余 headers、单次、ABA/锁、缺报/取消/迟到），合并 Linux SQLCipher 389/389（1 OCR 过滤、1 真实样本 replay ignored；后者单独1/1），Web337/337，Vue/ Vite build39.27s，Chromium 16 组（live3、weather3、synthetic4、settings3及settings-integration3），错误码104/26域/103文件/416非错误标识，E0 85 notRun+5负控。此轮未运行真实 Windows/Tauri/OS 定位或真实成员外发，未修改 main/日用。公开天气原生实接补验另记。
- 下一步空气质量独立候选（CAMS global，US-AQI，花粉中国缺测）、Windows 定位、官方预警及通知、许可历史快照；并行完成预研不等于真实源已启用。保持 E4 CI 独立。

## 2026-12-25 · E4 第一轮集成审查（独立候选）

- 基线 aec0da5，用户明确同意继续 E4；按其许可 6.3 Astra Ultra 实际启动被账户拒，回退三路 6.2 Ultra（天气、AI/网络、跨模块）与主任务整合。逐项独立 [85 项验收账本](10-E4整合验收账本.md) 保留 E0 notRun：56 项合成覆盖、23 部分、6 待实现/实机/供应商，非正式验收百分比。[执行计划](../superpowers/plans/2026-12-25-p4-e4-integration.md)。
- 天气 40 天远期预警原定时器 3452339441ms > 2^31−1；实际 Chromium RED 后有界计时、保留历史结束/撤销与时效和切城清理，四组 GREEN。增加空气/花粉缺失、显式 null 与实测 0.0 经过真实 SQLite decode→cache 往返。
- AI 历史仅来源重新核对会在参考库更换后错误允许导出；RED 新用例失败后 native reference version+generation 绑定许可，缺失/撤回/换代/ABA/交付暂存中失效拒绝且旧快照仍可离线回看、删除；referenceCurrent 分离 sourcesCurrent，浏览器四组独立通过。增加删除派生前后原报告 metadata 与 PDF bytes 等值。结果界面明确实际用量/费用未知，实际模型不核账、未外发；probe 浏览器旧 dist RED 缺少 usage label，最终合并两语通过。
- Windows smoke 模式拼错曾默默执行默认；现保留 41 路明确模式和未设置/空默认，拒绝其它非空，成功清理后输出模式/flow 标记。settings-center 原先仅 isVisible 即误点窄窗菜单，复用已验证等待 helper；定向 RED/GREEN 与 7/7，未启动 Windows 程序。实际模式/产物 SHA/隔离数据根及 OCR 合成外部样本另验，不把默认通过当完整专项。
- 基线 aec0da5 本轮 Web330/330、编译28.79s、原生 Linux382/382，12 个实际 Chromium suite / 50 组通过（P4 settings/probe/analysis/send/weather、settings integration/business、program-update、medical-reference、modal-keyboard、window-shell、v2）。合并后 Web333/333、vue-tsc/Vite18.62s、真实 Linux SQLCipher384/384（58.81s，1 真实OCR排除；隔离副本 fail-closed OCR stub、去掉不可运行 Tauri/ONNX 依赖；无 Windows 原生 main 或 WinCred 执行），6 个 Chromium suite / 22 组（probe/send/forecast/analysis-workbench/weather-workbench/settings-integration）通过，打包7/7、错误码104/26域/102文件/412 非错误标识/1189 次、旧65字面量0，E0 85 notRun+5 负控、脚本语法及 diff 均通过。错误码注册表初次因新 referenceCurrent 字面量失败，明确归类为非错误字段并同步盘点后全过；V2 原型原脚本固定 Edge（云端无 Edge），本轮真实 Chromium v2 UI 回归过但未运行该原型脚本。
- 022af3e 旧 Windows CI 51577427514：native 380+45、候选 101/103 两组及构建通过，默认和 transport 两个 hosted CDP 失败；该同一候选本机五种独立构建与真实 WebView2 合成冒烟 5/5 已通过（2026-12-24，非真实供应商/OS 锁屏或休眠）。最新候选单独 Windows 原生/Edge CI，物理 WebView2 暂待本机上线；D5/D4/设置/备份/更新/参考/通知最新实际 Windows 组合待账本复验。main/日用和真实健康档案不改，不开放真实供应商/定位/通知/计费或 P5/D6。

## 2026-12-25 · E2b-10 预警状态与来源展示的隔离验证

- P4Forecast 在隔离预报卡新增合成预警区，只接受 source=synthetic 的 city-point 公共参考点范围并显示来源与范围。只有来源明确报告无预警且在 15 分钟有效期内时才显示“来源明确报告无预警”；缺报、不可用、无效或过期均显示“无法确认当前预警”，不当作无预警。分别显示生效中、已撤销、已到期、尚未生效及数据已过期；撤销或替代后的旧公告不再有效，换城或重读清空旧公告。定时器在预警起止与数据过期时刷新，不自动联网。
- 验证：npm test 330/330，node p1/web/scripts/error-codes.mjs --check，node docs/p4/check-contract.mjs；forecast-smoke 与默认前端构建；cargo test --locked --offline --manifest-path p1/core/Cargo.toml --features p4-forecast-smoke（385+45）；隔离与默认 cargo build；node design/v2/check.cjs；p4-weather-workbench.browser.cjs 与 p4-forecast.browser.mjs 四组视口。按 E2b-7 隔离步骤使用 .p0/e2b10-final-web 运行 p4-forecast-smoke，中文浅色 1440×900、英文深色 853×480 WebView2 模拟视口及真实 IPC 流程通过，覆盖深圳 active/withdrawn/ended 与切北京清空旧公告；过期状态由 p4-forecast.browser.mjs 的 16 分钟快进覆盖。默认版 p4-settings-default 和 v2 桌面回归通过。日志 .p0/e2b10-final-*.log。
- 合成展示未开启真实天气、定位或通知，未更新日用安装。真实预警源的许可、覆盖、签发时刻和推送投递仍待独立验收；下一步仅在隔离候选用合成数据继续验证，不接入真实预警来源。

## 2026-12-24 · E2b-9 按城市日期查看逐小时预报

- P4Forecast 复用原生已验证的本地零点与连续小时序列，仅支持当前 UTC+8 两城，以当日零点至次日零点的左闭右开区间筛选。无逐时产品时日期仅作文本，超出覆盖范围与缺测分开显示。显示选中日期和时段数，选中后焦点转至逐时区，单时段不执行横向翻页。重读、换城或修订改变清除选择，不跨版本填补，也不改变既有过期标记。
- npm test 327 项、P4 契约、错误码检查、普通与隔离前端及原生构建、node design/v2/check.cjs、p4-weather-workbench.browser.cjs 通过。p4-forecast.browser.mjs 四组视口验证 23:00 起始的 1+23 分段、午夜缺测、选中态与键盘焦点、超范围、恢复全部。按 E2b-7 的隔离步骤使用 .p0/e2b9-web 运行 p4-forecast-smoke，中文浅色 1440×900 和英文深色 853×480 WebView2 模拟视口通过，覆盖北京缺少逐时产品的入口隐藏。默认版 p4-settings-default 和 v2 桌面回归通过。日志 .p0/e2b9-*.log。
- 合成展示未开启真实天气、定位或通知，未更新日用安装。下一步 E2b-10 先用合成预警验证来源、发布范围、撤销和过期状态，不将缺报显示为无预警。

## 2026-12-24 · E2b-8 首页天气摘要与工作台联动

- 仅 forecast-smoke 模式在首页天气按钮内使用 P4WeatherWorkbench 和 P4Forecast 的紧凑视图，复用原生设置重读、会话代次检查与各产品时效。摘要明确显示合成标识、城市、模型估算有效时刻和天气，过期不显示温度与天气状况。离开首页、打开设置时卸载，返回重新读取，未新增持久存储或原生命令。
- 按 E2b-7 步骤构建到独立的 .p0/e2b8-web，运行 p4-forecast-smoke。WebView2 验证回车进入详情、北京缺报、深圳收藏切回、暂停和恢复后的首页重读，以及锁定后迟到结果。覆盖 1440×900 中文浅色和 853×480 英文深色模拟视口。测试只用合成资料，未安装日用版。
- npm test 327/327、P4 契约、默认和隔离构建、node design/v2/check.cjs、默认版 p4-settings-default 和 v2 桌面回归通过。p4-forecast.browser.mjs 四组视口验证首页过期与锁定清理，p4-weather-workbench.browser.cjs 验证普通设置候选没有预报读取器。证据 .p0/e2b8-*.log。下一步 E2b-9 做逐日选中与逐小时段联动，明确 24 小时覆盖外的空态。

## 2026-12-24 · E2b-7 隔离 Windows WebView2 预报验证

- 前端 forecast-smoke 模式加载调试读取器，原生 p4-forecast-smoke 功能只在 debug 注册 p4_forecast_smoke。启动须同时具备有效的 HEALTHDESK_TEST_ID 和对应冒烟模式，缺少条件即退出，不能回退到日用数据根。实测提供隔离 ID 但使用其他模式时，程序在创建账户目录前退出。
- IPC 只接收原生会话票据，城市、修订、当前时间及样例均由 Rust 决定。测试使用深圳三类完整产品、北京逐时缺报，经原生解析和交付前权限复核返回。没有天气网络请求、设备定位、历史快照、预警推送或真实档案操作。合成字段的四个非错误标识已同步盘点。
- 实机运行 p1/smoke.cjs，WebView2 模拟中文浅色 1440×900 和英文深色 853×480 逻辑视口。通过无效票据拒绝、读数与单位、缺测、横向键盘滚动、草稿与收藏切换、缺报不串城、暂停与恢复、锁定清屏。第一次通过替换 invoke 延迟交付的尝试未生效，改在隔离前端收到原生结果后等待，锁定再放行，复跑通过。非 Windows 原生 DPI 或系统休眠验收。
- 复现时使用独立 PowerShell 会话及 Windows 构建环境。前端在 p1/web 运行 npm run build -- --mode forecast-smoke --outDir ../../.p0/e2b7-web。回根目录设置 $env:TAURI_CONFIG='{"build":{"frontendDist":"../../.p0/e2b7-web"}}'，运行 cargo build --locked --offline --manifest-path p1/core/Cargo.toml --features p4-forecast-smoke。设置 $env:HEALTHDESK_SMOKE_MODE='p4-forecast-smoke'，运行 node p1/smoke.cjs 并传本轮 debug 程序路径。测试脚本生成随机隔离 ID。不要将该构建用于日常启动。
- 另起无上述变量的构建会话重新构建普通前端和默认 debug 程序，产物检查未见调试命令，p4-settings-default 和 v2 通过。npm test 327 项、cargo test --locked --offline --manifest-path p1/core/Cargo.toml --features p4-forecast-smoke 385+45 项、P4 契约和错误码检查、node design/v2/check.cjs、p4-weather-workbench.browser.cjs 与 p4-forecast.browser.mjs --native 四组跨层验证通过。验证日志见 .p0/e2b7-*.log。未替换日用安装版。
- 下一步 E2b-8 在隔离候选中接入首页天气摘要与工作台联动，继续遵守 E2b-4 的来源、署名及留存条件。

## 2026-12-24 · E2b-6 原生预报解析到界面的隔离验证

- p4_weather/preview.rs 仅 cfg(test) 编译。通过原生账户票据读取已确认城市及设置修订，交付前再次核验。暂停、切换后恢复原城市、换票和锁定均拒交旧结果。无新增 Tauri 命令，未从前端接收源响应或授权信息。
- 每种产品独立解码，秒转毫秒，UTC+8 当地日期还原为城市午夜，保留原始缺测、零值和小数。预报卡使用原生天气枚举，新增逐小时降水量。来源、城市或修订不符整组拒收，单项无效仅显示该项不可用。新增 12 个预报非错误标识，已同步盘点，未改错误码语义。
- 在本机 Rust 环境运行 node p1/web/tests/p4-forecast.browser.mjs --native，子进程仅输出指定测试的合成包供浏览器使用。四组中英文、浅深及宽窄视口均通过完整包、错误降水单位导致的逐时缺失、修订失效验证。另跑 p4-weather-workbench.browser.cjs、node design/v2/check.cjs、node docs/p4/check-contract.mjs、错误码 --check、npm test 327/327、npm run build 均通过。
- cargo test 和 cargo build 均用 --locked --offline --manifest-path p1/core/Cargo.toml --features p4-settings-candidate，385+45 项通过。Windows 调试程序 p1/smoke.cjs 的 v2 和 p4-settings-candidate 通过，覆盖既有窗口和设置。跨层预报走独立浏览器测试，未经 WebView2 IPC。证据 .p0/e2b6-*.log，未联网调用天气服务、未安装日用版或操作真实档案。
- 下一步 E2b-7 在隔离调试环境验证 WebView2 内的预报卡和工作台交互，日常构建保持无合成数据、无测试命令。

## 2026-12-24 · E2b-5 隔离合成预报卡

- P4WeatherWorkbench 仅向可选读取器提供确认过的城市和设备修订。天气关闭、暂停、无城市或未提供读取器时不加载卡片。仅 tests/forecast-entry.mjs 提供读取器，使用 Vite 内存构建和拦截页面，未接入 Desk、真实供应商、IPC 预报命令或持久缓存。
- P4Forecast 展示模型估算、24 小时横向列表、七日最低最高温与降水。区分零值和缺测，显示接收时刻、合成来源及未知发布时间。按 UTC+8 检查时段连续性，过期分别标记，逐日跨本地午夜即失效。方向键、Home、End 控制列表。草稿不切换预报，修订或城市不符拒绝，切换及会话失效清除旧视图和定时器。
- 本机 .p0/e2b5-*.log。npm test 325 项，npm run build、错误码与 P4 契约、node design/v2/check.cjs 通过。node p1/web/tests/p4-forecast.browser.mjs 在中文浅色 1440×900、中文深色和英文深色 853×480、英文浅色 360×640 通过，覆盖跨日、迟到响应、暂停、代次失效、键盘和零外联。node p1/web/tests/p4-weather-workbench.browser.cjs 通过，常规入口隐藏，设置候选无真实预报。
- cargo build --locked --offline --manifest-path p1/core/Cargo.toml --features p4-settings-candidate 通过。本轮 debug 程序运行 p1/smoke.cjs 的 v2、p4-settings-candidate 均通过。Windows WebView2 覆盖既有登录、布局及设置，合成预报卡仅在独立浏览器中验证。未安装或访问真实档案。
- 下一步 E2b-6 用隔离合成响应验证原生适配器到卡片的字段映射、时间单位、产品独立失败和授权失效。真实联网与留存仍受 [E2b-4](09-E2b-4天气数据源选型与许可核对.md) 限制。

## 2026-12-24 · E2b-4 天气来源选型与许可核对

- [选型记录](09-E2b-4天气数据源选型与许可核对.md)列明五类产品、署名、时效、用量及接入条件。Open-Meteo 优先做模型预报合成展示，和风天气保留为预警候选。未取得可靠发布时间，不写真实预报快照。和风开发者协议全文未读到，长期留存和导出待核实。
- node docs/p4/check-contract.mjs、node p1/web/scripts/error-codes.mjs --check、p1/web npm test（323/323）通过。仅更新文档，未调用天气接口、启用定位或修改日用版。下一步 E2b-5 隔离合成预报卡验证。

## 2026-12-24 · E2b-3 工作台城市偏好与预报缓存按日查询

- 工作台复用 p4-settings-candidate 和 p4_device_settings。进入仅重读；手动选择深圳、北京或取消城市，收藏快捷选择只改变草稿。明确保存才按设备修订提交，确认返回修订与整组偏好一致后显示成功。保留联网暂停、天气总开关、刷新频率、定位与预警意图。失败后重新读取，不重试写入。变更沿用现有 P4 授权失效机制。
- 原生 WeatherCache::forecast_day 只读当前选定来源及城市的合规逐时和逐日缓存，按城市时区识别当地日期，在同一事务查找覆盖目标日的预报包。每种产品优先使用仍有效的版本，再比较来源和接收时间；返回对应版本和行索引，保留来源署名、时间、过期状态和空值。禁止跨版本填补缺时段。无留存许可拒绝读取，保留时限届满清除。
- 当前查询只由合成测试调用。尚无准入的真实天气源，未把 Open-Meteo 临时模型估计当作实测或写入持久缓存。未接通预报展示、定位、通知或个人日期关联。后续先核对来源许可、覆盖、可留存字段、发行时刻与费用，再接入设备缓存和工作台读数。不得以接收时间冒充发行时间。
- 本机 .p0/e2b3-*.log。npm test 323 项、npm run build、node design/v2/check.cjs 通过。p4-weather-workbench.browser.cjs 覆盖默认隐藏、中文浅色 1440×900 和英文深色 853×480、放弃草稿、收藏切换、并发冲突与零外联。cargo build --locked --offline --manifest-path p1/core/Cargo.toml --features p4-settings-candidate 后执行 Windows WebView2 合成 p4-settings-candidate，联网暂停时切换城市、重读收藏和设置中心复核通过。同参数 cargo test 383+45 项和 v2 调试回归通过。无日用安装及真实健康资料操作。


## 2026-12-24 · E3c-4 组合条件与证据回查

- 时间线本地结构化提问“哪些日期符合组合条件？”。先按原日期范围和类别筛选，再对每个记录日期统计。支持全部满足或任一满足，各类别可设最低条数、当天无记录或不参与。排除条件优先，至少需要一个有效的包含条件。缺测不解释成事件未发生，跨午夜生活时长仍按日分段。
- 答案给出符合条件天数、每天达标类别与条数及对应原记录。单位、场景、日期和重复值沿用原记录。仅在当前结果中双向展示能唯一定位的既有关系，同日出现本身不会产生链接。组合视图隐藏面向完整范围的就诊摘要入口，切回全部记录可使用原流程。没有自由文本模型发送、自动写回或新存储，入口继续受原证据候选开关控制。
- 本机 .p0/e3c4-*.log。npm test 323 项通过，npm run build 和 cargo build --locked --offline --manifest-path p1/core/Cargo.toml --features p4-evidence-candidate 通过。p4-analysis-workbench.browser.cjs 和 p4-analysis-send.browser.cjs 模拟 IPC 验证中文浅色 1440×900、英文深色 853×480，包含关联范围、组合查询及发送流程回归。Windows WebView2 p1/smoke.cjs 的 p4-local-timeline 与 p4-timeline-candidate 通过，覆盖合成饮食、口腔、生活指标、条件切换、原页回查和摘要传递。node design/v2/check.cjs 和同一调试程序的 v2 桌面回归通过。未连接真实服务或使用个人档案。


## 2026-12-24 · E3c-3 饮食、生活指标与口腔健康

- 在 main 接入三个默认不勾选的本地类别。饮食和口腔复用 meal_calendar、oral_calendar 的事件摘要，只显示类别与时间。生活指标复用 lifestyle 和 calendarRows，保留原始精度、单位、CSV 来源与空值，排除已作废和停用项目，不保留备注及历史账本。跨午夜时长按日拆分，每段计一条，回查同一原始 ID。
- 按当前成员票据、前台状态、代次及选择序列接收结果。等待或失败时不展示不完整的总数、缺测及对比，支持重试。原页定位由各模块重读。三类记录不加入模型证据或就诊摘要，混选时列明可带入的类别。
- 前端 npm test 320 项通过，npm run build 通过。p4-analysis-workbench.browser.cjs 在中文浅色 1440×900 和英文深色 853×480 验证勾选读取、撤销后迟到响应、失败重试、零值、备注隔离、多类同日统计及摘要范围。见本机 .p0/e3c3-{test,web,browser}.log。


- node design/v2/check.cjs 两组通过。cargo build --locked --offline --manifest-path p1/core/Cargo.toml --features p4-evidence-candidate 后执行 p1/smoke.cjs 的 p4-local-timeline、p4-timeline-candidate 和 v2 模式均通过。Windows 合成注册、三模块分别新增记录、计数与回查、摘要排除、原时间线和 V2 回归见 .p0/e3c3-{design,build,timeline,base-timeline,v2}.log。没有安装或访问实际档案。下一步可扩展本地受限查询。

## 2026-12-24 · E3c-2 本地周期对比、来源和就诊问题

- 默认对比所选范围与紧邻的等长前期。自然月、季度、年模式使用结束日期所在周期之前的两个完整周期，按每期单独重建病程事实。只比较覆盖天数和条数，不对测量值作跨场景推断。点击任一期可带回时间线。
- 日常读数打开原始详情，关闭后保留本期对比。报告按报告 ID 和行号，病程和症状分开定位，作息追溯对应睡眠，运动、就诊、用药及反应复用各自的原始记录入口。切换功能页后不持久化时间线选择。
- 从时间线进入就诊摘要时，打印模式提供可选问题模板。追加前检查重复和 240 字符上限，保留已有编辑。问题不进入 CSV 或 JSON 的输出数据。未新增 AI 发送、导出或写权限。
- 本机 .p0/e3c2-*.log。npm test 319 项，npm run build 与 node design/v2/check.cjs 通过。p4-analysis-workbench.browser.cjs 在 1440×900 中文浅色和 853×480 英文深色通过。cargo build --locked --offline --manifest-path p1/core/Cargo.toml --features p4-evidence-candidate 后以 p1/smoke.cjs 的 p4-timeline-candidate 和 v2 模式通过。首次检查误选隐藏弹窗，改为定位可见原记录弹窗后重跑通过。桌面专项覆盖合成血压读数、返回对比、摘要范围、打印问题去重和 JSON 模式隐藏备选，其他来源映射使用单元测试，未逐页实测。未替换日用版本。
- 后续可接入饮食和生活指标的本地来源，维持既有成员权限。真实服务商、计费与发行另验。


## 2026-12-24 · 主线 9b65675 及 E3c-1 本地多维时间线

- 已在 main 快进整合 P4 共 16 个提交，原候选分支保留。沿用 p4-evidence-candidate 能力。通过首页健康分析进入本地时间线，离开报告分析时卸载旧授权面板。默认构建不提供入口。
- 日常测量及已确认体检读数默认勾选。睡眠、运动、作息、用药、反应、就诊及病程可选。复用 visit.facts 的当前有效记录和日期口径，按当地日期并列，不推断原因，不并入待核对、私密或外部采集账本。睡眠按醒来日、运动按开始日、跨期病程按范围首日标记延续。
- 7/30/90/365 天滚动区间及自定义起止日，保留同日重复值，按类别查询最近一天、同日多类和缺测区间。报告可定位原行。就诊摘要按完整日期范围和类别重取快照，不带入问题筛选、姓名、备注勾选或导出许可。未接入自由问答或额外模型发送。
- 证据在本机 .p0/e3c-*.log。npm test 316，npm run build，node design/v2/check.cjs，p4-analysis-workbench 和 p4-analysis-send 模拟 IPC（1440×900 中文浅色、853×480 英文深色）通过。cargo build --locked --offline --manifest-path p1/core/Cargo.toml --features p4-evidence-candidate 后以 HEALTHDESK_SMOKE_MODE=p4-timeline-candidate 执行 p1/smoke.cjs，Windows WebView2 合成注册、录入、查询、摘要日期及类别传递通过。相同程序 v2 桌面回归亦通过（.p0/e3c-v2.log）。未安装、未使用真实档案。
- 后续补充非报告来源精确定位、日历周期对照与就诊问题整理。气象和饮食尚未汇入此时间线，真实联网与费用需另验。


## 2026-12-24 · P4 集成审查与主线合并准备

- 远端 main 27a4335 已是候选 f0ee5c9 的祖先，审查时左右独有提交数为 0 / 15。沿用 feat/p4-foundation，不改变默认入口、真实安装、外联许可和程序更新开关。
- 原生回归先复现旧页面凭据误消耗新详情许可（integrate-red.log）。现仅匹配对应版本和动作票据时才取走许可，重验成员、过期和导出内容的既有检查保留。重复、过期和来源修订后的导出仍拒绝。分析传输候选 cargo test --lib p4_analysis_runtime 9/9，真实 WebView2 测试覆盖旧请求后新许可可用。
- Windows 隔离目录 logs/integrate-*。cargo test --locked --offline 默认 381+45，npm test 314，node --test p1/package-updater-candidate.test.cjs 7，错误码 --check 通过。默认 cargo tree -e normal 无 tauri-plugin-updater。
- cargo build --locked --offline 与 p1/smoke.cjs 五组均通过。默认、p4-settings-candidate、p4-runtime-candidate、p4-evidence-candidate 分别直接调用保存、列表、详情、导出和删除均拒绝。p4-analysis-transport-candidate 仅合成回环交付。日志 integrate-p4-*-build.log 和 integrate-p4-*-smoke.log。
- 只覆盖候选集成，未实际合入主线。真实服务商、费用、物理锁屏及发行验收独立进行。下一步复核合并时的 main 和候选提交，后续按 E3c 扩展工作台。


## 2026-12-24 · E3b-3 成员分析报告

- [实现说明](08-E3b-3成员分析报告.md)。接续 022af3e，沿用 p4-analysis-transport-candidate，未启用默认功能。修正重新冻结证据导致的随机 ID 失配。仅保存原生已交付结果，离开分析面板取消待存结果。来源修订后历史可查，拒绝导出。删除仅保留编号和时间。
- 隔离 Windows 合成测试。npm test 314/314，npm run build 成功，错误码 --check 104 码 26 域，新增 8 个非错误字段。cargo test --offline --locked --manifest-path p1/core/Cargo.toml --features p4-analysis-transport-candidate 381+45 全通过，cargo build 同参数成功。中途并发重链测试程序遇 LNK1104，全套退出后已重新验证通过。
- p4-analysis-send.browser.cjs 中英浅深、1440×900 与 853×480 模拟 IPC 通过。HEALTHDESK_SMOKE_MODE=p4-analysis-transport-candidate 下 node p1/smoke.cjs 真实 WebView2 与合成回环通过，含重复保存、导出、来源失效与删除重放拒绝。隔离目录 logs/e3b3-final-{npm,web,full,build,browser,smoke}.log。debug EXE SHA256 D0A0E30A94E12CED942FE8A90CF5213E7C44A77442B5ADBA65111BEDC78B7BD6。
- 下一步独立复核候选与主线整合。未验真实供应商、计费、物理缩放和正式发行。未接触日用安装或真实档案。


## 2026-12-24 · E3b-2 实际模型请求、逐次授权和受限传输（独立候选）

- 基线 6c09a49；6.3 Astra Ultra 实际启动仍被账户拒绝，按用户长期允许自动回退五路6.2 Ultra（wire/成员凭据与transport/运行owner/实际发送UI/独立审查）。独立 p4-analysis-transport-candidate 依赖 evidence+runtime candidates，默认及设置/连接/本地预览单独候选不自动开启实际分析。先原生确认同一当前 profile 的独立 TEST_OK 精确成功任务；握手/列表、上轮 local receipt 或前端自报通过不得代替。模型/Key/目标/设备暂停ABA/会话变化或另一次验证使旧分析绑定无效。
- 三协议原生真实精确 grammar（ChatCompletions/Responses/Messages），固定 system schema、最小事实包于 user/input、无任意 prompt/role/header/URL/附件/工具/流式、2048输出tokens、48KiB请求体、1MiB transport响应/16KiB内部结构化验证。官方 OpenAI store:false 不代表零留存。实际 body/destination/path/method/model/digest、Key auth policy、明确潜在费用及敏感日期读数呈现，只在一次确认后发；未知公网自定义/聚合上游阻断，NamedService HTTPS 和明确可能转发的回环候选；HTTP回环无TLS，不能保证最终接收方。本阶段仅合成回环，无真实厂商/健康资料/用量。
- 真实 MemberAuthority + 同一 account/install / 真实 Key slot revision，独立成员发送 permit 不复用账号 probe。DNS/TLS/每次有界 I/O 和原生输出门均再核真实来源/版本、device、reference 代次、profile与槽位；已建立连接/TLS且fresh后才能读取独立 Key，NoKey不读系统；单次绑定 exact sealed header，无自动重发/重定向、失败/取消不能认定未送达。Accounts/slot短锁，不在等待网络时持锁；原生准备/执行 worker 和 await 返回前 exact preview/terminal receipt再验证。生命周期取消、过期/锁/切档/参考/配置撤权，含用户切换页面和UI任务代次；实际参考库起终完整检查，每次I/O只验证native version/generation/revocation状态、try_lock，不重复16MiB全包校验；不外发参考内容。独立审查发现429误判（quota→rateLimit）合成RED后用已有安全分类器GREEN；未发现候选新的已知P0/P1阻断。
- 输出仅 strict 完成态服务响应 wrapper、同一模型、同一冻结事实包的 enum/evidenceId 校验，拒工具/混合/截断/重复键/原文/伪证据和自由诊断或数值；native 还原程序事实、范围限制与固定就诊问题。UX 独立发送组件，明确敏感/费用/转发三项，过期/取消/隐藏、原生失效抑制迟到结果，失败安全码/trace与本机事实，预览证据拒绝明确未发送、运行错误未知送达不重试。旧UI诊断负例无代码/trace RED，整合GREEN；不生成派生报告存档/导出。
- 根独立 Linux bundled SQLCipher全库377/377（66.24秒，1真实OCR排除，无Windows/Tauri构建运行），新增精确模型门1、wire矩阵3、member bridge真实回环2、原生owner8；wire原探针11/11、wire17/17、bridge network_policy100/100、owner8/8亦实际独立通过。涉及唯一证据、原生真实成员、原文/Key排除、无请求至确认、撤权与迟到IPC、拒不合规输出、429 quota/rate/unknown；其中Windows member credential合成新桥用例仅代码、待Windows运行。Web314/314、vue-tsc/Vite 19.44s、Chromium 30组（新增send4、local evidence4、weather3、probe4、settings3、shell5、S4集成3、医学参考4；深浅/中英/窄窗、取消/过期/精确同意/拒绝/零真实外联）；打包7/7、104码26域100文件、385非错误字面量1109次，旧65串0，E0 85 notRun+5负控，脚本及diff检查过。
- 新增 actual Windows WebView2 合成 IPC smoke（模型合成确认、精确真实POST、敏感/费用/回环转发三项、不可复用local receipt、来源revision撤权、只返回原生证据），本轮独立CI待验。上一运行层Windows原生342+45、settings/runtime各71、三构建/合成WinCred实际通过，但三实桌面CDP未启动。用户19:38明确同意今晚在本机D盘建独立候选验收目录（约25–35GiB），不动主目录、main、日用与真实健康数据；本机前置已只读确认，实测正在准备，不标通过。
- 详见 [真实请求与逐次授权](07-E3b-2模型请求与实际发送授权.md)、[实施计划](../superpowers/plans/2026-12-24-p4-analysis-transport.md)。E3b-3 派生分析独立存档/版本与源修订过期/回看证据/授权导出、真实厂商、费用和物理验收分别推进。D6/P5与正式启用不在本轮。

## 2026-12-24 · E2b-2/E3a3-2 运行层 Windows 终态

- [CI 51571648260](https://github.com/ybochuan/HealthDesk/actions/runs/51571648260) 实读：前端/Edge/contract绿；真实 Windows 默认为342/342、bins45/45，设置-only与 runtime candidate 各71/71，三次build通过。新增 windows_wincred_runtime_key_sent_only_for_explicit_saved_model_list 在三轮均实际通过，证明合成真实Key只在独立确认GET发送；原profile系统Key roundtrip亦通过。
- 三个独立实际WebView2步骤都报“Desktop CDP not ready in 40s”，诊断 runner session2/UserInteractive true；childExit null、isolatedRoot/isolatedWebView true、stdout/stderr 0。未获 GUI 验收证据，workflow总体failure，不虚报通过，也不再把 GUI 启动失败挡住原生阶段。真实物理机环境前置已只读核实；本机候选/日用/真实档案尚未修改，待独立验收。旧监控关闭，E3b CI另行追踪。

## 2026-12-24 · E3b-1 AI 健康分析报告证据及本地确认（独立候选）

- 基线 def8c52；6.3 Astra Ultra 实际启动仍被账户拒绝，按用户已授权自动回退 6.2 Ultra。五路 6.2 并行取证内核、输出校验、本地预览/授权、独立工作台、审查，整合独立复审。新增 `p4-evidence-candidate`（依赖设置候选，不自动启连接或健康发送），新增独立工作台和 native 主窗/真实成员 gate。仅当前成员的已确认且有效报告行，显式最多32行/1或2来源；预先绑定真实 revision，拒跨成员、候选/跳过/作废/旧版，保留零与原单位精度。不读未选报告或 PDF 原字节；22个闭集指标、准确单位、日期与原值、每次随机 alias；剔除原始名称、自由备注/context/range/flag、原件、内部 ID/页/rect 等敏感定位。日期和读数仍是敏感资料，不冒充匿名。无法确认 serum 的通称血尿酸映射收紧，闭集 ID 只是标签，并非确认采样条件。
- 一侧全遗漏仍给本地原因、显示 canConfirm=false/无票/0期限，不许确认；现有 LabRow 缺标本/方法/人群/场景等结构化条件，两份报告只并列，comparisons 为空、不输出差量或趋势、不做医学判定；A01 真正可比+0.4 和 A03 定性/界值实际入库仍未验。原生只绑定确切活动参考库版本+本地代次，候选不传参考片段/阈值。
- 本地准备冻结精确最小JSON SHA256，首跳/模型/账号/成员/安装/设备pause revision、目标、Key rev、证据及参考版本代次，120秒且不超真实会话。精确用户本地确认仅返回 verifiedLocally/networkUsed:false，消费一次、不能复用为出网许可；切换成员/账号、锁/过期、旧任务、配置/来源/参考改变或重复均失效。独立复查补清理与 install→rollback同版本 ABA（参考更新代次+try_lock、native invalidate/prune，锁序 accounts→slot、引用读取不持 slot、实际 OS barrier 收尾）；确认中途失效也拒绝，UI 后台/关页/改选择/配置 neutral event/迟到回执均清空。参考更新同窗口设置覆盖时卸载，外部并发变更由原生拒旧票；统一即时 analysis-invalidated 通知可在E3b-2补。真实 Windows 参考库读取交互时延待验。
- 结构化输出内核：16KiB/32观察/16比较，严格 map-only/闭集模板与已授权证据/比较 ID；未知字段、重复键/ID、自由文、数值、诊断/治疗/工具调用、未授权比较整份拒绝；输出仅借用冻结原生事实（不能改绑当前来源），程序强制非诊断和范围限制。启用规范码 ai.evidenceRejected，无自动重发、无供应原文，用户可核对事实。当前不接实际模型输出/外发、派生分析存档/导出、真实厂商或费用；后续需重新确认实际 provider-specific bytes。
- TDD 原生新增7取证+7输出+9本地预览（含生命周期/同版本换代、并发仅一确认、留置回环零连接）；根独立真实 Linux bundled SQLCipher 363/363（75.27s；1真实OCR排除，无 Windows 主程序/系统 WinCred 运行），前端309/309、vue-tsc/Vite 20.25s，实际 Chromium 26组（AI工作台4、天气3、连接4、设置3、shell5、集成3、医学参考4；深浅中英窄窗、存档候选、隐私及失效、零外联）。错误码注册从103→104，规范26域98文件、385非错误字面量1096次、旧65串零回退；初次固定旧计数测试失败，精确更新注册表与测试，医学参考103条合成目录误当错误码数量产生浏览器超时，恢复未改变的原始独立103目录fixture后原版4/4通过。不放宽任何判据；包装7/7、E0 85 notRun+5负控、diff与脚本检查通过。
- 真实 Windows CI 新增独立 evidence feature/local native IPC smoke（合成会员、报告、版本与无外联监听；默认拒绝候选命令）；尚未实际运行。宿主 Windows 已只读核对 main d4f213fa干净、D约174.73GiB可用、WebView2 159.0.4402.78及所需工具链均在，尚未创建隔离构建或启动日用/候选，前置情况不等于通过。原候选 CI 分阶段追踪，main/日用无修改。
- 详见 [报告证据与本地确认](06-E3b-1报告证据与本地确认.md) 和 [实施计划](../superpowers/plans/2026-12-24-p4-analysis-evidence.md)。下一步 E3b-2 正式特定协议请求冻结、逐次外发授权与受限传输、完整内容校验及故障回退；之后派生存档、失效/导出与实际供应商验收。D6/P5独立。

## 2026-12-24 · E2a-2 修正 + E3a3-1 设置 Windows 终态补验

- [Windows CI 51568326248](https://github.com/ybochuan/HealthDesk/actions/runs/51568326248) 10:59–11:06 UTC 实读：设备6/6、服务配置6/6（Windows原生合成WinCred roundtrip）、完整库335/335（含修正的 actual_native_owner_separates_handshake_list_and_confirmed_inference_and_rejects_post_io_logout 和 e3_native_windows_keyed_synthetic_loopback_does_not_reenter_accounts）、bins45/45、debug build 全通过。先前10035回环 fixture 已实际 Windows 复验通过。原 Web/contract 及 OCR准备通过。
- 真实默认 WebView2 CDP 同前一CI ECONNREFUSED，未取得实际桌面证据，设置候选重启 smoke 被跳过，总体CI仍失败；不得标全面通过。已经由运行层 CI [51571648260](https://github.com/ybochuan/HealthDesk/actions/runs/51571648260) 分别执行 default/settings/runtime 原生与真实桌面，启动失败保留证据，不遮蔽后续 native。旧监控关闭，新运行层监控继续，不改日用。

## 2026-12-24 · E2b-2/E3a3-2 原生联网运行层及三段连接测试（独立候选）

- 基线 db3fe9a，6.3 实际调用仍遭账户限制；用户明确允许不可用时自动回退 6.2 Astra Ultra。本轮四路 6.2 实施/独立审查。新增 `p4-runtime-candidate` 依赖 `p4-settings-candidate`，普通构建无 P4，设置候选不自动开放测试。工作台新增独立天气候选页，只从 native 读设置/回退焦点/暂停、城市与未发布源状态，不输出虚构数据、坐标、AQI/预警/预测，不做外联。
- 真实原生 owner：已存 profile/device/安装/Key-revision/账户权限绑定，显式一次性 prepare/start/cancel/status IPC，默认、主窗、OS barrier 及实际 account 逐次检查；短锁 Accounts→owner，I/O 无持锁、每次重新核验，修改模型/暂停恢复/凭据撤回/换档和旧取消拒绝旧动作。三阶段独立，握手零 HTTP、列表仅当前页、合成推理固定 TEST_OK 独立可能计费确认。真实 WinCred 只在受许可发送边界读取，状态只有证据/耗时/安全规范码/traceId，不透传 Key/服务原文。首次仅显式准备可创建未绑定安装身份，读状态从不创建。
- 独立审查闭环：真实超时曾误成 notRun/取消，原生回环 RED→GREEN 后保留已授权阶段失败、稳定 trace 和耗时，拒迟到内容；worker 完成后等待 IPC 的时隙新增 exact receipt 原生再验证，切成员、重新登录同账号、改模型均禁止旧交付。无新增已知 P0/P1 阻断；Windows/Tauri 实编译待 CI。UI 失效事件、close/switch/hidden 取消精确任务，过期/重放回执丢弃，页面恢复只本地重读；无模型或网关真伪过度宣称，错误码和追踪号脱敏复制。
- 根独立 Linux 隔离 bundled SQLCipher：中间 338/338、最终 340/340（99.20s；唯一真实 OCR 排除；原生 6 新专项含真实合成回环、暂停 ABA、延迟 GET 改配置、401 与稳定 trace、总时限、迟到 IPC；不含 Windows 主程序/WebView2/WinCred）。Worker 首轮旧四项版本同时重链接时 335/338，三个自启动进程恢复用例 storage.failed（export_partial_after_process_exit_is_recovered、damaged_pending_member_cannot_block_original_or_publish、recovery_after_process_exit_at_three_boundaries）；并发重链接为可能机制非确证。三项固定同一二进制独立复跑3/3，worker 最终全套340/340（127.44s），根同样完整通过；无修改 IA/恢复生产逻辑。新增 cfg(windows) 合成 WinCred+配置→真实回环组合测试（准备零发包/握手0字节、仅确认GET带精确Bearer、状态无Key、先撤销后删除；Linux临时去cfg只编译成功，不当成Windows执行）。
- Web 首次整合 300/302 因固定错误码白名单出现次数仍1032，按真实盘点更新1039，未放松验证；最终302/302，vue-tsc/Vite 37.15s，实际 Chromium 合成 IPC 18组（天气3、探针4、设置3、shell5、集成3，含1440×900/853×480/390窄窗、中英浅深、权限/计费/缺Key/取消/迟到、零外联），包装7/7，103码26域95文件、343非错误字面量1039次，旧65串零回退，E0设计85 notRun+5负控，diff及脚本语法通过。
- 上一配置版本 Windows CI [51567696833](https://github.com/ybochuan/HealthDesk/actions/runs/51567696833) 原生实际334/334、bins45/45，真实合成 WinCred profile 用例两轮均过、Windows debug build 通过；实际 WebView2 默认 gate 未启动 CDP（ECONNREFUSED），因此总体失败，并未进入 settings candidate smoke。加固本轮 smoke 明确40s启动边界、消费子进程输出但仅报合成状态计数，不吞失败；本轮 CI 把 default/setting/runtime native 与实桌面分离执行，任意 GUI 启动失败不遮住后续 native 检查，仍保留真实失败。前一修正重验51568326248仍在跑。
- 详见 [运行层与阶段测试](05-E2b-E3a3联网运行层与阶段测试.md) 与 [实施计划](../superpowers/plans/2026-12-24-p4-runtime-owner.md)。已新增真实 Windows 隔离 IPC smoke（合成本机回环），待 CI 运行。真实供应商、真实花费、OS定位、健康证据授权、P4天气源 release、实际物理锁屏/休眠各自独立，main/日用不动。

## 2026-12-24 · E2a-2/E3a-2 Windows 复验发现的合成 fixture 修复

- [Windows CI 51564069322](https://github.com/ybochuan/HealthDesk/actions/runs/51564069322) 实读：Web290、包装7、network_policy95/95（两轮均真实系统合成 Key + native keyed loopback 通过）、p4_weather27/27、p4_ai24/24、accounts::network5/5。完整库为321/322，`actual_native_owner_separates_handshake_list_and_confirmed_inference_and_rejects_post_io_logout` 中合成监听器的 accepted socket 在 Winsock 可能继承非阻塞，server `read_exact` 报 WSAEWOULDBLOCK 10035，随后阶段断言失败；不是发送安全门失败，不能标完整 Windows 通过。
- 仅修改 `#[cfg(test)]` 的 synthetic server fixture：accepted socket 显式恢复阻塞，保持原3秒有界读并补写超时，GET401、POST固定TEST_OK、握手0字节及迟到撤权断言不変。新增在 Linux 强制 nonblocking + 延迟分段正文的真实回环负控，旧行为 EAGAIN 红（0/1），修复后7/7 owner 专项绿；结合设置候选的 Linux 真 SQLCipher 完整复跑334/334（唯一实际 OCR 排除，57.63秒）。不改变生产代码、拨号、权限或安全预算。基于当前设置候选再开独立 Windows CI，旧失败保留。

## 2026-12-24 · E2b-1/E3a3-1 设置与权限持久化（独立候选）

- 基线 88a99b6；按用户当轮授权四路 6.2 Astra Ultra 并行（6.3 长期偏好，当前账户实际不可执行）完成设备配置、账号服务配置、设置中心和独立审查。普通构建 10 类66项不变；显式 native capability 才显示12类及3候选注册项。真实配置跳转在工作台，不提供假的天气、定位、连接测试或健康分析按钮。
- 原生设备固定文件/跨进程 CAS/原子发布、无坐标/成员，保存当前天气与自动定位/预警偏好、白名单城市、刷新和 P4 pause（只收紧意图，实际源、定位及预警 runtime 全部 false）。账号 SQLCipher 13预设/自定义、模型手选/16服务、配置和目标独立 revision；WinCred Key 操作增加 profile fence，过期、切档和双连接目标变化拒绝，遗留槽 needsRevoke；新目标要求先明确撤旧，不自动迁用。系统 Key 不进入数据库、DTO、前端持久缓存或日志，真实服务仍未开放。备份恢复新账号无服务绑定。
- Vue 实际设置中心支持中英文、浅深色、默认关闭、保存/冲突/待清理/真实回读、迟到版次拦截和密钥清空；旧设置矩阵保持正常。候选 workbench 入口只跳配置，普通版本无入口。原生 feature+主窗+账户及 Windows Key Gate，外部调用和健康资料不触达。
- 设备专项7/7（空实现红0/5、符号链接副作用修复）、账号配置5/5（真实合成 SQLCipher、跨连接 CAS、恢复隔离）、既有凭据专项26/26。根原生 P4 63/63（含前序）、Linux 真 bundled SQLCipher 隔离库333/333（唯一真实 OCR runtime 排除，无 GUI/系统 WinCred 实跑），Web296/296、前端生产构建28.37s、真实 Chromium 合成 IPC 新3/3、既有设置 shell5/5+S4集成3/3，包含390宽/853×480、中英/深浅、冲突/迟到与Key输入清除、无外联。103规范码26域、94文件/343非错误字面量1032次、旧65串零回退。显式 p4-settings-candidate 第一次全库并行为332/333，旧 IA1 member lease 测试一次 MEMBER_IN_USE（账户实现/测试未改）；独立目标1+7次均过，完整同参数原样复跑333/333（57.44s）。独立审查证明 Linux flock 在同期 fork 的继承 FD 至 exec 前可能短暂维持锁，属可能机制，非确证此次根因；保留失败记录，不放宽权限或掩盖，若复发另做 syscall trace 与定向修复。新增 Windows-only profile 真实合成 WinCred 测试，以及默认/候选 WebView2 随机隔离账号无Key重启 smoke，尚待实际 Windows CI；严禁把其脚本当执行通过。
- 详见 [E2b/E3a3配置](04-E2b-E3a3设置配置与权限.md) 与 [实施计划](../superpowers/plans/2026-12-24-p4-settings-config.md)。下一步配置与实际原生 owner/权限快照、阶段测试入口、安全联网授权、真实供应源许可，以及 E3b 证据接口，当前 main及日用不改，D6/P5独立。

## 2026-12-24 · E2a-1/E3a-1 Windows 复验补记

- [Windows CI 51561740687](https://github.com/ybochuan/HealthDesk/actions/runs/51561740687)（产品 4e392bf + 仅独立 CI workflow）成功，实读日志核对：Web290/290、包装7/7、network_policy79/79、p4_weather20/20、p4_ai18/18、accounts::network5/5、完整库293/293、bins45/45、默认构建通过；实系统合成 Windows 凭据读/写/删通过。真实厂商与物理 Windows 位置/锁屏仍未验。

## 2026-12-24 · E2a-2/E3a-2 天气源适配、受限凭据与三段探针（候选）

- 基线 4e392bf，四路 6.2 Astra Ultra 分别天气实际协议适配、原生凭据读取、冻结请求/认证头、原生阶段 owner 和独立审查。当前无新 Tauri IPC、真实厂商调用、用户 Key、健康资料或位置外发；候选未合 main。
- E2a-2：固定 Open-Meteo 官方请求，深圳/北京两个 GeoNames 公共城市代表点。逐时24h/逐日7d/当前模型估算，严格时区/UTC时刻/天气单位/选定列和缺测/有效期核验，拒跨城产品/错误数组、非法温湿度及过期当前值。无可信发行时刻不以接收时刻补齐，不进权威缓存；仅 transient result，release门关闭，AQI/官方预警/OS自动定位/TW等真实覆盖待后续。
- E3a-2：原生三个独立阶段 Reachability（真实 TCP/TLS 接通，无 HTTP/Key）、ListModels（支持时固定 GET）、SyntheticInference（单独潜在计费明确确认的固定 TEST_OK）。按目标预设、origin/prefix、tenant、协议、阶段、auth、模型和精确 body 冻结摘要；Anthropic 固定版本并入摘要，OpenAI Chat 固定 bounded token 参数，不自动切协议/字段/模型。原始 E1c 合成请求构造只留测试。无任意 URL/Header 或 Key 返回。
- Key只在 connect/TLS 与最后一刻 fresh gate 后从 native WinCred 手柄读取，完整目标/账户/安装/服务/endpoint+secret revision/冻结许可/当前会话一致并前后复核；旧元数据不可用于发送，须明确重存，原迹不删。Native credential owner 使用 Zeroizing 与一次性 HeaderAuth（精确 request 实例及摘要），固定 Bearer/x-api-key，OS buffer 擦除；持 Accounts 短锁内部仅非重入取消/截止/真实原生 guard，锁外重验，不持锁等网络。每次 I/O 复核 exact active slot metadata 和 native authority。并发撤权、无 Key 和 legacy/非法 token 拒绝。Windows实际新读及完整 keyed 回环由本轮 CI 单验。
- 原生 owner：阶段真实状态、各自合成许可、取消按 task_id 防旧取消误伤；最终交付由短锁复核实际会话、安装、cred revision 与冻结 stamp；旧任务/退出/切换结果拒绝。真实合成账户及本机回环证明握手实际 HTTP 字节0、GET 401 准确归类、独立确认 POST 推理、退出后结果不发布。正式 UI 设置/权限持久化和 profile/owner 状态绑定仍待验，不能标正式服务可用。
- 最终整合精确源码实跑 Linux 隔离 bundled SQLCipher 全库321/321（322项仅实际OCR runtime排除，56.62s，无GUI/Windows provider实跑），其中 network_policy95/95（含新连接/凭据/原生 TCP 与天气请求）、p4_weather27/27、p4_ai24/24（含 owner6/6）；Web290/290、Vue/Vite构建33.45s、打包7/7、103码/26域、92 Rust文件/331非错误字面量1005次、旧65串零回退，E0契约85 notRun+5负控、diff通过。新增Windows专用真实合成账号+系统凭据+回环Key注入测试尚未运行，已安排独立Windows CI。
- 回归从红到绿：新 transport API 缺失、OpenAI Chat 参数不符、天气超时/歧义计时、旧取消等覆盖；独立审查确认当前本地 gate 不重入 Accounts，密钥与请求绑定未放松，候选无剩余已知 P0/P1 阻断。后续 E2b/E3a-3 原生配置/权限 owner 接线，及 E3b health evidence 独立。详细参见 [E2a/E3a 契约](03-E2a天气来源与E3a连接契约.md)、[本阶段计划](../superpowers/plans/2026-12-24-p4-e2a2-e3a2.md)。

## 2026-12-24 · E2a-1 天气数据/持久缓存与 E3a-1 服务预设/探针解析（独立候选）

- 以 E1c dd2ad2a 为准，三路 6.2 Astra Ultra 分别实现天气域与持久缓存、AI 原生配置目录、合成探针响应校验，另一路独立核对源许可、边界及代码。无新 IPC、业务网络入口、真实位置/Key/健康信息、模型供应商请求或页面假功能。
- 天气：公共数据专库 SQLite（严格识别 schema，拒其他库），城市由 native 选源与 IANA 时区共同确定；来源/城市/产品/当地起始日/观测-估算-预报分区，单位明确、缺失不记为零、预报不冒充实测；来源发布时间缺失拒绝规范化、不用抓取时间代替。当前30m/逐时60m/逐日6h/AQI60m/预警15m与源有效期取短，实测再次获取不重新延长；未来未生效值单列、过期预警不显示为当前确认有效，响应空不等于明确无预警，支持重复、撤回、替代处理。
- 缓存上限256行/128KiB每条、8在途，精确票据/城市/源/时区、来源版本与发布前 live guard；清缓存、换选、取消及源条款/归因变更或撤权使旧票据失效。许可缩短主动裁剪、禁存清除、不复活旧行；明确启动/恢复 purge 入口，关闭应用时不承诺物理定时删除。正式 owner 与撤权串行、动态归因、历史关联与实际来源留存政策后续单验。
- AI 13 原生预设与 E0 对照，三协议对应准确基础路径，Qwen 工作空间与6区域明确选定；没有永久模型 ID、未确认目录版本拒绝目标替换。原生绑定 origin/prefix/协议/鉴权/目的地类别；本地回环或聚合网关并非推理在本机/上游身份保证。模型测试分段：传输、列表证据、实际合成推理。当前仅实现列表页成员判断/不支持路线和 TEST_OK 非流式固定响应验证；严拒数组冒充对象、已知字段重复、尾随、模型/协议不符、截断、拒绝、工具调用、额外输出。模型列表成功不等于推理、未列出不等于模型不存在；429仅按可靠结构化码区分限流和额度，401/403/方法/参数/5xx均有准确分流，无证据的拒绝不猜、绝不回显上游原文。响应上限64KiB/512模型每页。
- 错误码103/26域：实际新增8项（原规划7项 + 明确未分类拒绝 ai.requestRejected），ai.evidenceRejected 仍未启用；旧65串零回退，87个Rust文件、325非错误字面量/974次；E0 85条仍notRun，5负控保留。独立复查先发现未来有效期、观测重抓、许可/署名和城市时区问题，已补齐；AI发现 serde positional array 可冒充对象，红→绿修复。最终合成候选无剩余 P0/P1 阻断。
- 验证：天气 agent 红→绿20/20（真实 SQLite 合成重开）；预设7/7、协议11/11；根整合专项38/38，Linux隔离真实 bundled SQLCipher 库293/293（294项中只排除实际 OCR runtime，无 GUI/Windows 系统凭据实机结论），63.11秒；前端290/290、Vue类型与Vite构建30.78秒、打包7/7、错误码与静态契约及差异检查通过。与正式可用/物理实机分开；新的 Windows CI 在独立验证支线启动，E1c Windows仍跟踪。
- 参考 [E2a 来源与 E3a 连接契约](03-E2a天气来源与E3a连接契约.md) 与 [实施计划](../superpowers/plans/2026-12-24-p4-e2a1-e3a1.md)。优先非商业合成 Open-Meteo forecast，和风作为官方预警候选；实际许可/地区/响应兼容尚待验证。下一步 E2a-2 真实源类型化请求/解析与设备 owner，E3a-2 原生受限凭据注入、真实阶段执行/状态管理；随后 E2b/E3b UI 与 evidence。真实 provider 测试仅经过授权的合成输入，不启 D6/P5、不改 main 或日用版。

## 2026-12-24 · E1b Windows 联合验证补记

- [Windows CI 51557503708](https://github.com/ybochuan/HealthDesk/actions/runs/51557503708)（CI 8d5cd47，E1b产品994fd0c+单独工作流）已成功，读取实际日志：Web290/290，打包7/7，network_policy 48/48，accounts::network 5/5，库224/224、bins45/45，默认原生构建通过；Windows 系统凭据合成 round-trip `windows_synthetic_write_collision_and_idempotent_delete` 在专项与完整库均通过。与真实用户 Key/Windows 锁屏、业务网络授权分别计，不提前开放功能。

## 2026-12-24 · E1c Windows 联合验证补记

- [Windows CI 51559543130](https://github.com/ybochuan/HealthDesk/actions/runs/51559543130)（7a33e03，E1c dd2ad2a + 单独工作流）已成功，实际日志核对：Web290/290，包装7/7，network_policy79/79，accounts::network5/5，Rust库255/255、bins45/45，默认原生构建通过；Windows合成凭据读/写/删通过。仍非真实供应商、实机位置/锁屏等业务验收。

## 2026-12-24 · E1c 有界原生网络传输（独立候选）

- 以 E1b 候选 994fd0c 为基线，E1b Windows CI 51557503708 独立进行，不能用本轮合成传输代替真实 Windows 凭据验证。本轮三路 6.2 Astra Ultra 实现 endpoint/frozen message、strict HTTP wire、原生拨号 TLS，第四路独立安全审查。
- `EndpointPolicy` 仅规范化公网 HTTPS 和明确授权的回环 HTTP/HTTPS；拒绝 path traversal、凭据、重定向配置、非 canonical origin、任意协议/地址、歧义端口。公网整组 DNS 答案须通过公网地址分类、上限32、连接固定数字 IP 且 actual peer 精确匹配；不重新解析主机、不使用 ambient proxy，localhost 固定回环而非 DNS 搜索。LAN 暂未提供可用 trust/binding，不冒充已支持。
- `FrozenRequest` 仅固定 weather public city ID/产品和合成 model probe（Chat/Responses/Messages），不接受任意 header、URL、自由 body 或现成 WebView 数据；模型 ID 及城市合法业务目录仍待 E2/E3。目标类、用途、协议、canonical origin/Host、method、精确路径/查询和 body 长度分帧 SHA-256，绑定 E1a RequestStamp；非 Clone Dispatch 只允许匹配实际冻结内容后消费一次。生产不提供真实 health analysis constructor，测试 fixture 仅合成，未读取 Key。Responses 接口通过类型化 DTO 表达 input 字段，非旧错误码，注册表门禁未放宽。
- 拨号：用既有锁定 rustls 0.23.49，锁内 mio 1.2.6 和 webpki-roots 1.0.12 作为显式依赖（无升级），不用 ureq 默认连接/代理路径。DNS worker 最多4个、等待受限、取消后迟到响应丢弃；OS resolver 自身不能保证即时取消，但不携带 Key/payload 或在迟到后继续连接。mio 单连接 75ms 可取消轮询，单地址实际获得完整剩余连接期，多地址共享，不在一个地址上无限重连。严格 Mozilla CA/主机或 IP 验证、无降级、无 TLS 证书例外；测试 CA 注入只在 cfg(test)。10s 连接/120s 总任务取原确认、当前会话和所有已观察期限的最短值；每次 DNS、拨号、TLS、I/O、结果校验前后复核，锁外等待。两个旧时钟与错误票据不能复活或误撤其他任务；已开始写入的传输不能承诺召回。
- HTTP/1.1 仅固定 GET/POST 与必要头，Connection close 一次连接。16 KiB/64头、256 KiB 请求正文、1 MiB 响应正文、64 KiB chunk 元数据；Content-Length 或严格 chunked，另支持明确 close-delimited；拒绝歧义长度、无效/截断报文、压缩、重定向、扩展 chunk/未支持 trailer、中间响应及已读到的尾随字节，不复用连接。不披露服务商返回的原始头、错误或内容；响应持有 Zeroizing 缓冲，但未声称所有 TLS/HTTP 瞬态缓冲完全擦除。真实业务响应语义白名单、协议兼容/认证头/Key 安全注入另由 E2/E3 完成。
- 真实合成回环：固定一次请求、冻结不符/撤权连接前请求0，TCP 已建立而权限撤回时实际 HTTP 字节0（不声称 TCP 包0）；TLS 合成可信 CA/主机名，错误 CA/身份拒绝；在途取消及 native validator 期间撤权结果不交付；安全预算只紧不松；未知送达不重发，明确天气发送前失败最多两次额外尝试，AI含分析fixture永不自动重发。无真实外网调用、真实位置、健康资料、Provider Key 或生产 IPC；E2/E3 接线必须用原生 owner 生成短锁快照且在实际落盘/IPC/页面交付再次绑定 job/generation，不能声称已完成真实 UI 竞态验证。
- 95个规范码/26域（E1c 新增 ai.networkUnavailable、ai.tlsInvalid、ai.incompatibleResponse，准确中英提示不将远端送达状态冒充已知），原65旧串均零回退。E0 15拟登记项中 7 已启用，剩8仅规划。82个Rust文件、294非错误字面量/925次，静态契约8/13/10/15，85 notRun、5负控，差异检查通过。
- 实测：端点4项红→绿，HTTP 11项离线红→绿；拨号专用组合20/20（其中拨号5项含真实回环 TLS、DNS晚到、阻塞读及连接撤权）；Dispatch 错摘要单测红→绿，纯 grants/jobs 26/26。完整 root 专项首次编译发现测试 connector 生命周期推断不匹配，显式函数签名后实际 80/80 network_policy（新增31项），独立安全复核无阻断。最终复制同一源并运行 Linux 真 SQLCipher 隔离全库255/255（256项中排除1项真实 OCR runtime、60.96秒，不含 GUI；其中80项 network_policy 及5项真实账户 bridge）。前端290/290、Vue类型/Vite构建（既有体积告警）、打包契约7/7均通过。Windows 全量及原生 TLS/系统凭据 CI 单列待验。E0 85 用例保留 notRun，不将底座专项计为整套业务验收。
- 下一步 E2a 天气源许可/地区覆盖、缓存/城市字典与 E3a 模型预设及受限连接测试，可按既定架构独立推进，尚不开放真实供应服务。D6、P5 仍独立。

## 2026-12-24 · E1b 原生账号与本机凭据（独立候选）

- E1a Windows 全绿并补证据 a8789f0，E1b 从该提交开始。四路 6.2 Astra Ultra：账户生命周期、凭据 CAS 与恢复、Windows 系统库、独立审查。原有 main 27a4335、日用版、正式权限及真实健康资料不变。
- Accounts 原生 `capture_account/revalidate_account` 兼容合法家庭菜单与当前成员票据，复用 `capture_member/revalidate_member`，固定原始最早到期；SessionLease 新增进程唯一序号，切成员、菜单更新、同一成员重入、切号、超时、OS barrier 失效都令旧权威不可复用。原生 account/member binding 生成 E1a Authority 和截止点，背景核对不延长时限；局部 `with_network_account` 验证前后、事务提交前再查，不把账户锁带入 HTTP。
- `network-installation-v1` 为 root-local 随机 128 bit 标记，只显式设置凭据才创建，普通状态只读；错格式、链接/重解析点拒绝，写入同步、不静默重建。已有账号 metadata 而标记丢失或不一致时，状态/撤销/恢复/设置失败关闭，不伪装未配置；另一账号合法新建标记后也不读取或删除原安装绑定。
- 账号 SQLCipher 严格新增 `p4_credential_slots`（account/installation/service/revision/canonical origin/protocol/random handle）及 `p4_credential_gc`（handle/scope/intent）。只在明确保存中创建表，严格 schema 校验。凭据 1–2560 字节只以 Zeroizing 原生输入交付系统库。先持久 intent，再带 IMMEDIATE writer lock 确认 intent 与 CAS；系统写未知时保持可恢复状态，不因不确定提交删除活跃句柄。逻辑撤权和旧柄回收在同事务、允许旧系统删除失败而 tombstone 仍然有效；状态显示 cleanup_pending，不显示可用 Key。写入前被其他连接撤销时推进 revision 废止 intent；已知碰撞从 journal 取消归属，哪怕授权随后失效亦不把他人条目递给 GC。任一目标或协议变化要求新 Key/revision，不转移原值。真实网络同源路径/工作区变更需在 E1c/E3a 另绑定 revision 和重授权。
- Windows 采用 user-scope Generic Credential Manager，专属 HealthDesk namespace、随机句柄、CRED_PERSIST_LOCAL_MACHINE（同 Windows 用户/同机，不防同用户其它进程），现有 windows-sys 0.61.2 仅加 Credentials feature；不漫游，写副本与 CredRead 分配区擦除后释放。不开放返回 Key 的方法；非 Windows 明确不可用而不降级明文。Windows 测试 namespace 与正式 namespace 分离，合成 round-trip 等待真实 Windows CI；Linux 3 个 adapter 用例及 Windows 目标的类型检查（含合成 test）已实际通过。
- 通过真实 Accounts→SQLCipher→合成 provider 验证账户隔离、同账号成员共享配置但旧会话失效、目标/凭据 revision 更新拒绝 E1a 原许可；解密 metadata 字段正向对照并扫描哨兵无明文，家庭备份恢复新 account 后无凭据表记录，源账号仍保留且可显式撤销。个人备份仍只操作成员 Vault，家庭备份显式选成员/柜，不复制整个 account.db；无恢复授权复活。光凭密文扫描不作安全证据。
- TDD：安装标记 3 红→3 绿；凭据并发首次撤权、安装不匹配、碰撞换代问题均以明确红例修复。凭据专项 15/15（包括真实 SQLCipher 文件、双连接、重开），账号/成员专项5/5（含旧 E1a Grant），原会话既有生命周期8/8；首次整体纯原生专项48/48、Linux 隔离全库223/223（排除真实 OCR 一个），最终复制碰撞补丁后完整 Linux 隔离库 224/224（其中 network_policy 49、accounts::network 5，1 个实际 OCR runtime 单独排除，57.64 秒）实际通过。独立审查无内核阻断，发现问题已补。暂用真正 bundled SQLCipher 的隔离 Linux 核心（排除 Tauri GUI 和一个 OCR 真实 runtime 用例），并非物理 Windows。
- Web290/290、类型检查及 Vite 构建（体积警告）、错误码92/26（78 个 Rust 文件，276 非错误字面量/887 次，原旧错误串零回退）、打包7/7、E0静态 8/13/10/15（4个 adopted）、85 notRun、5负控、git diff --check 通过。URL 校验直接依赖锁内 url=2.5.9（不升级依赖），隔离编译暴露 R0 Result 类型歧义，显式标注既有错误类型，不变 R0 解析行为，完整回归保持。
- 暂未注册新 Tauri IPC、没有可调用的 Key 读取或真实联网、没有业务页/设置新入口；OS 锁/休眠的物理操作、Windows 真凭据读写、实际传输/取消/Key 防外发、浏览器诊断/导出和真实厂商另验。85 条 E0 验收不改成已通过。CI 专项及完整 Windows lib/bins/build 待本轮运行。下一阶段 E1c 受限传输与冻结实际业务字节验证。

## 2026-12-24 · E1a 原生纯联网权限与任务内核（候选）

- S5 PR #9 已按用户批准合入 main `27a4335`，P4 自 `b18e4cc` 无冲突同步至 `3f9b4ef`，原 7 份 E0 文件保留。三路 6.2 Astra Ultra 分别实现权限、任务状态与错误契约；第四路独立安全复核。仅 P4 独立分支推进。
- 原生 `network_policy`：8 个明确用途、设备/账号/成员域，默认拒绝，私密无可表示权威；现有程序及参考库升级保持独立，P5 保留不可颁发；定位与预警是本机能力而非网络能力。签发及再核对绑定安装、scope、principal、member、代次、目标、service、各 revision、任务号、精确业务摘要及截止点；AI 一次性冻结请求确认（包括 loopback），probe 只允许合成类型。暂停/恢复及独立设备 invalidate 换代；过期、权限变化、安全时钟回拨拒绝；原始有效期不得续期。可信 native snapshot 的产生及实际账户/OS 生命周期挂接留 E1b。
- 任务状态机覆盖 E0 十状态 100 种转移组合，进程内唯一 issuer + 检查溢出，非可复制 Dispatch 与仅用于回调关联的 Attempt 分离。发送/重试前匹配实际 RequestStamp，交付前再核授权及当前 attempt；拒绝重放、错任务、错用途、旧 attempt、取消/撤权/过期迟到，终态不复活。连接10s、总120s 并受更短原始及当前授权期限限制；天气仅明确发送前瞬态失败最多重试2次，未知送达/AI/非瞬态失败不重试。实际业务字节摘要计算、受限 DNS/TLS/peer、超限、取消传输及真实发送唯一性仍属 E1c；此处没有网络传输。
- 错误注册 92 项/26 域（增加 ai.permissionDenied、ai.authorizationChanged、ai.timeout、ai.cancelled，正常中英文案、原 65 旧串全部零回退）。其余 11 个仍是 E0 计划，不冒充已支持的真实厂商错误。公开清单标题由注册表计数与日期生成；原错误语义保留。
- 验证：授权单测 TDD 第一轮 5 红/3 绿；独立 revoke 新测试先红后绿。任务转移 TDD 红→绿，首次根集成 21/22（单调时钟夹具次序错误，未削弱守卫），最终根用 Rust 1.100.1 对实际 `network_policy/mod.rs` 与实际生成 `error_codes.rs` 独立联编 `rustc --edition=2021 --test -D warnings`，25/25（11 grants + 14 jobs）通过；独立审查补进程内 issuer 唯一、请求冻结验证、独立撤权、单一单调时间与缩短期限。Web npm test 290/290、vue-tsc/Vite 构建成功（既有打包体积警告）、打包契约7/7、错误码 --sync/--check（73 个 Rust 文件）、P4 静态 8/13/10/15（4 adopted）/85/5 负控、git diff --check 通过。
- 25 项只证明纯内核：N01–04、N05–09、N16、N19–22、A13–14/A16/A18 的部分策略守卫由合成单测覆盖；85 条 E0 整体验收仍 notRun，N15/N17–21 实际存储、备份、默认 IPC/监听和真实权限尚未验证。完整 Windows cargo test/build 已单列 CI 待跑；本轮不改正式配置、不注册 Tauri 命令、不接真实密钥、不联网、不修改数据库/设置 UI、不覆盖日用版或触碰健康档案。
- Windows 全量复验 [51551303031](https://github.com/ybochuan/HealthDesk/actions/runs/51551303031) 17:26 实际日志：专项 network_policy 25/25；完整 cargo --lib 196/196、--bins 45/45（0 fail）；默认原生编译、Web 290/290 及生产构建、打包 7/7、错误码和 E0 静态契约均通过。CI 产品树与 f6035bc 一致，唯一附加 Windows workflow；E1a 候选阶段通过，真实权限/传输/厂商仍另验。
- 下一步 E1b 原生账号/成员 authority、系统凭据安全存储、CAS 和撤权/恢复真实生命周期；E1c 受限传输与实际合成端到端检查。D6、P5 仍独立待办。

## E0 历史记录

2026-12-24（UTC+08） · E0 契约候选

- 用户授权四路 6.2 Astra Ultra 并行审查。网络权限、天气、模型 API、证据分析均已返回；采用统一 API、明确错误分层、城市级独立定位、账号与成员授权区分、可追溯确定性证据、设置仅管理配置 / 两项工作台独立业务页等裁决。
- 设计基线 a4ea01f6；现有 main 681f4098、S5 PR #9 原候选独立。当前分支仅 docs/p4 与实施计划，不修改根 PROGRESS.md、AGENTS.md、settings-registry.json 或产品源码。
- 实际静态验证：Node v24.24.0，node --check docs/p4/check-contract.mjs、node docs/p4/check-contract.mjs 退出 0：8 用途、13 预设、10 状态、15 拟登记错误语义、85 验收；5 个负向控件拒绝。83/85 或 85/85 实测之类说法不适用：所有验收状态 notRun，静态结构通过不等于产品/厂商/Windows 验收。
- 后续：E1a 原生纯策略；先写失败用例，再实现受限权限和状态机。E1b 凭据及账号/成员生命周期，E1c 受限传输。S5 合并后才修改设置入口；D6、P5、真实天气/模型联网验收独立，不改日用版。

## 2026-12-26 · 第二批候选 Windows 复验
- [第二批专项证据](../quality/qa-second-batch.md) 收录 399 项前端、27 项包装/离线/E2 合同、12 套浏览器、真实 150% 原生视图以及病程/睡眠/运动合成回归；默认产品 P4 门槛不变。真实来源、系统定位、签名和实际物理接受仍独立。
