# HK6-A · 双端健康知识入口映射冻结设计

2026-12-30，独立设计候选。父提交 `339312ea772235aadbe7a52f9cf8012171e83294`，对照主线 `82bbc8e7229e8d1dbb9c54568364e2d34082f494`。未开发/未接入产品，未运行平台或远端 CI。HK4 第九批（520a447）178篇草稿/356段/121源、91/144方向、审核通过0；仅作为背景，不引用草稿正文或未知ID，不依赖第十批。HK5 e77de790 仅合成合同，不授权更新/分发。HK6-A 不修改数据、生产 IPC、代码或日用版。

## 1. 已读代码证据与边界

- V1 catalog：`p1/core/medical-reference/catalog.json` blob f83bbc197c23899e39a7b74947315265439273b7，schema1/version1；33个稳定ID、34来源。现有 V1 词检索/详情不是新公共包批准。
- 桌面业务路径 `p1/web/src/Reports.vue` L16,205,536（确认报告/原件回跳）；`LabTrends.vue` L15,83（点位）；`Desk.vue` L743–773,833–834,902,1218,1266,1430–31,1470（报告/趋势/日常/设置/弹窗/原件回退）；`model.ts` L1–3（bp,pulse,weight,glucose,temp）。`MedicalReference.vue` L59,73,115 调用 medical_reference_info/search/detail；请求只含查询、分类、分页或ID。L164–179 已有显式旧比较入口及本地临时 reading；HK6 不复用 carry-reading 接口，不扩大旧比较功能；旧报告的range/flag、回原件和旧显式交互保留不变。
- `medical-reference-view.ts` L5–15：现有 canLinkReading 使用显式ID优先，否则 NFC/trim/lowercase 后精确词匹配。报告没有稳定指标ID，从确认行抽取纯静态名称查词只作为提示；不允许模糊/子串命中自动跳转，选定的ID不等于医疗编码。
- `SleepPage.vue` span/夜间/午睡；`activity.ts` L2–3 定义 walk/run/cycle/swim/strength/other 与强度 unknown/light/moderate/vigorous；`ActivityPage.vue` 为普通运动记录页。以上10个桌面文件（catalog、Desk、Reports、LabTrends、MedicalReference、model、SleepPage、activity、ActivityPage、medical-reference-view）在主线和冻结父树 blob 完全一致（10/10）。
- HK2 候选 `p1/web/hk2/Reader.vue` 750ca11027c5ca8bbe2c43848b4c0cce701cf870；沿用 HK1/HK2 投影和来源摘要设计。HK3 独立 `mobile/hk3/src/main/kotlin/org/healthdesk/hk3/Catalog.kt` c88b4120db9f0a0aa58b0558c060eba28da85bf4：L26–78 仅读已编译asset，校验SHA、16MiB、schema2/appID/manifest、只读 SQLite，临时文件finally删除；当前只读取pending/synthetic，distribution必须blocked；`ReaderActivity.kt` 612beab09b5c16da7e5e1f44cc9ca23de23cfe34 为独立候选，不等于普通App接线。
- 主线普通 Android `mobile/android/app/src/main/kotlin/org/healthdesk/preview/MainActivity.kt` 7ce3eb2690a9f91780f0a38ccfcdb8dad8ad767f L296–324（体重、测量页）；同目录 `MemberGate.kt` 9d0b71bd8bbb5b74486df4b4368c09cd5464a96f L273–312（体重gate），`MemberStore.kt` 1c0ea3c39afc4936c39d74df6c9d27e81664540c（实际会员数据库）。`mobile/android/app/src/m6Lab/kotlin/org/healthdesk/preview/ManualMeasurements.kt` 5f1eedeede582542181cb83500ae7be32d8928a3 L7–11 显式 bp/pulse/glucose/temp；`ManualSleep.kt` 795207fa5500a7ad776886a3e9179544b742316e L29–55明确span不等于净睡眠；`Motion.kt` 21de9cb367ab05aed7e9953da150aceedb660c4f L8–10,L48–55,L113–123 为本地手工运动，不等于设备流。
- Android M6 扩展普通域在独立原生准备候选 cd0f165ef0f0c5a25d28a2fc7004ab78895d850b 证据：同 m6Lab 路径 ReportPanel.kt 34078b61e6dcc5b09d50a5cc74a75e578239ffec L16–37原字段、ReportSession.kt 712e99361ce3912cfb1b3ff8ad884d2fa051db40 L7–39是sample/当前会话，ReportState.kt 23833190467c81d2e15e8b29c9c8b28bbadd86ae L50–55确认动作；在当前主线查找未返回这些文件，故仅候选不作生产已实现。Cycle/Oral/Meal/Life/Medication/Encounter/Episode 等只允许未来已审主题分类入口；无现有33 ID的领域不能强接。
- H8/H9 Android 合成验收原生34/34不构成全设备接入；桌面 `p1/core/src/r3_delivery.rs` 03d600e730a2180958ea2794adf79793c65f5ccb L226–243 只接受 weight/sleep_session/daily_steps；真实 Windows receiver0/1。同步是授权下的健康事实，不是知识检索服务。两个程序各自健康数据库，知识包资源副本独立，不共享数据库/健康记录，包版本仅按公开知识契约对齐。

## 2. 稳定 ID 清单（现有33，逐一冻结）

M=业务枚举可确定知识ID（新匿名入口仍未实现）；C=从已确认报告/趋势文字选出精确候选并由用户确认（不能自动绑定）；P=已有业务但仅规划通用主题按钮；U=缺少确证业务入口。所有链接均只表示学习主题、不表示记录等同于医学概念。C 类统一适用 Reports.vue/LabTrends.vue/Desk.vue 以上路径；Android 报告待主线接入验证。来源 ID 直接来自 catalog，非新增医学结论。名称去重唯一时也不能取代样本/方法证据。

| 稳定ID | 原中文名 | 入口证据状态 | catalog来源ID | 拒绝/限制 |
|---|---|---|---|---|
| `bp` | 血压（收缩压／舒张压） | M：Desk Entry.kind / Android ManualMeasurements Metric | aha-home-bp、cn-bp-2024 | 不能拆成假造独立SBP/DBP ID；报告血压文本需明确语义 |
| `fasting-glucose` | 空腹血浆葡萄糖 | C：报告/趋势原字段精确名称候选，需用户确认 | niddk-glucose、nlm-results、cn-reference-intervals-2024、cn-diabetes-2024 | 只有明确空腹血浆葡萄糖；日常指尖空腹仍为glucose |
| `hba1c` | 糖化血红蛋白 | C：报告/趋势原字段精确名称候选，需用户确认 | niddk-a1c、nlm-results、cn-reference-intervals-2024、cn-diabetes-2024 | 不将A1C变成日常血糖 |
| `ldl-c` | 低密度脂蛋白胆固醇 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-lipid、nlm-results、cn-reference-intervals-2024、cn-lipids-2023 | 不推断计算/直接法 |
| `total-cholesterol` | 总胆固醇 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-lipid、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `hdl-c` | 高密度脂蛋白胆固醇 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-lipid、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `non-hdl-c` | 非高密度脂蛋白胆固醇 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-lipid、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `triglycerides` | 甘油三酯 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-tg、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `alt` | 丙氨酸氨基转移酶 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-alt、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `ast` | 天门冬氨酸氨基转移酶 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-ast、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `ggt` | γ-谷氨酰转移酶 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-ggt、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `albumin-serum` | 血清白蛋白 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-liver、nlm-results、cn-reference-intervals-2024 | ALB等文本只作候选供确认，未明确样本拒绝绑定 |
| `bilirubin-total` | 总胆红素 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-liver、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `creatinine-serum` | 血清肌酐 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-creatinine、nlm-results、cn-reference-intervals-2024 | 不把尿肌酐或无样本的通用肌酐绑定 |
| `egfr` | 估算肾小球滤过率 | C：报告/趋势原字段精确名称候选，需用户确认 | niddk-egfr、nlm-results、cn-reference-intervals-2024 | 不得推断计算公式 |
| `uric-acid-serum` | 血尿酸 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-uric、nlm-results、cn-reference-intervals-2024 | UA可能歧义，拒绝自动绑定 |
| `urine-acr` | 尿白蛋白／肌酐比 | C：报告/趋势原字段精确名称候选，需用户确认 | niddk-uacr、nlm-results、cn-reference-intervals-2024 | ACR可能歧义，拒绝自动绑定 |
| `urine-protein-strip` | 尿蛋白（试纸） | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-uprot、nlm-results、cn-reference-intervals-2024 | 尿蛋白并非都为试纸；拒绝推断方法 |
| `urine-blood-strip` | 尿潜血（试纸） | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-ublood、nlm-results、cn-reference-intervals-2024 | 潜血需明确尿/试纸方法 |
| `urine-sg` | 尿比重 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-urine-sg、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `hemoglobin` | 血红蛋白 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-hgb、nlm-results、cn-reference-intervals-2024 | 不得以HbA1c匹配 |
| `wbc` | 白细胞计数 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-wbc、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `platelets` | 血小板计数 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-plt、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `rbc` | 红细胞计数 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-rbc、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `hematocrit` | 红细胞比容 | C：报告/趋势原字段精确名称候选，需用户确认 | nlm-hct、nlm-results、cn-reference-intervals-2024 | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `sleep-duration` | 睡眠时长 | P：SleepPage 手工起止时段仅为span；通用主题，不作TST | nhlbi-diary、aasm-tracker、cn-sleep-literacy | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `sleep-stages` | 睡眠分期（设备估计） | U：暂无经核实设备分期接线；只可通用主题 | aasm-tracker | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `activity-minutes` | 身体活动时长 | P：ActivityPage 已知运动类型；通用活动时长，不转换实际记录 | who-activity、cn-physical-activity | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `steps` | 步数 | P：H9 daily_steps 批语义、运动记录steps非同粒度；通用主题 | who-activity | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `pulse` | 脉搏 | M：Desk Entry.kind / Android ManualMeasurements Metric | aha-pulse | 不是临床ECG，设备心率只用明确类型教育 |
| `weight` | 体重 | M：Desk Entry.kind / Android MemberGate weight | nhs-weight | 仅知识主题，不推断单位、样本、方法或临床意义 |
| `temp` | 体温 | M：Desk Entry.kind / Android ManualMeasurements Metric | nlm-temperature | 体温不是环境温度 |
| `glucose` | 日常血糖读数 | M：Desk Entry.kind / Android ManualMeasurements Metric | niddk-glucose | 仅知识主题，不推断单位、样本、方法或临床意义 |

## 3. 映射与匿名调用拟议合同

- 保留 ID 原样（小写ASCII kebab-case）；不做猜测的LOINC/UCUM、单位换算、自动临床判读。v1 ID 只是知识主题；同一 ID跨两端一致。新主题待审核后另发稳定ID，不挪用旧ID，不以HK4草稿slug/标题冒充。ID 删除/替换或撤回时返回 unavailable，不自动改为近义词。
- 业务适配层显式枚举 whitelist；报告仅从确认完成且未作废行在当前页面**本地**对照公开词表，精确NFC/trim/lowercase，无明确样本/方法或缩写歧义则 fallback 到空搜索，用户可手动选主题；不能把任意报告文字、OCR内容或行值直接用作 query。允许公开词表搜索；未知/多义/缺词返回“未找到对应知识，可浏览全部”。日常 glucose 无论fasting/after均不自动映射 fasting-glucose。
- `KnowledgeRequest` 仅允许 `{op:"info"}` / `{op:"search",query,category?,limit<=100,offset}` / `{op:"detail",id}`，query仅用户主动输入（<=96字符，只留内存）或静态公开术语；业务按钮仅传固定已验证ID。语言主题是本地视图偏好，不需要健康上下文。拒绝额外字段和未知op；成员ID/token/病历ID/数值/单位/时间/医生/报告原文/range/flag/private/来源凭据/健康历史不得进入请求、日志、分析、缓存键、URL、外部调用或知识包。无搜索历史、遥测、同步、自动出站、健康负载。锁定/撤权/切成员/后台/locale变化时关闭或清空业务回跳和查询上下文；若匿名浏览在锁屏允许必须不读取任何成员状态。返回路径仅原页面闭包临时持有，生命周期/授权generation不符时回公共入口。
- 运动：从 walk/run/cycle/swim/strength 只有确定枚举时可给“活动时长/运动知识”（activity-minutes）通用入口；other、未知FIT类型、不确定器械记录只返回浏览全部，不猜运动类别。不得把运动分段、心率、功率、厂商热量或睡眠设备估计当临床实测；steps来自已定义日粒度时才给通用步数知识，不把训练steps直接当日步数。sleep span可选择说明睡眠总时长与在床时间区别，不展示用户值或把设备分期写为诊断。

## 4. 双端候选 UI / 包状态设计

- HK2 Desktop 复用独立Reader，设置/菜单“健康知识库”公共入口、报告趋势确认行“查看相关知识”、日常详情及明确运动类型“了解指标/运动知识”另行候选；保留旧“说明与比对”V1 路径和 range/flag 原值（包括未提供/未记录），新知识按钮不携带值或改变旧比较。宽屏分类-列表-详情三栏，窄屏逐层/返回原位；键盘焦点原按钮，仅有效generation恢复；报告编辑/未保存不插入。沿用酒红/白、深石墨主题与现有 i18n。
- HK3 Android 复用独立Reader/Catalog，与普通业务入口隔离；独立实现非导出本地导航，不改变 MemberGate/SQLCipher/权限。主页/设置公共入口、普通已确认测量详情仅固定ID；report sample和普通域未落地不提前接线。紧凑屏单栏，展开/折叠分屏列表+详情；200%字体、系统返回、IME、夜间/中英完整；禁止恢复保存含个人信息的导航state。本地无网络权限的 HK3 候选不能当作已公开发布。
- 共同状态：OFF（feature默认关闭且无入口）→检查已批准包→loading→ready/search empty/detail；版本不兼容/撤回/签核不足/校验失败→不可用（清空旧结果/缓存，关闭返回业务的临时上下文，可回公共默认页）。明确加载/错误/空结果/未批准；不能显示draft或把待审核变为可读。来源展示依父文：标题/机构、真实版本与明确日期或未知、只读原文链接；没有自动网络。
- 依现有HK1统一公开知识结构形成**单一权威包契约**：family/schema/minimum-reader/sequence/version/digest、entries(id/domain/双语/lookup)、sources 与 entry_sources、approved sections、审阅/rights/release gate；冻结包验证与撤回清空先于展示。两端各读取独立本地只读资产，不另建知识编辑库、不复制成员库、不将知识包注入健康DB、无健康数据同步。现有HK1 schema2 的pending/synthetic预览仍隔离；现在批准正文0，因此生产新Reader实质关闭。HK5 的合成验收不是批准输入，不启用更新、下载、安装、替换或网络。未来真实审核/撤回/兼容/产物签署单独授权。

## 5. 分阶段实现及验收（未运行）

- A0 当前静态名单和明确边界：从冻结真实catalog检查33 unique ID、34 sources、全部source引用存在、按现有fold规则173 unique名/别名，跨ID冲突0；10/10桌面文件blob同主线。这些以本轮 GitHub 读取后本地JS计算/比较验证，非平台测试；文字歧义仍存在（UA/ACR/temperature等）。
- A1 另起候选 feature（默认OFF）及仅合成/已批准资源入口协议测试：33 ID覆盖/拒绝未知、歧义、同形名、删除、无包、恶意额外字段、错版本、撤回/rollback、超长及异常分页；固定ID/两端结果一致，不把任何个人文字写入请求、缓存或日志；用注入合成值扫描敏感字段和网络次数0。检查无新持久表/无成员库变化；默认构建路由、IPC、权限注册0。仅测试资源，不接v1历史健康数据、不接草稿。
- A2 Windows候选：设置/业务按钮→匿名Reader→关闭原位置；报告和趋势range/flag/原件返回不变、旧显式比较不变；锁/切成员/退出/报告撤销/pending时回退不泄露，双语言浅深主题与键盘焦点，窄/宽屏。真实 Windows WebView2，快照前后健康库/成员隔离、网络0；无适配时 fallback，不开放主线。
- A3 Android候选：真实 Android16 API36，4K/16K，单屏/折叠/分屏/200%字体/IME，普通MemberGate+锁/切成员/后台与Reader生命周期；所有入口匿名，HK3 asset只读/损坏验证，独立程序和数据库不交叉，验证新默认构建不可达与无新增危险权限。报告/扩展域需实际生产源码和原生验收先落地再接。
- A4 双端公开包版本/撤回、更新不触发、无记录传输、来源显示一致，正式审核权利/医学/编辑/双语齐备且有用户新的发布授权才允许开启生产候选，不据本设计进行。无证据不标通过。

## 6. A0补充：V1原生服务端契约与HK6拟议接口的区别

追加静态读回，主线与冻结父树以下4文件 blob 均一致（4/4）：

| 原生文件和证据 | 真实行为 | HK6新增条件（未实现） |
|---|---|---|
| `p1/core/src/main.rs` 6618a018daeed364e5ace82601828db67105b5ea L2105–2117 | 注册全局 ReferenceState，Updater根目录 medical-reference-updates；V1 info/search/detail 与 update_status/check/install/rollback 同时注册、未受HK6 feature控制；非会员DB调用。 | HK6默认关闭只指新入口/新适配器，不能声称原有V1 IPC默认注册为0，也不能删除原有V1命令；新接口不注册任何更新方法。 |
| `p1/core/src/medical_reference_commands.rs` a6f06bd8041cf3ea5d2eff0ea5870c9070097020 L118–159 | info无业务参数；search(query:String,category:Option<String>,limit:Option<usize>,offset:Option<usize>)，默认24条/offset0；detail(id:String)。三者返回CommandResult<Value>，不接受显式member/token。 | 结构上无成员字段不等于证明拒绝未知字段/匿名输入来源/无日志。新适配器严格对象白名单与额外字段拒绝、限制query只来自用户主动检索或公开术语、业务点击只送固定ID。旧 IPC 不改。 |
| `p1/core/src/medical_reference/mod.rs` 373bf4c8cbc27342a6fc97c52035256d3a99f234 L374–460 | V1 info返回schemaVersion=1/version/categories/indicatorCount/sourceCount；search UTF-8字节<=512、禁止控制字符、非空category须key、offset<=4096、limit 1–100，返回items+total；item去除sections/rules/sourceIds。detail按key(id)精确查，非法input.invalid，不存在REFERENCE_NOT_FOUND；返回旧payload（含sections/rules/sourceIds）及sources。 | 新query实行双端约定96字符并<=512 UTF-8字节、拒绝控制字符；明确limit/offset边界。新detail仅批准章节/来源显示投影，不继承V1 rules/旧正文就等同签核。未知或撤回ID不可用，不近义词回退。原返回体schema1不是 HK1 schema2 包或拟议read approval协议。 |
| 同上 L192–269 | V1 搜索为发现：全半角/连字符/小写/空白规整、紧缩词、前缀/子串及受限多词排名；稳定ID分页。 | 搜索可复用发现语义但不能用于业务记录身份映射；后者仅精确词候选或固定枚举，用户确认；上述173词键静态去重并不是原生搜索无歧义证明。 |
| `medical_reference_commands.rs` L70–97；L30–67 | 普通read前后检查 active_version/revoked、打开并校验同版本快照；有变化或STALE最多重试3次，撤回即拒绝。独立analysis_generation用于P4分析，更新操作奇偶generation/单调+2，invalidate分析状态；analysis stamp用try_lock和generation检查。普通read没有取该generation，不能声称普通查询已解决同版本ABA或返回UI generation。 | 新知识包快照generation需独立契约；每次查询/详情捕获版本+单调代数，交付前重新核对，拒绝撤回/版本变化/ABA/跨会话迟到；UI view generation与包generation分开，不能以P4分析generation替代业务匿名入口生命周期。此处是新候选验收项，不断言旧V1存在可重现漏洞；不修改旧reader。 |
| `p1/core/src/medical_reference_update.rs` 2054bfa90019b9db203aea5db44a978f662713df L1,191–216,225–283,343–354,385–397,514–544；commands L161–219 | 原生V1 status/pristine判定和 active_path选择内置或已安装资源，pristine不创建文件/联网；update状态目录有独立state.sqlite，维护active/revoked/rollback。manifest/签名校验既有路径；check/install需要明确consent，rollback本地带expected版本。 | 仅复用只读公开知识结构/安全经验，不启用或调用V1 check/install/rollback来更新HK6；HK5合成结果不是原生update consent/发布审批，V1 state.sqlite也不是新知识或健康数据DB。不能声称已安装包或签名校验自动满足医学/权利审核；新包状态/撤回必须独立门禁。 |

旧reader `p1/web/src/MedicalReference.vue` L59/73/115 的调用结构与原生签名一致；旧Web输入maxlength=96只是界面约束，不把它写成原生限制。以上均为源码静态复核，未执行任何原生/CI/更新/网络/设备测试。
