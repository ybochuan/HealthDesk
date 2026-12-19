# HealthDesk 项目进度

更新于 2026-12-19 · Windows x64 · P0 本机验证已收尾，P1 已接通日常记录修订与恢复、冲突自动刷新、离线 OCR、CSV / XLSX 批量导入、复查提醒、就诊摘要与范围导出

[协作指南](AGENTS.md) · [验收矩阵](docs/03-实施与验收矩阵.md) · [设计审阅](design/v1/index.html) · [P0 验证](docs/05-P0技术验证报告.md)

## 状态口径

已实现指代码或设计文件存在。已验证须有对应的命令或运行证据。待实机、待样本和待产品验收分别列明。阶段状态不以主观百分比计算。

## 里程碑

| 阶段 | 当前状态 | 证据及范围 |
|---|---|---|
| 产品规划 | 已形成 v0.1 文档 | docs/01–03，含 33 项需求和阶段门槛 |
| UI v1.2 | 用户已认可方向 | [设计规范](docs/04-UI视觉与交互规范.md)，15 个场景、60 张图，双总览为平级主视图 |
| P0 | 本机验证收尾，独立验收待补 | [技术验证报告](docs/05-P0技术验证报告.md) |
| P1 | 开发中 | [存储层](p1/core/src/lib.rs) 与 [正式前端](p1/web/src)，从账号登录和注册开始 |
| P2–P5 | 规划中 | 睡眠运动、病程、专项、可选联网和多端按矩阵分期 |

## 本轮工作

- 2026-12-18　基于合成数据完成设计审阅，三条原型链路通过浏览器测试。原生实现另验。
- 2026-12-19　建立项目协作和进度文件。重新验证 P0，启动 P1 双总览与本地记录闭环。

### P1 健康日历与截止日联动 · 2026-12-19

- 月 / 周 / 日视图按日期汇集有效日常测量、已确认体检和复查，支持类型及来源筛选、方向键翻日、PageUp / PageDown 翻页，以及返回原报告页内锚点。总览体检趋势按采样日遵守选定截止日。按指标、单位和测量场景保存当前选项，切换日期或从日历返回总览时不因过滤后的列表顺序而跳到其他指标。
- 合成 A/B/C/D 用例先复现指标跳选，再通过。前端 25/25、类型检查、Vite 构建、离线 Rust 调试构建及独立 Windows WebView2 完整回归通过。回归包含 24 种月 / 周 / 日视图、逻辑尺寸、语言和主题组合，以及键盘、筛选、作废、报告锚点和截止日联动。
- GitHub 基线 94c1efd 的 17:41 安装包在已装 WebView2 的本机通过隔离安装、重复安装拦截和六个安装文件哈希核对；后续指标选择修复已在单独诊断构建上验过，未覆盖旧包。报告返回的键盘焦点已修复。合成报告闯关用例在旧测试版中因未恢复焦点而超时，修复后通过；独立 Windows 调试构建再次跑完全部桌面回归。本轮未覆盖安装包。干净断网无 WebView2、Windows 系统 DPI 和图例数量断言仍待补验；参见 P0 技术验证报告末尾的 P1 离线验收清单。

### P1 就诊摘要与范围导出 · 2026-12-19

- [就诊摘要](p1/web/src/Visit.vue) 从侧栏进入，窄窗在菜单中打开。默认截至总览选定日期，近 90 天，按日常指标、已确认体检和复查筛选。A4 预览显示就诊问题、时间线、来源和首末读数对照。默认最多 10 条并显示未纳入数量，可换选，超出一页禁止打印。
- [筛选逻辑](p1/web/src/visit.ts) 和 [原生导出](p1/core/src/export.rs) 支持按选择生成 CSV 和 JSON。姓名默认隐藏，备注和复查原因逐条授权。原件、文件名和就诊问题不进入明细。两次确认之间若数据变化、授权过期或成员会话失效，须重新核对。文件为明文，不可替代加密备份。详见 [数据规则](docs/02-技术架构与数据规则.md)。
- p1/web 运行 npm ci --prefer-offline --no-audit --no-fund --ignore-scripts、npm test（21/21）与 npm run build 通过。根目录运行 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（16/16）及 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。覆盖日期边界、可比场景、版本筛选、单次许可、改动失效、锁定拒绝和 CSV 公式转义。仍有主包大小和 Lucide 弃用提示。
- [桌面合成测试](p1/smoke.cjs) 检查两种语言和主题、1440×900 与 853×480 逻辑视口，实际读回明文文件。打印测试拦截系统打印请求，并独立使用 Chromium 打印样式生成单页 PDF。未操作真实打印机，未验证 Windows 系统另存 PDF、硬件页边距和原生缩放。样例截图位于 p1/out/visit-1440-zh-light.png 与 p1/out/visit-853-en-dark.png。

- ./p1/package.ps1 -Verify 通过。已装 WebView2 的 Windows x64 本机验证空目录安装、拒绝重复安装、文件一致性与安装后完整回归。额外导入 12 行合成血压，核实纸面 10 条上限、换选和逐条授权备注。调试版 p1/out/HealthDesk-P1-offline-x64.exe 的 SHA-256 为 C420B34BF4FF23BA2A98DC4361839FB9279BE1A0DAF54800BA0A3FD7769895CF，以下校验值仅对应历史构建。

### P1 复查计划与提醒 · 2026-12-19

- 入口为「健康总览 → 最近动态 → 新建复查」。趋势和人体两种视图共用提醒，按本机今天计算，展示需复核与最早到期的三条。点击复查计划查看全部待办和已处理历史。日历选择截止日，延期保留原日期与原因，忽略可恢复。
- [复查界面](p1/web/src/FollowUps.vue) 和 [状态计算](p1/web/src/follow.ts) 支持回查原始记录、主动选择新结果并确认完成。新结果被修订、作废或恢复后须重新核对。[原生事务](p1/core/src/follow.rs) 校验成员会话、结果版本与状态变更。成员库升级至 v4，旧版客户端无法读取升级后的库，建议升级前备份。详见 [数据规则](docs/02-技术架构与数据规则.md)。
- 前端在 p1/web 运行 npm ci --prefer-offline --no-audit --no-fund --ignore-scripts、npm test（19/19）与 npm run build 通过。原生 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（15/15）和 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。校验未确认报告不可关联、成员隔离、版本冲突、幂等重试、迁移及加密恢复。
- [桌面合成测试](p1/smoke.cjs) 覆盖今日到期、日历延期、忽略、重新开启、人工完成、作废后的复核提醒。1440×900、853×480 逻辑视口各检查中英文与浅深色四种组合。截图见 p1/out/follow-1440-zh-light.png、p1/out/follow-detail-853-en-dark.png。
- ./p1/package.ps1 -Verify 通过。已安装 WebView2 的 Windows x64 环境下，空目录安装、阻止重复安装、文件校验与安装后完整回归通过。人体总览重新开启需复核计划，只列出已确认 OCR 行，完成后从历史跳回 PDF 原文并核对值 318。当前调试版 p1/out/HealthDesk-P1-offline-x64.exe 的 SHA-256 为 ED0BAE13FB237DFD5B4B164597700F9CF98C8D32C57B873BE1D4F55572521987，下方校验值仅对应历史构建。
- 当前为应用内单次提醒，系统通知按矩阵归入 P2。每个计划可关联一个原始记录和一个完成结果，用户判断指标相关性。独立日历聚合、就诊摘要和范围导出仍待接入。尚未验收原生缩放与跨日长时间运行。

### P1 日常记录 CSV / XLSX 批量导入 · 2026-12-19

- 入口为「健康记录 → 批量导入」。支持血压、心率、体重、血糖、体温，每批一个成员、一种指标和场景。选择工作表、表头、日期格式后可调整自动映射的列，预览异常原因与重复行，取消不需要的行，核对后再保存。原文件保持不变。
- [导入界面](p1/web/src/SheetImport.vue)、[表格解析](p1/web/src/sheets.ts)、[日期与读数校验](p1/web/src/importRows.ts)、[原生事务](p1/core/src/lib.rs) 与 [数据规则](docs/02-技术架构与数据规则.md)。来源可回查到文件名、工作表和行列。逐条修订、作废、恢复及成员备份沿用现有流程。
- 前端在 p1/web 使用 npm ci --prefer-offline --no-audit --no-fund --ignore-scripts、npm test（17/17）与 npm run build 通过。原生 cargo test --locked --offline --manifest-path p1/core/Cargo.toml（14/14）及 cargo build --locked --offline --manifest-path p1/core/Cargo.toml 通过。含 CSV 2000 行边界、日期系统、精度、事务回滚、重试、锁定和备份恢复。
- 桌面合成测试 [sheetFlow](p1/smoke.cjs) 覆盖自定义列名、单位不符、重复、来源、换表、换表头、日期序号及公式拒绝。对于 1440×900、853×480 两种逻辑视口，各检查中英文与浅深色四种组合。截图位于 p1/out/sheet-1440-zh-light.png 与 p1/out/sheet-853-en-dark.png 等。另用临时 XlsxWriter 3.3.7 生成共享字符串、1904 日期系统的体重表，3 行取消 1 行，桌面核实仅保存另 2 行。
- ./p1/package.ps1 -Verify 通过。Windows x64 已装 WebView2 的本机环境，空目录安装、重复安装阻止、文件哈希比对、安装后完整桌面回归均通过。调试版离线安装包 p1/out/HealthDesk-P1-offline-x64.exe，SHA-256 为 ADA78CC30415C153B0BF5A3BBEC0EE7A0BEF1EFEF90BFEF9A6155B22DF3DBD6C。下方此前的包校验值只对应当时构建。
- 首版仅支持 UTF-8 CSV 和未加密 XLSX，4 MiB 以内，每表最多 80 列、含表头 2001 行。日期时间分列，使用本机时区，精确到分钟。暂不支持单位换算、整批撤销、保存映射模板或混合指标导入。只验证了合成文件，未做 Windows 原生缩放或真实设备导出兼容性验收。

### P1 离线 OCR 安装与附件复核 · 2026-12-19

- [安装包脚本](p1/package.ps1) 配合 [NSIS](p1/offline.nsi) 使用。先按下方命令完成构建，再在同一 PowerShell 会话运行 ./p1/package.ps1 -Verify。需要 NSIS、VS x64 CRT 可再发行文件及本机缓存的微软签名 WebView2 独立安装程序 .p0/webview.exe。安装到空目录，交互安装创建开始菜单快捷方式。应用内嵌模型、字典和 ONNX Runtime，安装包另含 DirectML.dll 和四个 VC++ DLL。
- 用户提供的 Linux 云端合成对测用已知单元格匹配，v5 整行 266/288，数值 287/288，21 处单位错误，一处 11 误读为 1。v6 单位复读的结果不外推至 v5。本机使用自动找列，不沿用标注框，未复跑 24 页基准。
- 收紧日期判断及拆分符号的处理。无采样日期时保留 OCR 原值和单位并阻止确认，用户可补录或跳过。校验模型缓存内容，识别失败时保留原件和手工标记提示。

- [Windows x64 开发安装包](p1/out/HealthDesk-P1-offline-x64.exe) SHA-256 为 CC3CCE0531D6338A6FA8CCB983CC074E36BE4D5297A020CC785E1F4D6BD43CCB。已装 WebView2 的本机新目录安装返回 0，重复安装返回 11，安装后可执行文件和 DLL 哈希匹配。未签名，未在干净断网系统验证。安装包与本机截图均位于被忽略的输出目录。
- 附件 p1.png 原样嵌入单页 PDF，安装后的程序自动识别「上次在左、本次在右」样本，12 行中生成 10 条待核对候选。逐行对照项目、本次值和单位，9 条完全一致，1 条 U/L 误读成 1/n，显示低置信度 58%。另 2 条带不等号不生成候选，保留原件。日期留空，尝试直接确认被阻止，趋势仍为空。[附件实测截图](p1/out/ocr-attachment.png)。

### P1 第六个增量 · 离线 OCR 报告识别

2026-12-19　导入 PDF 时保留现有 PDF.js 文字层提取；仅当某页文字层读取失败、有效字符少于 12 个或缺少数字或文字才把该页渲染为 PNG 交给原生端 OCR。首版采用 [ocr.rs](p1/core/src/ocr.rs) 中的 rapidocr-core 0.3.1 + PP-OCRv5 Mobile 检测/识别（与试跑一致的 736 限边、0.3/0.5 阈值、1.6 unclip 与 4 线程 CPU 设置）和 RapidOCR 同款 PP-OCRv4 Mobile 方向分类器；ONNX Runtime 1.31 由 ort 预编译库静态链接，模型与字典用 `include_bytes!` 编入程序，首次识别释放到应用数据目录 `ocr-models`，运行时不联网。调试版 exe 需与 `DirectML.dll` 同目录（预编译 ONNX Runtime 的导入依赖，实际使用 CPUExecutionProvider）。[取模型脚本](p1/fetch-ocr-models.ps1) 按 SHA-256 下载四个文件到被忽略的 `p1/core/models/`，源码不含模型权重。

- [ocr.ts](p1/web/src/ocr.ts) 只依据明确表头（检验项目/项目、本次结果、上次结果、单位；允许换列与轻微倾斜）分列，按文字行位置归并成行，采样日期仅在有明确采样标签和唯一对应日期时采用；数值或单位缺失、本次列出现多个数字时跳过该行。保留识别到的原值与单位（仅去首尾空白），不换算、不猜测；带不等号的数值（如 <1、>4.23）沿用现有规则不生成候选，可手工标记。候选置信度取项目、本次值、单位三格识别分数的最小值，低于 0.90 标为低置信度；识别单位不在常见单位清单时标「单位待核对」（不改写原文）。
- [Reports.vue](p1/web/src/Reports.vue) 导入时显示扫描页识别进度；OCR 只产生待核对候选（与文字层候选合并，最多 500 条），人工确认前不进入趋势；核对列表与表单显示 OCR 置信度、低置信度、单位待核对与未识别到采样日期的提示，点击候选仍沿用原文锚点定位。OCR 失败时仍保存原件并提示手工标记。原生 [ocr_page](p1/core/src/main.rs) 命令在识别前后校验成员会话令牌，锁定或切换后迟到结果失效；OCR 服务不读取档案库。
- 测试：前端 [ocr.test.mjs](p1/web/tests/ocr.test.mjs) 覆盖换列/倾斜表头、原值单位保留、日期歧义、低置信度与单位待核对、文字层判定；原生 `ocr_reads_synthetic_scan_and_keeps_coordinates` 对 [合成低对比度扫描表](p0/fixtures/ocr-table.png) 跑通真实 OCR 并校验坐标与低置信度。本机对 [ocr-table.pdf](p0/fixtures/ocr-table.pdf)（1 页 12 行低对比度合成表）实测：Rust OCR + 前端聚合得到 10 条候选，8 条与标注完全一致，2 条单位误识别被低置信度/单位提示标出（1/n、1/6），2 条带不等号的行按现有规则跳过；只说明本样本，不构成准确率结论。
- 验证：前端单测 13/13；`npm run build`（vue-tsc --noEmit + vite build）通过，仍有主包超过 500 kB 提示；`cargo test --locked --offline --manifest-path p1/core/Cargo.toml` 原生 13/13（含无日期待核对、跳过、确认阻断与备份回读）；`cargo build --locked --offline` 产出约 73.6 MB 调试版 exe（含模型与静态 ONNX Runtime），复制 `HealthDesk-P1.exe` 与 `DirectML.dll` 到 p1/out。[桌面回归](p1/smoke.cjs) 通过（约 90 秒）：原有场景保留，新增导入 sample.pdf 得 3 条候选（文字层 1 + 扫描页 OCR 2）；导入低对比度扫描 PDF 后 ≥10 条待核对、0 条已确认，低置信度提示与原文定位，人工确认一条后仅该条进入趋势。见 [低置信度提示](p1/out/ocr-low.png) 与 [确认后](p1/out/ocr-review.png)。
- 局限：自动找表头/列只验证了本仓库合成版式，未用多院真实版式、扫描倾斜/旋转或红章阴影样本验收；多行单元格、跨页表与旋转文字未支持（可手工标记）；未在发布构建或 Windows 断网新环境测 OCR 耗时与安装；P1 尚无正式安装包，`DirectML.dll` 目前随 exe 同目录分发。下一步用获授权脱敏样本评估，再推进 CSV/XLSX、复查、就诊摘要与按范围导出。

### P1 修订补充 · 体检趋势分组回退与修订冲突刷新

2026-12-19　[体检趋势](p1/web/src/LabTrends.vue) 在所选分组因修订或作废而消失时回退到第一个可用分组，分组下拉不再被隐藏。报告修订[原生校验](p1/core/src/reports.rs) 在写入前区分状态冲突与字段问题：版本落后、操作标识冲突、未确认或已跳过行、对已作废结果修订或重复作废返回 `revisionConflict`；数值、日期、单位、原文页码或定位框不合法仍返回 `pdfInput`。日常记录与体检报告在冲突后自动调用新增的 `refresh_session` 重新读取当前成员数据、载入最新版本并重置编辑表单，不再要求重新登录；提示改为「这条记录已有更新，已载入最新版本。请核对后重试。」。

- [reports.ts](p1/web/src/reports.ts) 新增 `groupIndex` 并在 [reports.test.mjs](p1/web/tests/reports.test.mjs) 覆盖作废最后分组后的回退；[tests.rs](p1/core/src/tests.rs) 新增 `revision_errors_separate_state_from_input` 与 `refresh_replays_latest_state_for_the_active_session`，覆盖两类错误码、失败不写历史、刷新只接受当前会话令牌。
- 本轮未重装前端依赖（依赖未变）。`node --experimental-strip-types --test tests/*.test.mjs` 前端 7/7；`npm run build`（vue-tsc --noEmit + vite build）通过，仍有主包超过 500 kB 提示；`cargo test --locked --offline --manifest-path p1/core/Cargo.toml` 原生 11/11；`cargo build --locked --offline` 后复制调试版 `HealthDesk-P1.exe`（14:33 构建）。
- [桌面回归](p1/smoke.cjs) 通过，并新增双实例场景：第二实例使用同一合成测试目录和独立 WebView2 目录，经真实界面先修订日常记录，再修订体检结果；第一实例的旧草稿提交后分别自动显示 v5 / 118·76 与 v5 / 5.15。见 [冲突刷新截图](p1/out/conflict-refreshed.png)。体检趋势分组回退目前只有纯函数单测，未做桌面实测。

### P1 第五个增量 · 日常记录修订与恢复

2026-12-19　从最近动态、健康记录或趋势读数打开[记录详情](p1/web/src/DailyEditor.vue)。血压、心率、体重、血糖、体温均可修订数值、日期、时刻、适用的测量场景和备注。变更须注明原因。作废后从趋势、人体视图和最近动态移除，在「健康记录 → 已作废」打开并恢复最后有效版本。列表遵循截止日期和指标筛选。

- [原生服务](p1/core/src/daily.rs) 使用 v3 加密库，原始测量不变，按顺序追加版本。按记录校验预期版本、操作标识与状态。旧版成员库首次打开后升级，旧备份只读导入。旧程序不支持 v3，请先保留备份。修改日期或时刻时按当前设备时区计算偏移，未修改时保留原时区。
- [前端测试](p1/web/tests/changes.test.mjs) 覆盖同日重复记录、测量场景变化及小数精度。原生测试覆盖五类记录共 15 次变更、错误版本拒绝和加密备份恢复。

- 按下方命令完成依赖重装和两端构建，补充用例后重跑前端 6/6，原生 9/9。[桌面回归](p1/smoke.cjs) 通过血压修订、趋势与人体和最近动态联动、作废后空状态、从健康记录恢复及备份回读四个版本。另通过 16 组登录注册、16 组总览与 8 组报告检查。日常记录详情实测为中文合成血压，见 [常规窗口](p1/out/daily-history.png) 和 [紧凑窗口](p1/out/daily-restored.png)，未覆盖全部指标的界面组合或系统原生缩放。

### P1 第四个增量 · 体检结果修订与恢复

2026-12-19　在[体检档案](p1/web/src/Reports.vue)点选已确认行，选择修订或作废，填写原因并确认。修订时逐字段展示前后值。作废结果退出趋势，可从档案列表打开原报告，选中作废行并恢复最后有效版本。版本历史保留原始确认、后续操作、时间、原因和各版读数，原 PDF、页码与矩形保持不变。

- [原生实现](p1/core/src/reports.rs) 在同一事务中校验预期版本、操作标识和状态转换，拒绝覆盖新版本、篡改原文定位或修订未确认行。旧报告按无修订历史读取。[趋势与核对页](p1/web/src/reports.ts) 共用当前版本，按最新有效日期、项目、单位与场景分组。
- 按下方复测命令重装依赖，前端 5/5、原生 8/8、类型检查及两端构建通过。[桌面回归](p1/smoke.cjs) 在合成数据上验证确认、修订、作废后移除趋势、恢复、跨成员隔离和备份回读。16 组登录注册、16 组总览、8 组恢复后报告检查通过，最后 8 组均验证四版历史和修订原因。见本机 [版本历史截图](p1/out/versions-853-zh-light.png)。
- 范围仅限已确认的体检结果。未保存的修订草稿离开页面后不保留。日常快速记录的修订、合并拆分和批次撤销尚待实现。自动化仍使用模拟逻辑视口。

### P1 第三个增量 · 本机账号与家庭成员

2026-12-19　启动 [桌面开发版](p1/out/HealthDesk-P1.exe) 先显示「登录 / 注册」。注册使用用户名和至少 10 个字符的密码，自动建立本人。进入成员列表后选择本人或添加家庭成员；工作台顶栏的成员姓名可返回列表。锁定或退出后需重新登录。

- [账号入口](p1/web/src/Gate.vue) 与[原生账号服务](p1/core/src/accounts.rs) 分离账号和成员。一个账号可以管理多位家人，个人记录、报告、趋势分开。快速记录、报告归属核实和备份均显示当前成员。成员管理令牌与健康数据会话分开，切换时旧会话失效。
- 本机数据在应用数据目录 accounts 下按账号区分。备份只包含当前成员，各成员须分别备份。登录后在「导入旧档案或恢复备份」选择来源，输入原口令并填写新成员称呼。旧数据只读复制，新成员不覆盖本人。跨机恢复时先注册本机账号，把原名 .hdb 放入其备份目录，刷新后导入。
- 暂无云端注册、密码找回、家庭成员独立登录或细粒度授权。当前账号持有人可以查看和管理全部所属成员。旧版共享目录的文件编号对已登录用户可见，内容需原口令。开发版仍仅推荐使用合成数据。
- 复测命令见下方。前端依赖重装、4/4 单测、类型检查、Vite 与 Rust 调试构建通过，原生 7/7 通过。[账号测试](p1/core/src/account_tests.rs) 覆盖重复注册、密码错误、跨账号拒绝、本人和家人隔离、过期令牌、重新登录、旧档案只读复制。

- [桌面回归](p1/smoke.cjs) 通过注册、进入本人、保存测量和报告、添加子女、验证空白记录、切回本人、备份、锁定、重启登录、刷新备份列表保留称呼、恢复到第三位成员。WebView2 验证登录与注册 16 组、双总览 16 组、恢复后的报告 8 组，使用 1440×900 和 853×480 逻辑视口、浅深色及中英文。合成截图见本机 p1/out/start.png、register.png、family.png。Windows 系统缩放仍待单独验证。

### P1 第二个增量 · 体检档案

2026-12-19　[体检档案](p1/web/src/Reports.vue) 支持核实所属档案、导入 PDF、逐页查看、缩放和点行定位。宽窗双栏，窄窗切换原文与核对。确认或跳过后保留行序，记录初始候选、最终决定和时间。未提交编辑仅在当前报告界面暂存，离开或锁定后清除。

- [文字表提取](p1/web/src/reports.ts) 仅适配带明确采样日期及项目、本次、上次、单位列的简单中文表格。上次值不入库。扫描件和未识别版式可保存原件，在原文点选或拖框手录。P1 尚未集成 OCR，不支持带不等号的数值入趋势。
- [体检趋势](p1/web/src/LabTrends.vue) 独立显示全部已确认采样日，按项目、单位及标本／方法／场景分组。点散点或下方读数返回报告页。重复原件按内容摘要拒绝，同日同项目另作提示。
- [原生存储](p1/core/src/reports.rs) 当前将 PDF 存为 SQLCipher 库内 BLOB，每份最多 8 MiB、40 页、500 行。校验原件摘要，备份使用一致快照，恢复时核对原文与元数据。旧档案首次解锁升级到 v2，旧备份只读恢复到新档案。旧版程序无法打开升级后的档案。大文件流式对象库、独立查看器权限隔离、完整修订和撤销仍待实现。
- 本轮按下方命令重新安装前端依赖，前端 4/4、Rust 5/5、类型检查及两端构建通过。新增[规则测试](p1/web/tests/reports.test.mjs)和[原生测试](p1/core/src/tests.rs)，覆盖分列、候选隔离、页内矩形、无效日期、重复确认、跨档案隔离、原件恢复及旧版兼容。
- [桌面测试](p1/smoke.cjs) 使用[合成 PDF](p0/fixtures/sample.pdf) 实测第一页本次 5.2 与上次 4.9 分离、未确认不入趋势、重复点行保留编辑、第二页拖框和日历补录、从读数回查两页、重启与备份恢复。WebView2 逻辑视口 1440×900、853×480 × 中英文 × 浅深色，共 16 组双总览和 8 组恢复后核对页通过。截图在本机 p1/out 下的 review.png、scan.png、source-compact.png 和 review-*.png。尚未实测 Windows 原生缩放。

### P1 首个开发版本

本机入口为 `p1/out/HealthDesk-P1.exe`，需要 WebView2。这是未签名的调试构建，仅使用合成数据试用。此增量原采用档案口令入口。现行入口和旧数据导入方式见上方第三个增量。

- 支持血压、心率、体重、血糖和体温快速记录。趋势保留原始精度，按场景分开，同日显示最新一条并可查其余读数，单点和缺测不补线。
- 趋势总览和人体总览平级切换，支持日历选截止日、7/30/90 天、4–5 张自选卡、部位关联、最近动态和明细。修复空状态切回有记录部位时图表容器被清空的问题。
- SQLCipher 档案隔离、锁定与超时检查、加密备份和恢复已有实现。前端仅保存界面偏好。数据库访问走原生命令。

### 2026-12-19 首个增量验证结果

| 层次 | 实测范围与结果 |
|---|---|
| P0 | Rust 2/2 通过。原合成 PDF 的 21 个字段与 3 个框一致。已有运行时的安装及重复安装检查通过，见[安装记录](p0/evidence/installed.json) |
| P1 前端 | 依赖重装、2/2 单测、Vue 类型检查及 Vite 构建通过。覆盖闰日、缺测、同日多次、场景与精度 |
| P1 原生 | Rust 3/3 通过，调试构建成功。包含锁定后旧令牌、错误口令、批量回滚、篡改和截断拒绝、原档案保留。负例会输出预期的 SQLCipher 校验错误 |
| P1 桌面 | [WebView2 自动化](p1/smoke.cjs) 在隔离临时目录通过空档案、快速保存、人体部位切换、加密备份、锁定、进程重启、查看原记录和恢复至第二个档案 |
| 布局 | 1440×900 与 853×480 逻辑视口 × 浅深色 × 中英文 × 双总览共 16 组，检查页面横向溢出、图表和读数，合成截图在本地 p1/out。修正英文日期混入中文月份，复测日期框及日历语言通过。此处未改变 Windows 系统缩放 |

### 复测方法

仓库根目录 PowerShell。本机工具缓存和环境脚本在忽略目录 `.p0` 下，使用 Node 24、Rust stable、MSVC、Perl 和已缓存依赖。其他机器按 [AGENTS.md](AGENTS.md) 配置工具链，用 npm 替代本机 npm-cli.js，并为桌面测试提供 playwright-core。

```powershell
. ./.p0/p1-env.ps1
cargo test --locked --offline --manifest-path p0/core/Cargo.toml --lib
powershell.exe -NoProfile -ExecutionPolicy Bypass -File p0/verify-install.ps1
powershell.exe -NoProfile -ExecutionPolicy Bypass -File p1/fetch-ocr-models.ps1
Set-Location p1/web
node ../../.p0/npm/package/bin/npm-cli.js ci --ignore-scripts --no-audit --no-fund --prefer-offline
node ../../.p0/npm/package/bin/npm-cli.js test
node ../../.p0/npm/package/bin/npm-cli.js run build
Set-Location ../..
cargo test --locked --offline --manifest-path p1/core/Cargo.toml
cargo build --locked --offline --manifest-path p1/core/Cargo.toml
New-Item -ItemType Directory -Force p1/out
Copy-Item .p0/target/debug/healthdesk.exe p1/out/HealthDesk-P1.exe
Copy-Item .p0/target/debug/DirectML.dll p1/out/DirectML.dll
node p1/smoke.cjs
```

### 剩余问题和下一步

1. 离线 OCR 首版已接入（仅合成版式验证）；下一步用多院脱敏样本验证表格定位与低置信度阈值，CSV / XLSX 日常读数导入已完成首版。复查与应用内提醒已接入。就诊摘要和范围导出已接通首版。健康日历首版及联动回归通过，下一项执行干净断网 Windows 首装与原生专项验收。
2. 按架构文档完善密钥分层、恢复中断、独立隐私检查和长时间自动锁屏实测。构建提示前端主包超过 500 kB，Lucide 依赖有弃用提示，待优化和迁移。
3. P0 仍待干净断网环境、缺少 WebView2 的安装路径、Windows 原生缩放和授权脱敏报告。P1 仍需原生缩放、键盘及减少动效专项验收。未通过发行门槛。
4. 审查中记录的其余小项待处理：窗口跨越 1200 px 时侧栏折叠状态不更新、自选卡本地缓存未限制 4–6 张、注册或建库失败可能遗留临时文件。体检趋势分组回退待补桌面场景。
5. OCR 尚未在发布构建、Windows 断网新环境或正式安装包中验证耗时与分发；`DirectML.dll` 与调试版 exe 同目录。多行单元格、跨页表、旋转文字与带不等号结果仍需手工处理。
