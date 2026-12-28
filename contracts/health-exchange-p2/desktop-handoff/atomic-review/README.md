# 桌面 typed review：最小合成组事务承接

父候选 `882d548e14ddd4b3031a0cf38870a38db00dc416`（上一批只读对账、真实冻结 R0 reader 与 projection tests 为 17/17）；实际审查桌面主线 `f0fdf662cdf2a6f7d884f5fd4af4bf9efdcb3b88`。本批不重复前17项、不新增正式 typed wire 版本。只新增本目录，**不改生产 Vault/Accounts/R3/R0、原六类型合同、IPC、业务库、生产网络或发送**。

## 可复用什么，不能直接复用什么

|实际代码与位置|审查结论|
|---|---|
|`accounts_ingest.rs` 95–151,154–193,240–301|R2 原文件解析、短期内存票据、显式选目标 member+revision、账号 IMMEDIATE 查询 active epoch、成员 profile lease、只读准备及规范 digest 有益；原 Group 携带 R0 payload 与三类旧 projection，不能把 typed 原始事实拼进去。R2 的 submitter_verified=false 必须保留，文件 alias/channel 不是实际主体授权。|
|`accounts_ingest.rs` 312–349|R2 的 `reserve` **先提交账号目标绑定**，再开成员库并调用 ledger commit。两库不能宣称同事务。应用中断可能留下永久目标意图、无事实/receipt；只允许原目标重新明确确认和重试，不得静默改配。源路由 key 在同 package 内同时包含 slot/source 两种独立约束，不以 alias 作身份。|
|`accounts_device_ingest.rs` 8–51,102–144,229–259|R3 不能像 R2 文件导入那样另选成员；已打开 Vault 的 native owner/active member/epoch/profile + credential/current binding grant 是权威，账号 IMMEDIATE 保持至成员提交，前后 guard recheck。复用这些原则，不允许新 adapter 自报账号、成员、设备证明。|
|`r3_delivery.rs` 152–248,405–499,501–550|R3 既有 R0 读入后才形成 native pending；精确 ticket 单次消费，确认期间再核验 grant、scope、窗口，最后实际成员事务提交才返回 committed。新 typed review 必须独立于 R0 pending/serializer/ACK。|
|`ingest_ledger.rs` 20–25,141–229,481–615,632–685|现有 R2 receipt/fact/head + 兼容标记、严格既定 schema 检查和 digest/projection/位置复核均依赖 R0。不能直接扩旧表 (旧版应拒不认识的档案)。现 R3 receipt key 含代次，事实 key 仍是稳定绑定分区；单次授权已消耗由稳定 partition 任意 receipt 判断，**不能续 generation 解锁一次授权**。未来 typed 表也要求事实、组关联、head/schema标记、回执和单次消费同成员事务。|
|`lib.rs` 750–771,834–850,855–875 与 `staging.rs` 19–138|Vault 普通 Entry 不含 typed 源版本和序列，`import_daily` 同批 CSV/XLSX Entry 不等同于新设备导入。现有 Writer 是本地加密备份/成员文件 stage、校验与原子发布；其 .copy/.member 恢复规则不是待审健康事实队列。可以复用 native guard/lease 和受控 stage 思想，不直接把新记录写到旧表/备份目录。|
|`family_backup.rs` 416–489|新账号、principal、新 member ID 映射是历史审计，不是授权迁移；完整恢复提交后保留已发布历史，仍不自动登录或下发授权。Typed 恢复也须区分原 provenance、当前主体与新的显式绑定，只能由活跃 native owner 确认。|

源证据（两输入提交这些路径的 Git blob 逐一核对 8/8 相同）：

- `p1/core/src/accounts_ingest.rs` · `015128e709362c28fca85530289849616c470604`
- `p1/core/src/staging.rs` · `33330ddd5f6046a02f4394a6634562b4e633e751`
- `p1/core/src/ingest_ledger.rs` · `7337fae992124bb523986a62471812381335027a`
- `p1/core/src/accounts_device_ingest.rs` · `99f654d98872ef1b3c80f6e2183fc8702c97377b`
- `p1/core/src/r3_delivery.rs` · `03d600e730a2180958ea2794adf79793c65f5ccb`
- `p1/core/src/family_backup.rs` · `110014e3f779b67de019f4049b3aa136974477a4`
- `p1/core/src/lib.rs` · `d8ac3b8dd06542d61a5595350cf2402e427cb7d6`
- `p1/core/src/accounts_device.rs` · `d7cfa3d57d2660e8e08ad4aa76b8f2db65d97be9`

## 最小候选：SQLite 真事务，但隔离、非生产

仅 Python 3 标准库 `sqlite3` 创建 **两个 :memory: 测试库**（账号、成员）及独立 fixture 表，真实执行 BEGIN IMMEDIATE/COMMIT/ROLLBACK、STRICT 表、外键、trigger ABORT 和事务内 PRAGMA 标志；没有 SQLCipher、持久业务文件、生产实现调用或真实健康数据。账号、操作员 principal、成员、binding、provider/instance/issuer、epoch/generation、source fact/client/revision 分开。输入 raw 字符串是经过既有 P2 typed 语义校验后的**假定可信的合成证据**，不是本模块实现的 decoder；真实样本时间、单位、BP测量组、CGM/运动序列仍须通过上游 P2 完整校验。本模块不创建新生产协议、测量值或生成数据来源，不提供 SDK/IPC、业务录入或读权限。

1. 本地已授权 holder 及完整不可变 group 验证，preview 只建内存票据。替换 preview 撤销旧票据；确认仅使用原冻结内容，不允许调用方替换内容或主体。绑定 gen、epoch、成员或 principal 失效全部拒绝；关闭状态不能自动复活。
2. R3 形状的账号事务持有当前 grant 及本地 guard 检查，成员事务检查老 receipt/完整链接、版本可比性，整批计算后写新的 receipt/事实或 unchanged 链接/计数标志，逐步 fault 注入，最后再核验授权才能提交。任何故障发生在实际 commit 前必须回滚所有新写入；commit 后 guard 失效只报 UNKNOWN，不伪造否认或发送 ACK，后续由合法本地 holder 对账。
3. 一次授权稳定 partition 消费从已提交 receipt 推导；与 generation 区分。续绑新 generation 不重复同 provider/instance/issuer 下相同原事实，不恢复旧票据。原 literal/raw 不被转换。相同 scoped batch 内容只给本地 Seen；历史不一致不是已交付。真实接收时原生 ledger 的深度链、恢复完整性、存储故障仍须独立验收。
4. R2 目标 reservation 另在账号事务中提交，成员故障后保留匹配原目标的意图，不是 receipt，另一个 member 无法因 slot/source 换名重定向。这里仅验证两库持久边界，未运行真实 R2 导入。
5. 恢复测试利用 SQLite 内存 backup 保留历史，创建新账号/成员/principal、空授权库及空票据。旧身份不可复用；新的原生 grant 需明确建立（此处仅测试 harness），新 binding 不与历史来源自动合并。合成状态名称 LOCAL_TEST_COMMIT/SEEN/REVIEW/DENIED/UNKNOWN 仅测试本地枚举，没有可发出的生产 ACK。production_send 恒 false，无发送函数。

## 实证（2026-12-28）

执行：
```bash
bash contracts/health-exchange-p2/desktop-handoff/atomic-review/check.sh
```
Dot Linux Python3.12.16 / SQLite3.55.0。无网络依赖、未接任何已存在数据库。
- 先 12 项合成 gate 全通过；新增 principal 与恢复身份门禁前第二轮 RED 11/13（2个明确断言失败），修后 **13/13 unittest**。包括四个 precommit fault 子向量、真实 SQLite 第二事实 trigger ABORT、旧 receipt digest 破坏、一次授权回滚/跨代、非一次授权的同源修订、成员和 principal 隔离、撤权和 commit 前后 guard 失效、历史恢复、目标保留。
- 独立 mutation 临时副本故意把成员 commit 前移至最后 guard 之前，`test_real_revocation_and_guard_loss_before_commit_rollback` 实际失败（成员状态 (1,2,1) 而应为 (0,0,0)）。mutation 未进入候选提交。
- 第二RED SHA256 `bb13f9342967525f03094dad36ed8f1de7cfde320942fc4b90c2ebacfaa50103`；真实原子性 mutation SHA256 `e496cf761d08f84a123c4499d1d2f84d1a031b5a4cb4ecee0774633e185c574f`。

**未验边界：** 实际 native Accounts/Vault 授权、跨进程或并发真实锁、磁盘断电、SQLCipher/迁移、真实 backup/restore、Android/Windows 双端、真实 IPC/网络、端上来源和 typed 时间/指标模型。本批不会把合成 SQLite 的检查计入真实设备验收。正式下一步需新 typed schema 版本与真实 native 事务切片，独立旧版拒写/回归，并为恢复、撤权、失败对账、版本协商再做独立负控。生产发送仍保持关闭。


最终 `check.sh` 完整日志 SHA256：`bd0b6eb1f29385f9e2d73c97beae2dd64364b57f3eaf75907c1a6da77f5d2c65`；SQLite 实测 13/13，未重跑父候选 17 项（原文件不改）。
