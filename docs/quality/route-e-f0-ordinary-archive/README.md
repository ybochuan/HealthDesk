# 路线 E · F0：普通档案覆盖、旧格式拒绝与恢复回执身份桥（2026-12-29）

**状态：F0 新增可执行合成 SQLite 契约；非 F1 产品实现、非真实 SQLCipher/档案迁移验收。** 总纲 dbf92bee6eb8e7eea8519c3637f696a08f2797d6 §4、§6 路线 E。既有 d94706f 20/20 纯模型与 T08 21/21 模型未重跑或重复计数。本目录新增 **21 条**独立源切片/SQLite合成测试，另单独验证1项故意坏 mutation。无产品 DDL/IPC/权限/真实账号/真实私密数据/正式档案/设备；不改旧 Full/HealthOnly/HDMB 原协议、原包或普通 export。真实 T08 与 M8 发行仍未通过。

## 1. 实际冻结源码/依赖

Windows main 3a028883af3fdcb542fd90e47a155d7b21e8b132 对比总纲 dbf92bee6... 树中同路径 **12/12 Git blob一致**。从已授权私有仓库逐文件导出到云端隔离根并真实计算 Git blob SHA1（blob size + NUL + bytes）、SHA256、字节数，frozen-sources.json 逐项列出，runner 从本地读取时严格重验完整文件而非仅测试片段。包含原 Cargo.lock（Git blob 91277cf601e0b3e3492157a310604b8ac5ce92fc，SHA256 98b75387a74939b202807043c811761dc473ff2483d21d58a17449ab7b61ac79）及 Cargo.toml、真实 error_codes；锁中 rusqlite=0.37.0。当前云端实际无 cargo/rustc，本轮选择父任务批准的 **Python标准库 SQLite**，未安装/修改 Rust 依赖锁、不编译 Rust，不冒称 SQLCipher/真实 native。

**实际采用的冻结源内容（按同一文件原行号）：**

| 文件及范围 | 本轮动态或静态证据 |
|---|---|
| p1/core/src/p4_weather_history/scope_v2.rs L9–39 | 动态：从实际 main_reserved、temp_reserved 提取两条多行 SQL **原样执行**；真实 SQLite main/temp schema，旧 legacy reserve prefix gate，大小写/表/view/index/temp trigger。Python映射两个查询结果到 reject bool，不执行 Rust Result/Storage。 |
| 同文件 L47–53、L72–114；lib.rs L397–402 | 动态：实际 HEADER_DDL 建旧 v2 测试表，实际 attached/temp 查询、schema objects 查询和旧header count SQL，Python翻译旧 layout_header 比对。旧 v2 只接受 exact DDL+仅一个header+无 temp/attached；非鉴密/实际旧EXE。新测试 header 使用同 reserved prefix，证明已读旧 SQL 能拒其存在，旧v2 exact layout 不匹配。该 header 名及 F0 DTO **不是已批准正式协议/DDL**。 |
| p4_weather_history/transfer.rs L11–16、27–36、58–95，lib.rs L329–352、489–615、855–875 | 静态：实际旧 RequestedScope 只 Full/HealthOnly，version2，common CopyIntent.validate 拒非Full fallback；actual profile_schema 调 legacy gate，copy_rebuilt_known_core L579–583 调 snapshot_any/install_store/copy_store_files，L602 验完整 store；Vault backup 明示 Full、普通不应复用。不是运行旧完整复制器。 |
| scope_v2/scope_copy.rs L188–269、scope_v2/restore.rs L35–90/L135–202、family_backup.rs L158–220/L394–489 | 静态：实际 scoped pack/confirm/restore 仍引用 common copier；HealthOnly 特指 W12 全域天气省略（真实代码注释清楚），并不排私密。旧 family 默认 Full 或经 scope_v2 pack/restore，保留旧语义/包；不改旧授权。 |
| ingest_ledger.rs L19–23、284–295、632–685；r3_delivery.rs L146–190；accounts_device_ingest.rs L64–109 | 动态：原 DDL receipt/fact/head 三表创建（仅测试内存库）、device_counts 的 receipt SELECT SQL 原样执行、来自 Rust 源的 namespace 格式字符串、historical_scope 哈希域和 ASCII 合成 ID tuple 规范 compact JSON→SHA256。真实SQLite UNIQUE/FK约束。静态：确认原 Rust actual device_counts 检查原 digest、verify_positions、完整源身份；holder 目前用 current account/member 计算历史 partition，absent 不证明未送达。**没有运行实际 Rust Payload、head/receipt chain、project/position/source 原生验证或 M4网络。** |

源锁为本轮输入证据，不临时使用“相似版本”；原 Cargo.lock 未实际编译使用，只核对冻结依赖身份。复跑脚本要求指定真实同字节冻结 source root，任何一个 source/hash/size 不符在执行 SQL 前终止。

## 2. F0 最小真实 SQLite 验证

### 2.1 保持旧 archive entry 不重解释

- 旧实际 Full / HealthOnly（后者仅 W12）走复制 private 的公共 copier，保持原包、字段、兼容路径。新 ordinary-only-f0 仅为独立合成 artifact 的字符串，旧 scope 名直接在新普通入口前拒绝，不通用 cast/fallback。
- 新测试 header member_archive_scope_ordinary_f0，实际运行主线的 lower(name) GLOB member_archive_scope_* / lower(tbl_name) 旧SQL，主/临时、大小写、view/index/trigger均能拒；中性旧无header表仅证明这一特定 gate 不拒（不意味着任意旧布局安全）。实际 v2 DDL：reference exact match，同一新 header 不符合，已篡改 DDL、无 header row、temp/attached 也拒。反向新普通 reader 只读专用 fixture 输出 exact 2表布局和 canonical manifest + 普通 rows hash，拒 legacy plain/v2 或 extra/篡改 schema/row。没有把旧 Full/HealthOnly 实际文件接入新 reader，更没有修改原包。

### 2.2 真 SQLite authorizer：不读取、也不探测排除域存在

- 自建纯合成内存 SQLite source fixture，仅普通允许表 ordinary_fact 和假排除域 excluded_fixture。演绎 absent/empty/present-a/present-b/locked-fixture/malformed-fixture/deletion-fixture 七类；其中 locked/malformed/deletion 是刻意普通域一致、排除形状/结构/字符串差异，**不是实际私密模块鉴权、磁盘损坏或清理过程测试**。
- 安装真实 sqlite3.set_authorizer：源只允许 SELECT 和 main.ordinary_fact 的 id/reading/ref_kind/ref_id；禁止所有其他 source table、sqlite_schema/sqlite_master/temp、PRAGMA/ATTACH/写入/存在性查询，不读排除内容，不查是否有私密目标。源已知 ordinary layout flag 是合成输入（真正 native scope/layout proof 仍为 F1），若 false 或旧scope/未知格式入口，零 query/零 read。源 normal SELECT 一条；读取列实际审计真实记录。正向 ordinary reference 只在已取 ordinary rows 做闭包校验，不启动新 query；未批准 reference kind 或 unknown type 直接统一“unsupported”，根本不查 target 是否存在；普通 closure 错也拒绝。
- 用新 in-memory SQLite artifact 重建正向2表、实际普通输出内存事务 commit 后读回逻辑、严格 ordinary header/count/digest；对七类 source 真实比较 **完整序列化 plaintext SQLite fixture bytes**、解析后的普通 manifest/rows、SQLite output schema、source SQL trace及读列轨迹全部一致，source denied 列表均空；产物无合成排除 sentinel/table名。注意这只是 SQLite 无密钥 fixture，不能代替真实 encrypted 普通包/不同盐、SQLCipher 读回、私密存在性/ABI/屏幕/附件验收。实际普通新库中所有表/索引/附件等仍须在 F1完整 allowlist。stage output 的 metadata scan 只验证自身普通新 artifact，绝不对源私密 metadata 做 sweep。
- 在仍用真实 authorizer 的条件下直接尝试 source SELECT name FROM sqlite_schema WHERE ... 和 excluded table COUNT，两者实际 SQLite 拒绝，记录 SQL deny；进一步对临时测试副本故意在普通复制前植入**吞掉异常**的排除表存在性探测，保持最后输出可能完全相同。原1项 noninterference test 实际失败：[(20, 'sqlite_master', 'name', 'main')] != []。证明测试不是仅靠末端过滤；不允许哪怕探测后吞错。这段 mutation 未进入候选。

### 2.3 原历史回执：generation 与 stable partition、恢复后 owner 不等于原 source

- 实际 source hash domain "HealthDesk historical device source v1"、JSON tuple [domain, account, member, binding]、SHA256 lower hex 仅针对 ASCII合成 ID 在 Python精确模拟；从真实 fact_ns 与 receipt_ns 提取 :R3:{}:{} 与 :R3:{}:{}:{} 格式。稳定原 partition 相同，same binding generation renew →事实 key不变、receipt key不同；恢复到新 account/member 即使原绑定字符串不变也得到不同 partition。
- 用源提取的原 r2_receipt/r2_fact/r2_head DDL 和原 SELECT 执行真实内存SQLite UNIQUE/FK：同 receipt logical ns/instance/bid 不因异digest获得第二行；同 partition续代 receipt ns 不同，与 generation 无关的事实ns+原identity+source version 相同则第二 fact INSERT 拒；复制保存原 receipt 后以新 current owner partition 的原 SELECT 实际查不到，旧 original locator 能查到。
- 仅**合成历史 proof**有明确 new owner/member + original owner/member/binding + manifest + local→origin record + generation/ns/instance/batch/digest，并以当前合成 holder 确认。只读用 original receipt SELECT + fixture payload hash + 一条原 fact position 证明时返回 historical-committed,current_ack=false,allow_send=false；wrong owner/member/manifest/local record/origin scope/generation/digest、失权、未验证 proof、缺 fact位置/改 receipt digest均 neutral unknown（没有 ACK/send）。真实 Rust的 head链、旧原始 Payload格式/派生 projection、positions/labels、多事实同组、receipt审计、local account/member权限、独占目标恢复的 native 证明仍需 F1；本测试原 DDL r2_head **仅建表未运行真实 head chain**。不伪造 actual R3 receipt inputs，不得以 import/test proof签发或复活旧授权。

## 3. 真实执行与证据（新21项，不叠加旧20/20）

云端 Linux Python **3.12.16 / SQLite 3.55.0**；无外网安装、无需 Cargo/JDK、无 Windows/AVD/phone。Stdlib测试；完整固定源对应 frozen-sources.json。

```sh
# 在本目录运行；若仓库内生产文件仍是冻结原字节可以省略 F0_SOURCE_ROOT。
# 若 Git checkout 自动CRLF/文件后续变化，使用独立git blob导出根，不修改用户原checkout。
export F0_SOURCE_ROOT=/path/to/exact-3a028883-source-root
cd docs/quality/route-e-f0-ordinary-archive
python -m unittest -v test_ordinary_f0.py
```

- RED：未实现 ordinary fixture/bridge stub 初始真实运行21项，11 FAIL + 2 ERROR（stub 缺输出结构，exit1，其余拒绝/旧SQL等8条过）；**真实旧SQL和静态 source assertions 已启用**。
- GREEN：完成最小 F0 model，21/21（exit0），明确5条 legacy/source/lock、10条 ordinary artifact/authorization/read trace、6条 historical receipt/partition。终次强化校正测试名（generation 属receipt key、digest非key）并加wrong original-binding/account子向量，仍21/21（exit0）。独立真实 SQLite负 mutation 1/1目标测试正确FAIL；未提交mutation。既有 d94706f 20项模型、本T08之前21内存迁移和旧原生 evidence不重复计入。
- SHA256：source_contract.py 4aa986126ffb935708adea892ce595e87b81758bedabb9b6ee0503a2be43cfe9；ordinary_f0.py 499026615945707b12981ad54f2aaed9757bba9c2191b394667ca7cac173f18c；test_ordinary_f0.py e61422728187d0f8935ff99d07fdc2f9e5fbc747b1c871e423ea94d22a74abac；frozen-sources.json 2cde8322a414595791aa685c3ede2d8af882dae4671f586e3096b035a2e357d5。初RED log 373f510a22358ea55e3d578b0b9a0fd1f588fbff3d09d63fd1f333c0d007b3c1；final GREEN log 0d27be3ec1c5ecbad593e7574bfd78abf402a02ab061a438e1ebe7063cafb9d2；mutation log b776aed22a6cef392aa14f81eff9ee00237b0fbec3898180d192ca02442578a8（耗时变化）。
- 仅本目录测试/文档。主线、schema、marker、old scope reader、完整档案、原业务/权限、CI均无改动。

## 4. 转 F1 必须满足（不由 F0 自动放行）

1. **真实 Windows positive ordinary copier**：稳定宿主、明确 schema/manifest/marker/IPC及候选审批后，分离 common copier 的 ordinary domain 与明确完整策略；不能让 ordinary 调 private_space::snapshot_any/install_store/copy_store_files 或以隐藏表有无决定 output。Native普通布局验证基于普通覆盖合同，未知普通布局拒，已登记排除域不因存在/损坏/锁定产生差分。跨域引用先型检查，统一拒且不查私密目标；真实本机 authorizer/field/span checks、独立 native guard。保留全量旧reader/Full/HealthOnly/天气合同原包。真实旧 EXE / 真实 native scope_v2 reader、旧包保全、全量 SQLCipher migration/未知版拒，旧路径均复验。
2. **真实产物差分与泄漏负控**：新普通档案实际 SQLCipher 或批准 encoding，合成独立 scope、真实签名/ABI、所有普通对象+附件/索引/metadata/proof/IPC/普通导出/UI日志，实际合法口令独立验证/解档。排除域 absent/present/lock/disabled/corrupt/delete 以**仅合成**夹具测试冻结载荷+语义大小/content diff/真实 native read audit、权限撤销中断；不能以 plaintext SQLite fixture 的序列化相等代替新真实, 随机密钥正常差异。实际私密数据、真实 archive 或独立模块不得涉入。
3. **真实历史对账桥**：在真正合成 Windows Vault/原 R3 commit + 新备份恢复 owner 证明、actual ingest_ledger::copy_guarded 完整 chain/hash/positions/marker 下验证 historical_scope 原定位，不把原凭据传给新账号、不改旧 canonical payload/digest/代次；新历史只读校验经 current native owner 授权且 exact frozen mapping、全组/原fact lookup、旧 receipt proof，再返回仅历史已提交/当前未知/待核，**不是 live ACK**。同一原 batch 逻辑 key 异digest 冲突；原 UNKNOWN/committed 不得因新 binding/新 restore ID 自动新冻结/发送。原证明缺证或错误→neutral unknown，不查未授权成员。F0只冻结原SQL的一部分及一条假fact位置；实际完整 Rust ledger/auth/rollback/新普通 archive reader 未编译、未运行。
4. **Android T08 及双端**：依原附录8853053/d94706f 的真实非空 SQLCipher/HDMB/Keystore/同签合法升级/失钥/4K16K/API36真机、迁移/旧 APK 拒写/跨设备 restore identity、业务同步和原HC cursor不复活，后续 native 验收。现不增真实磁盘、旧库/密钥、产品表、真实备份/恢复或权限注册。

只允许按总纲的 F1/F2/F3 后续审批与实证放行；F0 21条测试绿不表示普通档案/隐私/跨设备业务功能已实现或安全可发行。
