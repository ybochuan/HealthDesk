# M6 F0 第五批 · D0 报告/照片元数据、原件绑定和有效事实纯合同

2026-12-29｜独立父 `aaa089d9536dba0569074384da2a2eca330abb49`（D1a）；沿 dbf92bee 总纲、234b591普通七域。**只新增docs/quality纯合成验证。没有读取/创建任何真实报告/PDF/照片，未解析媒体、运行OCR/临床值判读、接业务库/真正权限/Android UI/OD1/网络/生产发送，不启F1、CI、Windows或Codex。**

## 真实源码及原件边界

- 桌面 main `f5d10138c05d48da6768c974a9eb23e71c717dda` 冻结真实 reports.rs 54664a30 的2–3、7–62、69–215 行（LabRow/Decision/Change/Report、digest、valid、result）；lib.rs 原decimal/is_id/Result、完整error_codes。**真 Rust纯源切片**运行合成元数据及内存标记字节，不调用Vault、SQLCipher、原件文件、数据库、serde_json实际解码。真实TS reports.ts 976c1ea/ labHeaders.ts 8bae16c 原样运行；Reports.vue 3f0a5de、pdf.ts 0e248d4（PDF.js getDocument及≤40页）、LabTrends.vue 8350c9e、ocr.rs 80dc448（坐标与原始置信度）源码静态核对；12精确blob见source-lock。Android PR20 2352 完整verification metadata用于依赖校验，父C2合成Subject/Lease类型复用，不是实际授权。
- 实际报告元数据 `Report` 含 id/name/pages/candidates/ocr_issues/decisions/revisions/audit，**本身不含 digest 或媒体类型**。原生 reports 表独存 digest UNIQUE + pdf BLOB + metadata；读取原件时重新 `digest(bytes)` 与存储hash比对，导入时写入原始bytes+digest。源事实不以文件名、OCR值、索引相同或最新版本猜同一原件。手机与桌面各自原生身份/文档ID未来需显式已验证映射。
- 实际 `digest` 仅验≤8 MiB、PDF开头、尾段1024 bytes有EOF标记，再计算SHA256。用**内存合成标记字符串（不是真实可解析PDF文件）**验该函数实际行为与Python hashlib固定SHA：原 `f27b9e529af766681a4a9b69df9502dcf42f85108dca4d3266512f08cf061ddd`，改内容后 `4513e8b4e1de8f247e5291da191372cdec2b62a4c0919761067f6b716e8e66b7`；错误类型标记/不完整尾段/超限拒，8 MiB边界通过。原生函数通过标记而非完整结构解析，是**已观察 P0边界，不得把 digest 匹配等同真实PDF/有效内容**。现真实桌面导入流程先PDF.js openPdf、检查页数再调用native，仅静态核对，未运行。
- 候选只接独立合成OriginalEvidenceFixture（模拟未来实际本机权限+已验证原件类型/结构）与MediaClaim的完整一致证明：当前scope、source reportId、小写64hex digest、媒体PDF、真实PDF MIME、页数、长度一致，未证structure/缺proof/摘要变动/错ID/页不投影。该布尔fixture不是文件解析认证，不可直接作为产品authorizer，内存标记串无法证明是真PDF。PHOTO与PDF类型始终独立，照片伪扩展名/伪MIME不改变类型；不创建替代PDF、不用伪PDF元数据承接照片。未来真正手机照片需要独立媒体授权/原件类型与digest/页或片坐标规范；转换为PDF须明确衍生件关系、原件不变和单独授权，本轮未做。

## 原件锚点、采样/原值、确认事实

- 1..40页，LabRow页号正且≤页数，rect[x,y,w,h] 为0..1000原坐标、宽高正、边界≤1000，不四舍五入、不重定位。月/日合法、共同子集正四位年；实测 native 接受 `0000-01-01`（十字符且chrono回写相同），候选拒此日期，不自动造正常日期。无采样日期仅OCR置信度存在时的未确认候选或原样跳过可留，确认必须合法原采样日，不用报告导入日/今天补。置信度0与缺失区别，不生成或重算OCR置信度；页级failed/noCandidates只是候选覆盖状态，不是临床阴性。
- 原度量名、原decimal文本（目前native限制1..6整数位、可选1..4小数位，保留“001.2300”“0.0000”；负值、<号、指数、超精度不默转或填0）、单位、context、range、flag全部原文。range/flag的空白=notRecorded、原报告未提供=notProvided、原报告文字=recorded；不查外部医学标准、不自动判读箭头或症状、不补参考区间。实际TS按 metric/unit/context 分组，range/flag仍随每条原结果原样回读；不同单位/context不自动合并，不用norm覆盖原值。原样采样日期来自明确原栏（真实TS extract对合成cells明示采样栏、缺日/多个日期/孤立数字拒）；生成的OCR/文字识别row仍仅candidate，趋势不显示未确认草稿。
- **初次Decision不是Revision**：候选数组稳定source index，Decision{index,row,skip}无operation；audit原import时间＋每次初始决定原audit。允许候选不按索引顺序复核；manual仅下一个连续扩展index（≤500），manual无原候选（不能编造source index），初始决定的native保存事实未来必须明确登记原reportId、digest、source index、原页/rect/决策版本和原审计；不从昵称/日期/指标/array index猜历史operation。候选原行不可变，并保留初始Decision和原audit、有效当前行与后续Revision；本轮无实际source registry或新持久账本。
- **P0实际差异**：native Report.valid对原candidate的非skip初次Decision未锁原page/rect，实测可将初次确认移动至另一页；后续correct则明确要求同当前page/rect。实际UI的人工画框是新增manual index不是已有确认改锚。本候选保守地要求已有candidate初次确认保留原锚点，不合的原source记录不投影有效事实；未来真实原件、人工作证与已授权范围审阅后另处理，原始候选/原决定历史不静默删除或改写。另native audit只核长度1+decisions.len，实测不合法时间戳文本“not-a-timestamp”在元数据shape中被接受；候选额外检查时间戳语法但**不是认证审计来源或真实时间/顺序**，无真实source证明时不可承认为有效导出依据。
- skip只允许已有候选且row逐字等同原候选，source原样仍存；skip、pending都没有native confirmed revision（Report.result返回None）。TS currentResults对skip也有UIversion=1，但series过滤，不能将展示数字当真实native版本/已确认记录。只有confirmed且未void才进趋势；correct用原每行expected和同page/rect追加原operation/time/reason，void/reinstate历史保留不删。候选只读source revision，不变成target CAS/回执，真实Vault::review/revise重放事务与原子备份仍未验。
- 当前scope由同一合成fixture捕获/当前Lease、原件owner与member匹配；错成员/账户、锁、旧epoch、缺或非当前支持原件proof整投影拒绝，无原文、计数或部分确认事实输出。允许访问后仍仅模拟看metadata。真实授权必须使用现有native MemberGate/Vault并独立核原件证明，不解除任何旧权限围栏。

## 本轮实证（新分母，旧D1a/C3/C2/F0不累加）

| 入口 | 本轮证据 |
|---|---|
| Rust 1.101.0 offline locked 实际报告源切片 | **173/173**＝122 LabRow pending/confirmed双入口（61合成rows各两次）；15 metadata/result阶段；29 metadata（27拒绝+两项实际native接受观察）；7纯内存marker/digest/8MiB边界检查，非完整PDF解析。native stdout SHA256 `32d39e200f53d7d517fbd02eb68dc86fbff48a5cde2aab12afac4bbd07886b7c`。 |
| Node24.24.0 真实 reports.ts + labHeaders.ts | **29/29**＝15阶段当前/趋势、6原文字段状态、2 skip观察、6合成文字cells（显式采样/缺日期/多日期/无明确本次/孤立数字等，未运行OCR或PDF.js）。 |
| Kotlin2.0.21 | 固定拒RED exit1，198断言85失败（stderr SHA256 `936b1e534d77ad63b93932ebc1382543125911d4fd6b558234b4a5739485d4bf`），GREEN **198/198**；122字段/15阶段/29 metadata/32原件scope、纯digest、显示状态/不可变原值。Java SHA256对同两组纯内存标记原bytes校验一致，不是实际文件摘要/页面结构证明。 |
| 共享投影 | **15阶段**：源原候选、初始决定/版本/skip/void、原row字段、pending及原有趋势分组 TS/Kotlin byte-for-byte一致 SHA256 `f4bfd7629bc393595c3fab8b5d39975dc605ae1864ff775d672a1d941805c3c9`。skip UI显示版本与真实native无有效版本差异另明确。 |

`bash check.sh <desktop-f5-root> <android-2352-root> [candidate-reg-root] [parent-F0-test-dir]`；M6_RUST_BIN/M6_KOTLIN_DEPS/M6_D0_VENDOR。离线合并已核F0 与D2 SHA2 vendor：`python prepare-vendor.py <desktop-root> <old-F0-vendor> <D2-SHA2-vendor> <new-output-dir>`。56官方crate闭包/47 Cargo.lock registry身份（含SHA2 0.10.9）均逐项目原lock核SHA，10Kotlin/JUnit jar锁与最新2352完整metadata核对，12源blob；只从临时目录执行并校验固定RED/GREEN/TS/native输出。无需新依赖下载或源文件写入。

## 后续硬门禁

正式M567合入主线并批准F1以后，D0先明确手机原生媒体权限、文档类型、同成员库原件/摘要/页锚点原证据及非空备份/恢复与撤权。真实PDF解析、严格类型（照片独立）、实际原件size/page/hash/metadata绑定、不可接受的原文件与原审计、初次Decision持久来源映射及修订/原子回执必须验；真实OCR草稿与人工确认分离，未授权原件/草稿/关系不进入趋势。报告D0确认行版本权威后才允许D1b复查/就诊关系或真实D路线OD1，不能用本纯fixture伪造确认、原件或医学证据，不新建第二报告账本或启用生产发送。**目前D0本机手机媒体/报告业务、原生权限、备份恢复、实际跨端收发全部未实施/未验。**
