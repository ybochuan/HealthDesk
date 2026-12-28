# M6 F0 第二批 · C2 口腔字段/护理草稿与两端纯投影候选

2026-12-29｜以独立 F0 兼容性合同 `4b06f9c0326f430f4538bd5d772259464d58dffd` 为父。只新增本目录，**不接宿主、不新建账本、无数据库/柜查询/网络/通知/设备/IPC/生产发送/OD1 第二协议**。遵循统一总纲 dbf92bee、普通七域 234b591；M567 PR20 b34e仅冻结 Gradle 依赖，当前 C2 Android 原生业务未实现。

## 已核真实源码与差异

- `source-lock.tsv` 11 个精确冻结 blob。桌面 `3a028883...`；`oral.rs` 7a30f97 的 3–115、125–208 行不改内容，实际 Rust 编译并执行 Row::valid、Ledger::push、Ledger::days；lib.rs 的 Result 和 is_id、全 error_codes.rs 原样，临时 wrapper 只构造合成参数。未调用 Vault、Accounts、SQLCipher、柜、外链 resolver。TS `oral.ts` fb25475 全原文通过 Node 原生 type stripping 运行 project、stats、arches 和分类集合。
- 4护理 brush/floss/rinse/otherCare，2用品 open/replace，6临床 profile/symptom/cleaning/checkup/treatment/review；FDI 32 恒牙 + 20 乳牙，严格升序、唯一、≤52，不悄悄排序去重；profile 至少一有效牙；用品必须非空产品；临床必须非空 detail，产品和 lot 必为空。
- 仅护理 seconds 可 `null` 或 0..86400 的整秒。0 是已知值，null 是无时长证据；统计只计 brush 的时长数/和（floss 计次数、rinse及其它不混入），无记录天保留空值而非伪造 0。字段保存原产品/详情/备注、牙位、墙钟分钟，限制以 Unicode codepoint 和控制字符计算。未作废有效记录进日历，void隐藏、restore恢复原有效 head，历史保留。投影核查按稳定 ID 对账，不声称手机 UI 排序与桌面一致。
- **新的 P0 时间差异**：真实 Rust chrono 的格式回写 + 非0000限制接受合成 `-0001-12-26`。共同四位正年份 ASCII 规范下 Kotlin 独立候选明确拒绝，不自动修正、补造时区、UTC或承认为有效。未来 native 需判定合法授权范围及明确原值隔离政策，不可把不可核范围当作可留待审内容。其余76个字段向量共同预期。原桌面不改。
- 当前 `OralPage.vue` 635b098 的 seconds 是数字输入，`window.setInterval(refreshLots,5000)` 是柜标签刷新，**未发现真正护理计时器**。新增 Kotlin 仅纯单调计时草稿：开始、停止、0秒、86400秒、回拨、超限、撤权旧epoch/成员、显式 prepare 验证；停止不生成任何历史、事实/日历/统计、receipt 或业务写入；prepare 仍只是候选 row，未来必须使用真实保存操作才能形成事实。
- 权威路径：Accounts::oral_records → capture_member → oral::access → revalidate_member；access 从当前账户柜 active_link_choices、当前成员 encounter_labels 和 follow::list 检查外链；真实 follow 检查的是计划在列表有历史，不等于活动。lot 归账户共享柜，不转库存/标签；既有恢复历史 account/member 与当前身份并非自动同义，lot projection 另核原身份；外链 ID 格式合法不是授权。首批候选 gate 对所有非空 lot/visit/plan 输出 NATIVE_LINK_REQUIRED 且无业务行，未正常获证的外链不读写、不删字段后冒充完整同步。纯 fixture scope 只对照 account/member/epoch/active，不是实际 MemberGate/AccessBarrier。错主体/旧 lease/锁定整投影返回空权威结果（null，不返回部分正文或计数）；真实恢复/跨实例映射需独立审阅，不以 fixture 的 subject 字符串排除已授权历史。
- 已有桌面 OralChange.expected 是本地 per-record，而共享 member_records.operation 全域唯一；本纯投影只检查给定历史的 sourceRevisionBefore/动作顺序，不能成为 target CAS 或写入理由。事件 id/op 由 fixture 生成，不是生产 ID。真重放在 access 对相同 account/member/op/原内容做核对，Ledger::push 自身拒绝重复 operation；本轮实际测试后者，不宣称 native 交易幂等或跨域原子回执。不得另起 persistent 口腔账本，后续复用 CareStore/MemberGate 的已批准宿主、D路线的 OD1、实际目标版本映射及审阅。
 
## 本轮实证（新分母，不累加 B1/C1、前F0、R0 或其它域）

| 测试入口 | 等价证据/真实结果 |
|---|---|
| 真 Rust 1.101.0 源切片 Cargo offline locked | 77 字段 +15 native calendar阶段 +13 历史/版本/重复操作/非法结构负例 = **105/105**。native stdout SHA256 `e78f27ec045d49f2295bbc43191b971e093a3be4d6063220776447e2df3f3759`。负年份为刻意记录的 native 接受与共同规范拒绝差异。 |
| 真 TypeScript `oral.ts` Node24.24.0 | **20/20**：15 历史 head 与 stats 合成阶段、2 FDI牙弓、3 类型组；不代替 Rust 验证。 |
| Kotlin 2.0.21 | 固定拒绝 stub 首次完整目标 RED exit1；143断言71失败（`1c4a97ee4944985512604133bc738800a5a40dcccade0e08443fba68a2fbe3bb`），更换纯实现后 **143/143**, exit0。77字段、15历史投影、24作用域/外链/续授权与不可变行、7损坏源历史、20纯计时/草稿（详见 Test.kt；各项以实际总数为准）。 |
| 共享投影 | 15阶段原值、当前版本/voided、次数/时长/日空值与真实 TS byte-for-byte 一致，两个输出 SHA256 `adcb27e4973f449413254fc613a60859f0b53c442da12a9825e649768f62f2a6`。 |

`check.sh <desktop-root> <android-root> [parent-F0-test-directory]`；M6_RUST_BIN、M6_RUST_VENDOR、M6_KOTLIN_DEPS 预置父F0同一审核通过版本工具链/依赖。不发生依赖下载，另核父F0四个精确manifest blob，检查父的47 crate闭包/39 Cargo.lock锁定项、10 Kotlin/JUnit锁定jar（本轮8编译器闭包用）、实际11源blob，独立临时构建与固定 RED/GREEN/TS/native 输出校验比对。本轮为源切片和纯候选的实证，父F0/B1/C1 原文件和旧成绩保留未重复计数。

## 后续必须门禁：正式 M567 合主线后才接宿主

1. 手机 CareStore/真实 MemberGate 同成员事务中本机 C2 创建/修订/作废/恢复和日历；无跨域第二账本，遇未知字段/关系和无法核授权范围的原始内容明确拒绝。Native source/目标成员独立映射、本地ID/版本/源操作保持。
2. 同账户错成员/不同账户A/B/A、锁屏中断、撤权先于提交不能保存；真实 OS/SQLCipher、前台 UI/折叠/时间回拨。计时开始停止不保存；只有独立明确保存并原生成功才进入历史与分析。重新登录不得恢复旧草稿/权限。 
3. C2a 首轮无外链；C2b 关联需要真实当前授权及正确闭包，核对 lot 生命周期/跨恢复不泄漏柜、visit/plan 源ID与版本映射。已合法历史仍可追溯，不物理删除；不能以同名/字符串格式冒充合法关系。
4. 真实 M8 非空保全、旧版拒写、原生交易/源与目标原子映射和回执、M4/M7 真实方向范围后另验同步，D路线 OD1 不在本候选增加。迭代新事实保持墙钟原值、无自动 UTC、时长 unknown 与零严格区分。

状态：**纯合同/实际桌面源行为对照通过，C2 本机功能尚未实施，真实同步未启动。** 不改变原P5阶段/T验收分母，不等于真实设备、权限、跨端入账或发件完成。
