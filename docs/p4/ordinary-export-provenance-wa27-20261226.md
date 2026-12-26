# WA27 / H41 · 普通导出原生来源绑定专项：源码复核与实施契约草案

基线：`7eb372d2be82e39308937abdeaf8615653e16032`，tree `bb7b00d631c3d4b4425d34b65de9d3e819db9c25`。本候选仅审查、合成负控及实施契约，**不改变产品现行导出命令、不开放新 IPC、不改 main 或日用版**。待原生全类别投影和 UI 原子迁移完成再独立提验。W12 的正常业务 H41 哨兵测试及供应商授权范围仍分别保留。

## 1. 发现及范围

| 证据 | 实际行为 |
| --- | --- |
| `p1/core/src/lib.rs:155–172,737–789`、`export.rs:95–101` | 普通快照是当前已解锁的 Session（含普通记录与变更历史、无 W12/私密空间）。stamp 对该快照求 SHA256；不授予任意内容的披露权。 |
| `p1/core/src/export.rs:13–17,43–62,102–122` | 反序列化 ExportData，检查 format、行列形状、50000 行/32列、16MiB 内容和 4MiB scope；不解析 scope 的语义，不检查实际选中的记录、来源、修订、真实姓名或逐字段同意。nonce、stamp、digest、时钟绑定的是 renderer 自报内容。 |
| `export.rs:135–164,170–200`、`main.rs:585–619` | commit 对原样自报数据验摘要、快照、120s 和成员会话/发布阶段撤权；文件生成使用调用者提交的 headers/rows，而非重新组装原生记录。CSV/JSON 随机路径、公式中和、暂存清理均保留。print 只返空字符串，没有由原生生成文件。 |
| `p1/web/src/Visit.vue:17–41,80–131`、`visit.ts:13–100` | 正常 UI 按已选范围及可选字段构造展示/文件 payload，且不合并 W12。但该逻辑不约束另一 IPC 调用者的输入。原生快照 member 为 None，当前命名值来自 Vue props.member。 |
| `p1/core/src/tests.rs:697–727` | 现有 scoped_export 正控有意构造与原生测量无关的 `Note / =1+1` 验证公式转义、修改、快照变化和许可时效。不能当作来源校验通过。生命周期/私密恢复用例也有直接构造 ExportData 的夹具，必须保留原有负控意图并迁移其请求。 |
| `p1/smoke.cjs:709–755,803–831,3654–3680`、`h41_egress_tests.rs:17–83` | H41 已用原生 W12 已存行/关联哨兵证明正常摘要、打印回调、CSV/JSON、诊断及手机业务不主动包含它。这里补的是**有合法普通会话、已知合成哨兵的输入调用者**能否让官方普通文件 writer 接受未经来源绑定的内容。 |
| `docs/02-技术架构与数据规则.md:74–75`、`docs/p4/26-W12源码审查与方案收口.md:17` | 历史明确采用受信任桌面前端筛选及模板，H41 已留另立来源重建专项，不能反推当前 native 本已实施 DLP。以后新允许商用来源会涉及原始值再分发、历史/导出许可，宜完成官方 writer 来源绑定后再开放涉及该门槛的能力。 |

**优先级：P1 产品信任边界/许可合规工程缺口，不是未登录远程任意档案读取或任意路径写入。** 通用明文输出接收任意自报 cell，即使列名和 scope 伪装成正常记录，nonce/摘要正确也不证明来自普通记录。普通 token 不能凭该接口读出未知 private/W12 数据，已存在成员/路径/撤权防护不是本发现的失效点。攻击/错误调用者如果已经获取某条天气值，当前 app writer 可把它当作普通测量/备注/来源写入，突破本应用对该发布途径的预期语义。

威胁边界须精确：

- **可以约束** 本应用官方 CSV/JSON writer 不接受任意 renderer 字段、不能直接按 W12/安全卡/药箱/AI/新数据域提交来源引用、实际输出仅由当前普通来源、版本、选取范围与可选字段重建，默认匿名；原生侧合法文件位置及发布授权不回退。
- **不承诺** 同一用户在自己机器复制已看见数据、恶意控制已授权 WebView 自行调用其他可写健康记录接口把文字存为用户填写备注，或截图、粘贴、OS打印、外部工具手动再分发都不可发生。真正用户录入的普通记录文本应按其合法范围保留，不能靠正则猜出“天气/秘钥/敏感”而静默删除。即使硬件受控，普通数据数值也不是防隐写的通道。输出来源绑定不是内容 DLP，不能自动推导所有供应商授权或解除 WA27。
- `window.print()` 实际为 DOM → OS；native print permit 仅能绑定普通记录投影，并非 OS 打印内容的安全强制边界。保持正式摘要流程使用冻结 native 投影、A4单页/匿名选项，若进一步要求连 tampered DOM 打印也强制受控，需另立可信原生 PDF/print renderer 和物理验证，不凭本改造宣称该已完成。
- 此专项无 HTTP/供应商调用。既有远端 AI `p4_evidence.rs:312–385` 是 native 选中的已确认报告 allowlist 与精确版本投影；AI 归档 `p4_analysis_runtime/archive.rs:211–247` 从现有 native payload 构造字节、检查报告/参考版本后使用 `write_guarded_export`，不接普通 renderer arbitrary cells。家庭药箱 `accounts.rs:394–399`、`shared_cabinet.rs:489–548` 也按 native 数据和选择重建。安全卡独立 scope/凭据及诊断固定结构保持不变。本次不迁移其他输出域，也不让普通出口调用其 builder。

## 2. 建议的新内部契约（设计，不已注册）

在既有 `export_snapshot / prepare_export / commit_export` 入口原子升级 DTO；严格避免长期保留宽松 legacy writer。建议将 `request` 为单一 `#[serde(deny_unknown_fields)]` 的嵌套结构，以避免命令顶层未知字段由 Tauri 忽略而被误认为已校验。

```ts
type Locale = 'zh' | 'en'
type Format = 'csv' | 'json' | 'print'
type Category = 'bp' | 'pulse' | 'weight' | 'glucose' | 'temp' |
  'labs' | 'plans' | 'sleep' | 'activity' | 'routine' | 'episode' |
  'encounter' | 'medication' | 'reaction'
type RowRef =
 | { kind:'daily'; id:string; revision:number }
 | { kind:'lab'; reportId:string; index:number; revision:number }
 | { kind:'follow'|'sleep'|'activity'|'episode'|'symptom'|'encounter'|'medication'|'reaction'; id:string; revision:number }
 | { kind:'routine'; day:string; planOperation:string; planRevision:number;
     sleepId:string; sleepRevision:number; selectionOperation?:string; selectionRevision?:number }
type OptionalField = 'note'|'reason'|'doctor'|'diagnosis'|'advice'|'revisit'|
  'frequency'|'adherence'|'start'|'end'|'stop'
type OrdinaryExportSelectionV1 = {
 schemaVersion:1; format:Format; locale:Locale; from:string; to:string;
 categories:Category[];
 selected:{ref:RowRef; optionalFields:OptionalField[]}[];
 includeMemberName:boolean;
 // for print only, separately labeled user-authored question, max 240 chars;
 // reject any value/field on csv/json and do not include in data files.
 printQuestion?:string;
}
type ExportPrepareRequest = { stamp:string; selection:OrdinaryExportSelectionV1 }
type ExportPreview = {
 schemaVersion:1; permit:string; digest:string; format:Format;
 headers:string[]; rows:string[][]; selectedCount:number; omittedCount:number;
 // native display-only projections for A4 layout/comparisons and named option
}
type ExportCommitRequest = { permit:string; digest:string }
```

字段名为候选具体合同，耐久记录 ID 源自 native，不使用用户键盘输入、路径、JSON 对象中的任意字段访问、浏览器提交的新数据值。每个 row 引用按严格 id 格式/非零修订/枚举范围及当前成员验证。report index 上限沿用报告项目限制；routine 的 plan/睡眠/明确选择都必须与同一天当前有效状态对应，选择操作对必须同时存在或同时缺失。ISO 日期按 NaiveDate 精确 roundtrip，from≤to，类别唯一，记录和附加字段唯一且属于勾选范围；空集、无效引用、作废、未确认、陈旧版本或越界返回既有 INPUT_INVALID / RECORD_STATE_CONFLICT / RECORD_REVISION_CONFLICT / EXPORT_CONFIRMATION_EXPIRED 中适合原因，不回显原始输入。严格约束行数（CSV/JSON ≤50000、print ≤10）、选择描述≤4MiB、文件内容≤16MiB；在反序列化时限长/限数量并于构造投影时限字节，禁止巨量分配或静默截断。不会自动替选、换格式/语言或跨成员回退。

### 权威、预览、确认、暂存

1. 当前 `main.rs::export_snapshot` 继续保留普通读数据，新增经 native 生成的 typed eligible catalog（或在范围选取时按 native catalog 查询），明确它维护自己的版本和可选字段。保留现有 UI `visit.ts` 书写/导航计算作迁移期 parity 对照，不用于文件字节。Native 仅从当前成员 SQLCipher 普通已验证 Session/事件投影产生可选事实，不扫描 W12 或私密附加内容。
2. `Accounts` 负责 capture_member、读取当前账户 DB active member 的 display_name（可选）与修订/epoch；不接受 renderer 提交 memberId/displayName 等字段。Vault 以 operation_guard + 已验证普通记录快照重建事实；同时检查筛选、范围、同日顺序、关联显示和每项附加 consent。普通数据变化可保守全部过期，仍保留当前全 Session stamp 语义（W12变化本身不引入普通内容，不能改变旧 H41 正控）。
3. `prepare_export` 不写文件；先构造唯一 canonical output，返只读真实预览和一次性随机 permit、digest。摘要覆盖 schema、规范化选择、当前普通 stamp、实际输出 bytes（print 则冻结行/问题/比较模型）、授权所属、可选姓名原生版本；将选择和 digest 保存在 native 许可，不把 raw renderer rows 留入许可。UI 在确认界面展示同一 native 预览可审阅的行及准确数量、格式、匿名/勾选附加、明文警告；变化即废止此预览并重新准备，不能在 UI 变更后仍输出旧内容。保留取消优先焦点、失败原因、迟到结果代次防护。不存在可信用户点击的原生证明，不将 UI ack 当恶意同用户的安全强身份验证。
4. `commit_export` 只带 permit+digest；native 取专属当前 permit，核 120s 单调时间、成员/epoch/guard、原生普通快照 stamp 和精确选择，重新解析和生成字节，摘要/姓名修订/范围变化拒绝并重新预览。建议显式 `cancel_export(token,{permit})` 按 nonce 消费，陈旧取消/提交不得误消耗当前不同 nonce；锁定/切档/超时/退出即失效，读取不续期。只从 native 冻结 bytes 进入既有 `write_guarded_export`（暂存/fsync/guard 检查/失败回收），继续随机后缀、原有目录选择、明文提示、CSV BOM + 公式中和、相同 HealthDesk/1 JSON 字段键。无旧 shape fallback；未知 fields 应拒绝，若 Tauri 顶层额外参数被忽略，也不得影响输出。
5. 保持打印语义：print native 许可冻结记录投影、用户明确输入有界问题、比较模型和 A4<=10；renderer 在确认后只展示冻结 native 数据，`window.print()` 继续由 OS 管理。不存在普通 export file bytes；DOM 恶改不可由此约束；明确该物理门槛，不将它当作供应商原始值导出许可。

不要通过仅列名白名单/正则敏感词/过滤某家 provider 来修补：合法 headers 下可任意替换数据值，且用户原始备注可能具有同样字符串。原生只能证明自己读出了哪些允许的业务字段；合法用户输入保留。

## 3. 14 类详细投影/兼容矩阵

`p1/web/src/visit.ts` 当前合法行为是 parity oracle，Rust 各业务已有 validate/list/revision，原则在各模块增加窄只读 accessor/reducer，不把任意 serde_json::Value 路径/JS 合成标签作为来源。AI `p4_evidence.rs` 可复用严格 ID/版本与选择解码思路，但仅其 AI 支持的已确认报告 allowlist 不足以代表普通导出。不得把完整普通导出缩成 AI 的32条报告样本。

| 类别及现有 UI 分支 | 原生来源 | 投影/权限对齐 |
| --- | --- | --- |
| bp/pulse/weight/glucose/temp | `Entry` + `daily::list` 当前 active/revision；纯数字文本、原始单位/场景 | 5个枚举值，date/time/zone/offset 原样，`values.join(" / ")`；source仅 ` · ` 前来源，不导出文件名/batch；默认不带 note。每一测量方案只包含当前有效行。 |
| labs | `reports::list/result(index)`，确认当前且非跳过/作废、精确 report/index/revision | date-only 不假造时刻/时区；原指标标签/值/单位/场景、PDF顺序号+页码+结果序号，保持无原文件名/附件/原始报告内容。当前模板没有 range/flag，不能借本专项新增未协商字段。 |
| activity | `activity::list` 的 create/correct/void/reinstate/TCX合并及撤销等有效来源 | 归开始记录日；持续分钟使用 frozen offset，跨午夜不拆输出记录，活动种类、强度、距离、步数和TCX/manual；用户查看原备注仅 opt-in。 |
| sleep | `sleep::list` 当前 primary，复用 source import/link/select/undo 规则 | 归结束当地日；持续分钟/开始至结束、夜睡/小睡、CSV/manual。时间/offset不变；撤销来源、作废不误纳；旧 UI id 未带 revision，native必须绑定当前有效 revision。 |
| routine | `routine::list` + 有效夜睡来源，`routine.ts::schedule` 的生效日、工作日/周末、显式选择/未选择歧义 | key为 wake date+精确有效计划/选定夜睡和选源版本；窗容差状态和实际入睡/醒时不是任意 renderer 判定；仅 target/source/deviation 都有的行，不含自造来源。 |
| episode (course & symptom) | `episode::list`，父病程/子症状各自 current active/revision | 与范围重叠病程裁剪显示from、当前结束/持续状态、原名称/等级/来源、父关联；症状自身日/时区且父有效；只显示当前范围；备注选入才带。 |
| plans | `follow::list` 原计划及当前 due/state/result，绑定当前活跃对应证据 | 当前 due 行；完成/复核/略过/开放按原状态和当前来源来算，旧UI id无版本；原因 opt-in；只输出所选相关行编号，不带内部ID/文件名。 |
| encounter | `encounter::list` 当前有效记录 | 医院/理由/科室普通字段；doctor/diagnosis/advice/revisit/note 五字段逐个明确，未选隐藏，不展开未选关联报告/病程。 |
| medication/reaction | `medication::list` 有效记录，关联当前病程/症状/就诊指令精确 operation/实际药品及有效状态 | 实际记录日/时区、名称、剂量或反应中立文案；frequency/adherence/start/end/stop/note 各自允许条件（起止必须落选中区间、unknown遵循隐藏、反应非因果）；关联只解析所选可访问 current record。共享药箱引用不读取全家库存。 |

- 原排序 `model.ts::newestReading`：按记录当地日降序，同日已知真实时刻（墙钟-offset）优先、未知后、date-only不虚构；跨时区跨日比较使用真实时刻；稳定同键保持当前业务顺序，repeat hour/DST 不混读。比较分组仅当前允许日常/lab的同类别/项目/单位/场景及区别真实时间，现有其它类别不做趋势。
- 关联 refs 按 canonical selected order 映射 #1...，既有分隔符（普通箭头；就诊/药物圆点）保持；未选、不存在、跨成员、已撤销或陈旧关联无名称、无计数、无独立引用。
- 沿用中英文精确现有 headers/messages 以及单位/日期/隐藏规则。为防两套翻译漂移，建议由单一版本化 `visit-export-labels.json` / 生成器产生 Rust 固定字典和 TS 预览对照；native 不把 locale 当任意 label。保持已发布 JSON `HealthDesk/1` 与 CSV BOM，列标签唯一；遇真实需要修改格式或排序另经用户批准并显式升级。
- 分类之外的 E3 AI、外部导入账本、W12 环境历史、口腔/人体/女性健康、共享柜、私密空间均不自动纳入此次普通出口。各专属授权导出不从这个通用路径跨域调用。

## 4. 分批开发、验证与责任

1. **OV0 冻结契约与基线**：先 RED，存入既有合成 W12 已读 marker 使旧 writer 接受文件的实证；合法普通文件/公式、合法 note/姓名、scope、许可时效和现有 H41 正控不删。编制全部14类真实业务合成 goldens（zh/en），确认 current `facts/numbered/comparisons` 输出和 native 当前来源一致；另测出入字段、长度、重复/未知/版本/票据和独立域。只新增非注册合同/fixture；不开放半成品。
2. **OV1 native canonical projector**：按独立域分工：日常+lab+follow、sleep/activity/routine、episode/encounter/medication/reaction，统一 DTO/label/order 文件由协调者维护。每组从真实 synthetic SQLCipher 已验证数据构成 row refs/字段和 expected bytes，错误/过期/跨成员拒绝；新增 projection 功能先只在测试调用，不替换正式 provider/IPC，不留可用于 arbitrary writer 的公开兼容 API。全部14类 parity 符合，测试真实语义而非照抄 mock JSON。
3. **OV2 原子切换**：native Vault+Accounts+Main 改 request DTO/permit，Visit.vue 使用 native preview+新 commit/cancel，覆盖实际 Settings/Timeline 导航初始范围和焦点；原测试、smoke IPC 拦截、Q4 交互 mock 同一提交更新，旧 shape/旧恶意 payload 直接失败或任何额外字段无影响。现有 `write_guarded_export` 为内部 bytes 写出器并维护分析专用调用者，不接受 WebView bytes。无 fallback；通过全原生/前端/实际 Tauri 合成后才允合并。
4. **OV3 独立复验与决议**：真实 Windows 隔离 WebView2，检查 SDK/权限、锁定及睡眠的旧票据、实际输出 bytes、真实用户可读性、版本与 A4单页打印；输出范围分母单独登记。通过这类 writer 闭环不自动放行供应商或 W12 导出，真实供应商/许可证、业务部署、用户明文导出、备份许可与物理打印分别确认。确认 AGENTS 和 PROGRESS、技术规则74行改为新事实后再合并。

### 验收台账初始（方案时未实施）

| ID | 判据 | 证据/状态 |
| --- | --- | --- |
| OV-01 | Native ordinary snapshot 无 W12 marker；合法同成员普通文件正常可导 | 旧版实证：合法CSV/JSON、已知W12哨兵缺失、重放拒绝；新版本未实施 |
| OV-02 | 旧 writer 同样合法 stamp/scope/headers 但自报 W12 cell，不应为官方来源写出（旧版本差异实证） | 旧版实证：相同合法headers/scope/stamp的两份JSON/CSV含调用者自报哨兵，实际复现；新路径必须变 RED→GREEN，不能通过禁普通导出或只改故障断言 |
| OV-03 | 新 DTO 无 arbitrary rows/headers/source value/scope 字符串，嵌套未知字段/旧 shape 拒绝，额外顶层字段不得改变输出 | not-run |
| OV-04 | 14类 native/source parity × zh/en × CSV/JSON/preview；name 默认匿名，显式附加值来自当前账户而非 renderer | not-run |
| OV-05 | 每行 optional enum 逐项、未知/重复/错类型/区间外字段拒绝，不带未选备注/原因/原件路径/供应商原始数据 | not-run |
| OV-06 | 日期/时区/DST/重复时刻/跨午夜、各有效态/导入 undo 与归属、routine歧义、follow源失效和版本/关联编号 | not-run |
| OV-07 | 非法 ID、陈旧/未知修订、作废/未确认、非当前成员、不同类型碰撞、未选/越范围/0行/>50000、print>10 | not-run |
| OV-08 | 旧 nonce/replay、120s、快照变化、原生姓名或来源变动、取消/重新准备、A/B/A、真实应用重锁及独立会话票据拒绝 | not-run |
| OV-09 | 精确预览→确认字节相同、旧回执迟到/焦点安全、失败不遗留半成品，CSV 公式中和/BOM、JSON HealthDesk/1 格式/键唯一、16MiB限额 | not-run；保留既有 scoped_export 和 staging 故障用例 |
| OV-10 | 正常 UI 初始摘要 A4 10行、匿名/可选姓名/文字、键盘确认/取消、至少1440×900与853×480双主题双语言、打印回调/单页 | not-run；不宣称控制任意 renderer/OS 打印 |
| OV-11 | 实际 Tauri 新 shape/旧 shape、合法与非法文件对照，无跨域原始 W12/+私密/AI/柜输出；其它独立导出及程序更新原有边界不回退 | not-run，Windows独验；不跑真实用户档案 |
| OV-12 | 供应商产品/历史/备份/再分发/来源标签真实许可、真实运营额度，实际部署和真实OS/权限验证 | 权限/物理另验，不能以来源投影合成绿替代 |

证据路径：[源码负控与正控记录](evidence/ordinary-export-provenance-wa27-20261226.txt)，[隔离合成试验代码](evidence/ordinary-export-provenance-wa27-fixture.rs.txt)。本文件不将方案成熟度等同实现或实际许可通过；任何 WA27 从未验变已通过必须有新候选真实回归及边界说明。
