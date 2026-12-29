# H9-A F1 首切片 · Android 体重源行只读证据准备（2026-12-29）

基线：产品 main f50aacf25121cc007ac95fa923b6a50aa2444809；上位总纲 V2.1 e5eac8c071facbe85e1a98a7d0f0c65a64e65a7e；原 H9-A D3 ec10badc3c3365364ad4903b13ca97304094f5a9；typed registry 669a756db0f679f91ca168243878f9f5fd1ba537。本批不再创建 D4 或通用 codec、生产接口，也未修改 Android 源码或既有分母。

## 独立可重复证据

先锁 12 个实际 Git blob（source-lock.tsv，其中 P1-K 取其冻结候选；其余 main）。以真实 Room v6 导出的 entity createSql 及 indices 在全新 :memory: SQLite 创建 member、weight_record、weight_revision、weight_draft、weight_outbox 五表，运行真实 Java DAO 的 7 个原 SELECT 字面量：record、revision、operation、history、blocked、Members.read、Members.count。临时合成 fixture 无真实用户内容、无手机/Windows/SQLCipher/Keystore，未执行 Room 生成代码。新增候选仅限准备上的三条读取/校验：原成员元信息、同记录编辑草稿 EXISTS、同记录旧发送历史 EXISTS。其中成员 SELECT 原句来自 DAO，余两条 EXISTS 是测试候选，不是产品代码。所有读取使用 query_only=ON、BEGIN/ROLLBACK、整库序列化前后相等检测，不发送/冻结/重排/补写。

实际 24/24 unittest，SQLite 3.55.0，见 evidence.txt；执行未开启网络、私密域或真实授权。不计作 V01–V05 native 通过，也不计作此前 D1–D3 或任何 M8/OD1 生产用例通过。结果只使用 ROW_SHAPE_ONLY、NO_CANDIDATE、REVIEW_*；**ROW_SHAPE_ONLY 不等于字段合法、来源可信、可发送、已入账或原始字节摘要成立**。包括零值变体的用例证明即便可读原始数据也仍不是准入，实际 P1/P2 语义交集、Java 精度和同端授权仍需独立实测。

## 代码证据与落地约束

1. WeightTables.Revision 原生字段 operationId/digest/sourceInstance/savedAt 均存在，WeightRepository.history().toDomain() 返回 WeightVersion 丢失 operationId/digest/sourceInstance/schemaVersion，不能用旧 DTO 重建原事实。实际原 DAO history 等返回完整行；源行只读首切片标准：同一 member、space、record/currentRevision、单条 ADD无父，operation() 原行一致，精确保留原数字字面量、scale、原时间及原生摘要。数据库草稿不是事实，当前 note 非空不纳入首批。fixture digest 仅是构造占位符，不重算旧摘要。
2. 旧 WeightRepository.digest() 原本是对命令、draft id/editVersion、原字段等计算而成；实际 revisionId/savedAt/operationId 并非全部在 digest 输入中。历史草稿删除后不可重算和冒充 OD1 RawDigest、FactRevisionDigest、原作者证明。
3. OutboxTables.blocked(record,revision) 对同 revision 非 CANCELLED 或仍有 body 的记录为真。真实旧查询可以对取消项返回 false；并不授权新协议新发送。OpenMember.originalTransfers(scope=null) 旧路径只返回未决，终态 scope 特例另有条件；缺少当前结果不能推出“未曾发送”。首批保守排除任意同记录旧 outbox 行（包括取消），把可解除判定留给真实历史审阅；不取 body，不读取其他记录、也不提交旧状态。记录 pending=true/false 都不能作为登记旧批或确认的证据。
4. MemberGate.scoped 在调度前、worker 前、UI 回传进行前台和 authority 校验；原 OpenMember.readWeight 只调用 weights.read()，本批没有绕开它或另建 native DAO/IPC。未来单一宿主 owner 要在合法当前本人 Slot.A、已批准全部字段、现成员对象、task/epoch/lease 有证的条件下设计同一短读事务，先后校验权限和目标活性，迟到结果不可显示。不在当前草案为 wire 伪造 source namespace；未知恢复 lineage 留待审。

## 后续硬门

- 原生 Gate/当前本人/独立同一份 SQLCipher 成员库，授权范围和撤销对照，合法一致读事务及实际原字段证明；真实 Android API36 4KB/16KB 测试尚未执行。
- 真正 Java 原始日期/墙钟分钟/zone+offset DST、原值单位/scale、域上限、原认领证明、非空归档/旧件拒写及恢复 lineage；不能把 Python fixture 结果当作这类证明。
- 旧 outbox 历史已知/未知/已取消的核账与原作用域凭据，H9-B/C 仍未接线。真实来源权限不等于发送/接收/确认授权；正式协议 schema、映射、版本、许可另行门禁。无 default/on、生产 IPC/schema、ACK/真实网络、main 合并或 CI。

## 复验

将 source-lock.tsv 的每个原 commit/path 安放到 SNAPSHOT/commit/path（无生产数据库文件、无真实数据）。脚本在执行前比对 Git blob，不匹配即中止；仅对内存 fixture 运行。

    python3 read_proof.py --snapshot SNAPSHOT

只提交本目录准备材料。该证据不是另一个同步实现。
