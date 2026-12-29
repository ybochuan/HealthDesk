# T08 Android · 旧 HDMB/1 非空／历史回执保全拒绝门（2026-12-29）

**独立测试准备，不实现新归档协议或非空恢复。** 当前本机离线，云端无 Android SDK/Gradle/ADB/模拟器，未编译或运行下述 Kotlin AndroidTest。没有创建 Android/Windows 正式构件、修改生产数据库/迁移/权限/版本、真实私密域或读取真实资料，不调用实际设备/网络/CI。旧 Full、HealthOnly、HDMB/1、原测试与其他专项原样保留。

## 实际原件与仍未闭合的缺口

承接 [T08 双端保全方案 d94706f](https://github.com/ybochuan/HealthDesk/blob/d94706f9d4ceee6ed2e47294d1fbcb4d671d14dc/docs/P5-dual-ordinary-archive-sync-recovery-20261229.md)、[E 真实 SQLCipher native slice 9974096](https://github.com/ybochuan/HealthDesk/blob/997409631f78805b9194f54e7530acae5cace1b0/docs/quality/route-e-f1-native-archive/README.md)、[M8 同签升级准备 49ad393](https://github.com/ybochuan/HealthDesk/blob/49ad3938faf30aa35fec08e63b8fe6c98921b2bd/docs/quality/p5-m8-08a-build-preparation-20261229.md)。不重复其 Rust 真实 slice、升级脚本或历史合成模型。

冻结 Android 产品 cae76e58754a0efd96514ecf2ce5a293b0126c17，tree dc84803c742e7cc7e3190a4a9eeb5de410a1087a。GitHub 主线 f50aacf25121cc007ac95fa923b6a50aa2444809 相对该产品仅 PROGRESS.md 新增 7 行；原代码未变。本批 25 个实际由产品提交导出的源文件逐 Git blob 回算与锁一致（source-map.tsv），不拿工作区近似复刻冒充已审代码。

- Hdmb.kt (3ca6556b…) 是 debug-only 空 fixture 合同：固定 header/KDF/64MiB Argon2id、secretstream XChaCha20-Poly1305、仅两个帧、精确 manifest 和空 records，99..4096 字节并要求认证与完整终结。旧 LocalTransfer 同样只允许原大小/对象，最后 Staged.confirm 仅 MemberStore.open(...,true,...) 创建空成员；不恢复普通记录或回执，不能改名当 ordinary-only。
- Snapshot.kt (17209512…) 在创建待发布目录**之前**调用 OpenMember.verifyEmptyScope；MemberStore.kt (1c0ea3c3…) 源白名单及 WeightTables.occupancy、HomeTables.occupancy、OutboxTables.count 明确拒任何非空或未知业务表。现有 M1M2IntegrationTest 已实装草稿/记录/首页的旧空档拒绝；不重写这些测试。
- OutboxTables.java (f745d44e…) terminal body 清空不删除 receipt row，count() 仍非零；WeightOutbox.kt (7c69d0f0…) 原 receipt binding/generation/batch/digest 与 recover 的 UNKNOWN、COMMITTED 独立，不得因存储恢复把旧批当成新发。原 OutboxTest 已测试旧 v4→v5/v5→v6、原定位与 UNKNOWN，不重复。
- **新增缺口**：旧 reader 不仅应拒损坏/MAC 不匹配（旧 HdmbTest 已做），还必须拒绝使用合法 HDMB/1 header/KDF/认证 stream 生成的**语义非空、未知 scope/manifest 版本、额外对象**（即使 manifest 自洽），以及故障/拒绝之后保全原真实非空普通历史和 COMMITTED/UNKNOWN legacy receipts，不能输出看似成功的空档、覆盖旧成员或自动重发。这是 ordinary-only 新格式未来成立的前置旧件负控，不是实现新格式。

## 本轮真实云端执行（仅合成宿主层）

原冻结 Python p0/verify_hdmb_m0.py Git blob b4a9054964318c4aa95d00596071f0a6bfaefcc3、SHA256 0b3c3dfa8d9726e187660a20f37f2ab1d6a036fe1f308e2c575da5b93a03f23e，原 m0.b64 blob 5cf10ede8d609aa6e98d3d7d09efdf78d4dbe0ea。本机无 PyNaCl，但有 **实际系统 libsodium 1.0.18 (libsodium.so.23)**。sodium_host_adapter.py 以明确 ctypes ABI adapter 调用原生 pwhash/secretstream（不是模拟加密或自写密码算法），仅在独立测试进程向精确冻结原 Python reader 提供其需要的 PyNaCl API 签名。原 reader 的 verify、encode、断言、manifest 字节和原 tests 原样执行；密码为原公开合成固定 fixture，不是任何真实凭据。不能称真实 PyNaCl 绑定、Android JNA 或 Android SQLCipher 已验证。旧 Python 最大容器限制与 Android 不同，本批负控全部 <=4096，因而不推导通用格式等价。

hdmb_gate.py 只根据冻结原 fixture 编码 5 个固定合成负控（不接受任意 archive、密码、输入业务记录，不设计/注册新格式）。每个由 native libsodium 真实认证解包后逐帧精确比对原意图（正确 header/KDF/序列/FINAL tag），然后执行原冻结 Python reader，均以原 ValueError 拒语义。不是用坏 MAC 假作语义拒绝。固定加密 assets 再从盘独立验证实际字节：

|固定合成资产|认证后的真实含义|原 reader 结果|
|---|---|---|
| nonempty-same-manifest | 旧 manifest 不变，合法认证非空 body | 拒 |
| nonempty-consistent-manifest | 非空 body，manifest 内该对象长度/SHA 都与实际 body 一致 | 拒 |
| unknown-scope-empty | 认证的空 body，未知 scope | 拒 |
| unknown-manifest-version | 认证的空 body，未知 manifest schemaVersion | 拒 |
| extra-authenticated-object | 三个完全认证的原序列帧，末帧正确 FINAL，额外对象内容 | 拒 |

**实际结果**：初始 RED 以真实旧合法空档冒充五个待测负控，6 tests / 5 assertion failures、exit1；最终 GREEN 10/10 host tests、exit0（5 新认证负控、原静态正例、固定 5 assets 完整重证、exact stage/源篡改/资产篡改拒）。原冻结 Python HDMB tests 独立 **2/2、exit0**，包含原 round-trip、错口令及损坏/乱序/截断等原负控，使用上述真实 native libsodium adapter，不加计新用例。最终 stage_overlay.py 实际输出并读回六份源及资产全部一致，源 25 blob 核验真实完成；overlay manifest SHA256 e38f4f62f0c21fae374d183a227ab9034a6a611614a94876a1303cbb18f531f4。证据原输出、摘要及边界见 evidence/、SHA256SUMS。

## 待编译/实跑的 native 测试（每页同样三个方法，当前各 0/3）

T08OldArchiveGateNativeTest.kt.in 为 test-only overlay 模板；只允许独占全新 **HDT08Archive4K / HDT08Archive16K**、API36、ranchu、x86_64、真实 page size、原普通 Debug applicationId org.healthdesk.preview + debuggable、精确测试包 org.healthdesk.preview.test、system user 非 managed profile、精确对应模型、普通 app UID 固定 public guest property 读回，健康三项权限必须 denied（检查前后）。禁止读取真实 app 根或复用老测试/真实手机；guard 成功后才创建随机 t08-old-archive-UUID 的独立合成 wrapper，随机 synthetic key，房间数据只有无害虚构体重/测试 ACK 状态。不是生产 permission/SDK 或真实回执。须独立新 T08 secure guest；不要复用 H8/H9 guest 或其档案（Keystore alias 与系统凭据门独立）。

|测试方法|实际原入口及未来证据|
|---|---|
| authenticatedNonemptyAndUnregisteredObjectsNeverEnterLegacyCodec | 原 m0.b64 正向；实际安卓 JNA Hdmb.verify 拒 5 个 host 已真实认证的固定负控，随后原正向仍可读。实际 JNA/ABI/Android 编译和运行仍未验。|
| nonemptyHistoryCommittedAndUnknownRemainIntactWhenOldSnapshotRefuses | 新 isolated synthetic MemberStore.attach /真实 Room SQLCipher、旧空 Snapshot 正例、实际 Weight ADD→CORRECT→VOID→RESTORE、第二 record/草稿；原 Outbox 合成 COMMITTED 和 UNKNOWN，检查旧 Snapshot.create 在真正非空域收到 restore.schemaUnsupported、零 checkpoint/发布、新目录项不变、原空档与原始历史/草稿/receipt key/state 不改；close/reopen 原 key/space 回核，旧两批不被盲 claim。仅本机状态模拟响应，不是实际端间 ACK。|
| emptyLegacyRestoreCannotOverwriteExistingSyntheticMemberWithReceipt | 需现场 synthetic guest 真系统 credential 近期授权，原 MemberStore.open 创建本机独立可验证 A，原空 Snapshot 正例后非空体重和 UNKNOWN 原回执；旧 Snapshot.restore(...Slot.A) 不许覆盖，零发布/检查点、仅原 A、原档不改、重新打开同 space 和原 receipt。真实 Keystore、失效、低空间或断电另门。|

**未编译：** 云端无 Android SDK、Kotlin compiler、Gradle 及设备，模板经真实源人工核参数/调用，仍待实际构件编译/运行，不计类型通过或 native pass。任何执行前仍需获准现场 host、原官方新影像、确认 isolated serial、16KB 两 compatibility 属性均关闭、distinctive 原 APK/app-test 签名/ABI/manifest/DEX、真实无 health permissions；第三方法另需合成系统凭据且绝不复用真实身份。模板不改 Gradle、旧 HDMB 文件、版本或主线任何正式文件。该 overlay 不可进入发布物/日用 APK。不存在通过的非空 archive，未来 ordinary-only 需先真正冻结对象 schema 和 native 正向 allowlist，恢复 source lineage、receipt/old pending、旧件拒写、独立真实 T08 验收；不要放宽现有 HDMB/1 两帧/空体门、把 Python 合成 fixture 当普通 backup，或重解释 Windows Full/旧 HealthOnly。

## 复跑与隔离 stage

将原产品提及的 25 个文件按 source-map.tsv 中 ref/path 从获准私库精确导出，目录结构保持原相对路径；不得以任意当前旧分支替代。host libsodium 必须是可加载的可信 native 库；脚本不安装依赖或联网：

~~~sh
T08_FROZEN_ROOT=/isolated/frozen python -B -m unittest -v
python -B hdmb_gate.py --frozen-root /isolated/frozen --old-regression
python -B stage_overlay.py --frozen-root /isolated/frozen --out /new/isolated-overlay
~~~

stage 拒已有输出/源及资产 SHA 不符、新输出不在源目录或候选目录内；仅生成 1 Kotlin、5 encrypted fixture assets 与 overlay.json（全新目录）。在现场另经明确用户批准、确认产品 clean HEAD/tree 后，根负责人可将 stage 下文件复制到**新的隔离 ordinary Debug androidTest checkout**，编译实际 app + test SDK36、保持旧 production 源和锁不变，记录 overlay SHA 与精确 APK、真实原生 4K/16K 运行及退出码。此次不启动、不安装、不调用 Android、Windows、真实健康数据或自动发布，不标为 T08 完成。
