# M6 F0 第三批 · C3 餐次与 C4 饮水事实分离纯合同

2026-12-29｜独立父 `f90315f0f67c82a8ac425bc1dc3097300a9be8a0`（C2，旧数原样保留）；基础 `4b06f9c`；总纲 dbf92bee、普通七域 234b591。**仅新增 docs/quality 合成证据，不建设饮水/餐次第二账本，不注册OD1或生产入口，不访问原生、UI、药柜/设备/真实资料/网络。** 桌面真实源码基线 3a028883，Android b34e 仅锁依赖；手机 C3/C4 本机业务仍未实施。

## 依据实际代码确定的语义

- `source-lock.tsv` 锁定13 个源码/依赖/父C2合成类型 blob。真实 Rust `meals.rs` 0506b70 原始 3–248 行（Row、MealBook pure push/active_link结构），原 meal_calendar 253–267 的查询表达式（不是运行 Vault/guard）；真实 `lifestyle.rs` b67b469 原始3–254 行（LifeBook push/Reading）；真实 `oral.rs` OralDay及 lib.rs/完整error_codes依赖。所有切片原文编译，wrapper只构造合成参数。实际 TS `meals.ts` 686b47b 与 `lifestyle.ts` a96341a 完整原文运行；MealPage.vue 7682769 和 member_records.rs 静态核对。
- 六种餐次 breakfast/lunch/dinner/snack/drink/other；每项1..40 foods，Food 原名/饮品标记/原 decimal 文本/原单位，单位不猜。amount=null 必须 unit=""；已知量含 0/“0.00”须非空单位，≤12整数位及≤6小数位，不默截、标准化或科学计数，禁负数。原值“00125.125000”不改；UI表单会 trim 录入、parseTags 去重，但源合同不把既存合法原始空白或标签改写。模板名与餐次Timing互斥；source/note/标签按长度与控制字符约束；不推算营养、热量、饮水。
- **模板是版本化配方/草稿拷贝，不是实时引用。** TS useTemplate 复制 foods/tags、生成新 meal timing 和 `origin{id, revision=history.length}`，不提交。真实 MealBook::push 在 CREATE 检查当前活动模板、准确本地源修订、模板类型；允许复制后显式修改份量等内容，原快照不是强制逐字段等于模板。EDIT 不改原origin/模板与餐次类型，VOID/RESTORE不删历史。更新、作废或恢复模板不重写既有餐次；恢复餐次保留原origin，不冒充从最新模板重新采集。模板恢复后新复制须用新的活动模板版本。重复 warning 是提示而非自动删记录。候选历史 fold 只检查源本地 per-record 版本与原链接，不将它当target CAS，实际 operation 全域唯一及重放由member_records+Vault处理，尚未验证真实事务。
- **owner day 显式独立**：当前 native 与 UI允许跨午夜后从实际start那天切换到指定owner day，甚至另一个合法历史自然日。start/end 和 day 分别原样保留、无时区/UTC推测，日历用day及原start时分，统计只归一个day，不跨午夜拆为两餐。未来同步须另核先后原时刻及完整授权范围（owner day 不能替代访问窗口判断）。
- **实测差异**：真实 TS validRow 是 UI 预检，接受负年份、非闰日、重复标签及坏 origin ID 的合成输入；真实 Rust timestamp 明确16字符+规范正年，拒绝这两个日期和重复tag。Rust Row::validate 本身不检查 origin ID/正revision；实际 MealBook::push 拒badOriginId及0 revision（没有合法当前模板），因此手机候选更早拒非法origin，不误报是旧native已穷尽验证。不能只靠TS放行、不造日期、原版本或origin；待真实范围/原件许可另审。
- 真实 Vault::meal_records 读取当前成员库，验证当前有效 symptom、dose、oral 关系；当前 Android无C3跨域关系权威。不把合法外链字符串当身份证明，不从前端或历史版本自造引用。候选对所有非空外链返回NATIVE_LINK_REQUIRED，无业务行或部分投影；错账户/成员/捕获旧epoch或锁定整投影返回null，不泄露记录、摘要或计数。借用C2合成 Subject/Lease类型不是实际OS authority；真实恢复需显式成员映射，原历史可经新的有权会话使用，旧权不会因历史复活。Meal Event实际成员归属由原生分库，不从候选Subject字符串推权。
 
## C3 饮品 vs C4 饮水唯一权威

- `meals.ts::statistics.drinks` 数的是有效餐次中的 `Food.drink` 项数，不是毫升；不同餐次/来源相同内容也不是同一事实。实际 `meal_records` 只将 MealEvent 放入现有 member_records，不调用生活读数添加；本轮无数据库真实执行，不外推原生事务。合成最终4个drink项+四有效餐次，C4仍独立原始0.00、null、125.125000；Coffee的500 mL是另metric，不入水。
- `lifestyle.ts` 真实 preset water, units.water=mL；但真实 `LifeBook` Definition 是通用模板，ID=Define的operation，名称可改、kind/unit不可改、停用只隐藏默认日历而保留事实/修订；**目前没有内建全局保留water ID**。未来明确当前成员的已授权water模板ID（quantity、mL），不要按 “Water” 文本、食物种类或饮品单位自动识别/转换/生成第二份读数。其他同单位metric不并入。
- 候选 waterView 仅接收已独立提供的合成C4事实+明确 stable metricId fixture proof，根本无meal参数、无写/创建或回执API。未知量保留null，不是0；实际TS trend与候选十进制精确派生总和一致，原文本与unknown计数仍保留；无记录日null而非零，已知0.00总和0，停用模板默认投影无值而不删源。C4原始undo/批原子、全journal CAS 等仍由旧F0及未来真实宿主承接。
 
## 本轮实际测试（新计数，不累加 C2/旧F0/C4/B1/C1/R0）

| 入口 | 本轮 evidence |
|---|---|
| Rust 1.101.0 offline locked，真实 meals源切片 | **115/115**＝83字段、16版本/head/实际日历表达式阶段、15历史负例及1复制草稿可改份量正例。 |
| Rust 真实 LifeBook 水mL边界 | **13/13** 合成实际纯语义（4读数原值、2独立metric归属/数量、改名／改单位拒绝／作废／恢复／停用／停用新增拒绝／再启用），非完整 C4 原生测试。Native stdout SHA256 `0e7a5a5e4c29bb499fab7a8133c4f3d1ccedf3e487f775e41c4b95decd60a945`。 |
| Node24.24.0 实际 meals.ts + lifestyle.ts | **51/51**＝16 timeline、18 field预检（含已标实际差异）、7 模板/复制/重复提示/类型、2 water preset、5 C4实际投影、3水分离。原文输出 SHA256 `594b9200ca87b7354563559277581bfd6463c32ff92e3f8b26a9a2b02e8f4805`。 |
| Kotlin2.0.21 | 固定拒绝 RED exit1，150断言72失败（stderr SHA256 `b53a6ef2d01c0743dc11b850787b1554e3b2d9e09f66e629e14972ec5cab18dc`）；GREEN **150/150**，83字段、16历史投影、5饮水状态和46作用域/外链/原版本/草稿/独立C4、缺值及原始数据负控。 |
| TS/Kotlin共同投影 | **21阶段**（16餐次+5 C4）原值、head/修订、日历/计数及独立饮水投影 byte-for-byte相同 SHA256 `d4b1e007f7e1591b8131ed564fb2adc92b1d73625a921800a03e2fe098bf2005`。候选不承诺手机 UI 的排序或已实现。 |

运行 `bash check.sh <desktop-root> <android-root> [candidate-registry-root] [parent-F0-test-dir]`；已有 M6_RUST_BIN/M6_RUST_VENDOR/M6_KOTLIN_DEPS/M6_PAPA_TGZ。锁13源blob、父F0 4manifest、47 crate闭包/39 Cargo.lock、10 Kotlin jar及 papaparse5.7.2官方项目 lock integrity；仅临时目录编译、执行，固定 RED 和全GREEN输出字节对账。不重复历史分母，不改产品。
 
## 承接顺序与禁止开通的边界

1. PR20正式合主线后核新树，先C4模型/权限/原生非空备份及唯一water定义映射，再C3a既有无外链事实、模板复制/版本/日历/真实离线务。Android共用经审CareStore/MemberGate/原生仓储的职责，不加第二账本。
2. 真实成员A/B/A、不同账户、撤权、锁屏、回拨/中断、实际 SQLCipher/Room native同事务、原版本/operation与错模板/外链错误必须验；C3餐次内容与C4读数独立记录，若将来显式联动需用户批准与源关系闭包，不能自动增加饮水或修改旧记录。
3. C3b跨域关联及正式OD1方向，经D路线统一协议、真实M4/M7范围、M8非空T08/升级/旧版拒写、原子回执之后逐域开放；外部引用不得仅凭ID，模板源/目标ID映射分别核；不可验证范围不保留正文或以新source重试。保留旧R0/生产发送关闭。

**当前只完成纯合同及实际桌面源行为对照；C3/C4真实主线移动端功能、原生授权/事务、跨端同步、真机和UI均未实施/未验。**
